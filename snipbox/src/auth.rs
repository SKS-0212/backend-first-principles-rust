use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use axum::extract::{FromRequestParts, State};
use axum::http::header::{AUTHORIZATION, COOKIE, SET_COOKIE};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderName, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use jsonwebtoken::{
    Algorithm, DecodingKey, EncodingKey, Header, TokenData, Validation, decode, encode,
    get_current_timestamp,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};

const JWT_SECRET: &[u8] = b"dev-only-secret-change-me";
const TOKEN_LIFETIME_SECONDS: u64 = 15 * 60;

struct Account {
    id: u64,
    email: String,
    password_hash: String,
}

#[derive(Deserialize)]
struct NewAccount {
    email: String,
    password: String,
}

#[derive(Deserialize)]
struct LoginRequest {
    email: String,
    password: String,
}
#[derive(Serialize, Deserialize)]
struct Claims {
    sub: u64,
    exp: u64,
}

#[derive(Serialize)]
struct LoginView {
    id: u64,
    email: String,
    token: String,
}

#[derive(Serialize)]
struct AccountView {
    id: u64,
    email: String,
}

#[derive(Default)]
struct AuthStore {
    accounts: HashMap<String, Account>,
    sessions: HashMap<String, u64>,
    next_id: u64,
}

type AuthState = Arc<RwLock<AuthStore>>;

fn hash_password(password: &str) -> String {
    let argon2: Argon2 = Argon2::default();
    let hash: PasswordHash = argon2.hash_password(password.as_bytes()).unwrap();
    hash.to_string()
}

fn check_password(password: &str, stored_hash: &str) -> bool {
    let hash: PasswordHash = PasswordHash::new(stored_hash).unwrap();
    let argon2: Argon2 = Argon2::default();
    argon2.verify_password(password.as_bytes(), &hash).is_ok()
}

fn new_session_id() -> String {
    let bytes: [u8; 32] = rand::random();
    bytes
        .iter()
        .map(|byte: &u8| format!("{byte:02x}"))
        .collect()
}

fn session_id_from(header: &HeaderMap) -> Option<String> {
    let cookie_header: &str = header.get(COOKIE)?.to_str().ok()?;
    cookie_header
        .split("; ")
        .find_map(|pair| pair.strip_prefix("session="))
        .map(|id| id.to_string())
}

fn new_token(user_id: u64) -> String {
    let claims: Claims = Claims {
        sub: user_id,
        exp: get_current_timestamp() + TOKEN_LIFETIME_SECONDS,
    };

    let header: Header = Header::new(Algorithm::HS256);
    let key: EncodingKey = EncodingKey::from_secret(JWT_SECRET).unwrap();
    encode(&header, &claims, &key).unwrap()
}

async fn signup(
    State(state): State<AuthState>,
    Json(new): Json<NewAccount>,
) -> Result<(StatusCode, Json<AccountView>), StatusCode> {
    let length: usize = new.password.len();

    if length < 8 || length > 128 {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }

    let password: String = new.password;
    let password_hash: String = tokio::task::spawn_blocking(move || hash_password(&password))
        .await
        .unwrap();

    let mut store: RwLockWriteGuard<AuthStore> = state.write().unwrap();
    if store.accounts.contains_key(&new.email) {
        return Err(StatusCode::CONFLICT);
    }
    store.next_id += 1;
    let account: Account = Account {
        id: store.next_id,
        email: new.email,
        password_hash,
    };

    let view: AccountView = AccountView {
        id: account.id,
        email: account.email.clone(),
    };

    store.accounts.insert(account.email.clone(), account);
    Ok((StatusCode::CREATED, Json(view)))
}

async fn login(
    State(state): State<AuthState>,
    Json(login): Json<LoginRequest>,
) -> Result<([(HeaderName, String); 1], Json<LoginView>), StatusCode> {
    let found: Option<(u64, String)> = {
        let store: RwLockReadGuard<AuthStore> = state.read().unwrap();
        store
            .accounts
            .get(&login.email)
            .map(|account: &Account| (account.id, account.password_hash.clone()))
    };

    let (id, stored_hash): (u64, String) = match found {
        Some(pair) => pair,
        None => return Err(StatusCode::UNAUTHORIZED),
    };

    let password: String = login.password;
    let ok: bool = tokio::task::spawn_blocking(move || check_password(&password, &stored_hash))
        .await
        .unwrap();
    if !ok {
        return Err(StatusCode::UNAUTHORIZED);
    }

    let session_id: String = new_session_id();
    let mut store: RwLockWriteGuard<AuthStore> = state.write().unwrap();
    store.sessions.insert(session_id.clone(), id);

    let cookie: String =
        format!("session={session_id}; HttpOnly; SameSite=Lax; Path=/; Max-Age=3600");

    let view: LoginView = LoginView {
        id,
        email: login.email,
        token: new_token(id),
    };

    Ok(([(SET_COOKIE, cookie)], Json(view)))
}

fn user_id_from_token(header: &HeaderMap) -> Option<u64> {
    let value: &str = header.get(AUTHORIZATION)?.to_str().ok()?;

    let token: &str = value.strip_prefix("Bearer ")?;
    let key: DecodingKey = DecodingKey::from_secret(JWT_SECRET).ok()?;
    let validation: Validation = Validation::new(Algorithm::HS256);
    let data: TokenData<Claims> = decode(token, &key, &validation).ok()?;
    Some(data.claims.sub)
}

fn user_id_from_session(header: &HeaderMap, store: &AuthStore) -> Option<u64> {
    let session_id: String = session_id_from(header)?;
    store.sessions.get(&session_id).copied()
}

struct AuthUser {
    id: u64,
}

impl FromRequestParts<AuthState> for AuthUser {
    type Rejection = StatusCode;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AuthState,
    ) -> Result<Self, Self::Rejection> {
        if let Some(id) = user_id_from_token(&parts.headers) {
            return Ok(AuthUser { id });
        }

        let store: RwLockReadGuard<AuthStore> = state.read().unwrap();
        let id: u64 =
            user_id_from_session(&parts.headers, &store).ok_or(StatusCode::UNAUTHORIZED)?;
        Ok(AuthUser { id })
    }
}

async fn me(
    State(state): State<AuthState>,
    user: AuthUser,
) -> Result<Json<AccountView>, StatusCode> {
    let store: RwLockReadGuard<AuthStore> = state.read().unwrap();
    let user_id: u64 = user.id;

    let account: &Account = store
        .accounts
        .values()
        .find(|account| account.id == user_id)
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let view: AccountView = AccountView {
        id: account.id,
        email: account.email.clone(),
    };

    Ok(Json(view))
}

async fn logout(
    State(state): State<AuthState>,
    header: HeaderMap,
) -> (StatusCode, [(HeaderName, String); 1]) {
    if let Some(session_id) = session_id_from(&header) {
        let mut store: RwLockWriteGuard<AuthStore> = state.write().unwrap();
        store.sessions.remove(&session_id);
    }

    let cookie: String = "session=; HttpOnly; SameSite=Lax;Path=/; Max-Age=0".to_string();
    (StatusCode::NO_CONTENT, [(SET_COOKIE, cookie)])
}

pub fn router() -> Router {
    let state: AuthState = AuthState::default();
    Router::new()
        .route("/signup", post(signup))
        .route("/login", post(login))
        .route("/me", get(me))
        .route("/logout", post(logout))
        .with_state(state)
}

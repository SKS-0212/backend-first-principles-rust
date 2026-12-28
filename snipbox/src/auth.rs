use crate::fields::{Email, Password};
use crate::validation::{FieldErrors, ValidJson, Validate};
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
use sha2::digest::Output;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};

const JWT_SECRET: &[u8] = b"dev-only-secret-change-me";
const TOKEN_LIFETIME_SECONDS: u64 = 15 * 60;
const DUMMY_HASH: &str = "$argon2id$v=19$m=19456,t=2,p=1$Doi5ZOp/nHwP8yhs5X9jxw$9A8zuyFOSjpcnsbehmzqZNbfVCVyioKPK6wcY0h1CiI";
const API_KEY_HEADER: &str = "x-api-key";

#[derive(Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Role {
    User,
    Admin,
}

struct Account {
    id: u64,
    email: String,
    password_hash: String,
    role: Role,
}

#[derive(Deserialize)]
struct SignupBody {
    email: String,
    password: String,
}

struct Signup {
    email: Email,
    password: Password,
}

impl Validate for Signup {
    type Raw = SignupBody;

    fn validate(raw: Self::Raw) -> Result<Self, FieldErrors> {
        let email: Result<Email, &'static str> = Email::try_from(raw.email);
        let password: Result<Password, &'static str> = Password::try_from(raw.password);

        match (email, password) {
            (Ok(email), Ok(password)) => Ok(Signup { email, password }),
            (email, password) => {
                let mut errors: FieldErrors = FieldErrors::default();
                if let Err(message) = email {
                    errors.add("email", message);
                }
                if let Err(message) = password {
                    errors.add("password", message);
                }
                Err(errors)
            }
        }
    }
}

#[derive(Deserialize)]
struct LoginRequest {
    email: Email,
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
    role: Role,
}

#[derive(Default)]
struct AuthStore {
    accounts: HashMap<String, Account>,
    sessions: HashMap<String, u64>,
    next_id: u64,
    api_keys: HashMap<String, u64>,
}

#[derive(Serialize)]
struct ApiKeyView {
    key: String,
}

fn new_api_key() -> String {
    format!("sk_{}", new_session_id())
}

fn hash_api_key(key: &str) -> String {
    let digest: Output<Sha256> = Sha256::digest(key.as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn user_id_from_api_key(header: &HeaderMap, store: &AuthStore) -> Option<u64> {
    let key: &str = header.get(API_KEY_HEADER)?.to_str().ok()?;
    let key_hash: String = hash_api_key(key);
    store.api_keys.get(&key_hash).copied()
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
    ValidJson(new): ValidJson<Signup>,
) -> Result<(StatusCode, Json<AccountView>), StatusCode> {
    let password: String = new.password.into_string();
    let password_hash: String = tokio::task::spawn_blocking(move || hash_password(&password))
        .await
        .unwrap();

    let mut store: RwLockWriteGuard<AuthStore> = state.write().unwrap();
    if store.accounts.contains_key(new.email.as_str()) {
        return Err(StatusCode::CONFLICT);
    }
    store.next_id += 1;

    let role: Role = if store.next_id == 1 {
        Role::Admin
    } else {
        Role::User
    };

    let account: Account = Account {
        id: store.next_id,
        email: new.email.into_string(),
        password_hash,
        role,
    };

    let view: AccountView = AccountView {
        id: account.id,
        email: account.email.clone(),
        role,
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
            .get(login.email.as_str())
            .map(|account: &Account| (account.id, account.password_hash.clone()))
    };

    let (id, stored_hash): (Option<u64>, String) = match found {
        Some((id, hash)) => (Some(id), hash),
        None => (None, DUMMY_HASH.to_string()),
    };

    let password: String = login.password;
    let ok: bool = tokio::task::spawn_blocking(move || check_password(&password, &stored_hash))
        .await
        .unwrap();
    if !ok {
        return Err(StatusCode::UNAUTHORIZED);
    }

    let id: u64 = id.ok_or(StatusCode::UNAUTHORIZED)?;

    let session_id: String = new_session_id();
    let mut store: RwLockWriteGuard<AuthStore> = state.write().unwrap();
    store.sessions.insert(session_id.clone(), id);

    let cookie: String =
        format!("session={session_id}; HttpOnly; SameSite=Lax; Path=/; Max-Age=3600");

    let view: LoginView = LoginView {
        id,
        email: login.email.into_string(),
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
        if let Some(id) = user_id_from_api_key(&parts.headers, &store) {
            return Ok(AuthUser { id });
        }

        let id: u64 =
            user_id_from_session(&parts.headers, &store).ok_or(StatusCode::UNAUTHORIZED)?;
        Ok(AuthUser { id })
    }
}

struct AdminUser;

impl FromRequestParts<AuthState> for AdminUser {
    type Rejection = StatusCode;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AuthState,
    ) -> Result<Self, Self::Rejection> {
        let user: AuthUser = AuthUser::from_request_parts(parts, state).await?;

        let store: RwLockReadGuard<AuthStore> = state.read().unwrap();
        let account: &Account = store
            .accounts
            .values()
            .find(|account| account.id == user.id)
            .ok_or(StatusCode::UNAUTHORIZED)?;

        if account.role != Role::Admin {
            return Err(StatusCode::FORBIDDEN);
        }
        Ok(AdminUser)
    }
}

async fn list_accounts(
    State(state): State<AuthState>,
    _admin: AdminUser,
) -> Json<Vec<AccountView>> {
    let store: RwLockReadGuard<AuthStore> = state.read().unwrap();
    let mut views: Vec<AccountView> = store
        .accounts
        .values()
        .map(|account| AccountView {
            id: account.id,
            email: account.email.clone(),
            role: account.role,
        })
        .collect();
    views.sort_by_key(|view| view.id);
    Json(views)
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
        role: account.role,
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

async fn create_api_key(
    State(state): State<AuthState>,
    user: AuthUser,
) -> (StatusCode, Json<ApiKeyView>) {
    let key: String = new_api_key();
    let key_hash: String = hash_api_key(&key);

    let mut store: RwLockWriteGuard<AuthStore> = state.write().unwrap();
    store.api_keys.insert(key_hash, user.id);
    (StatusCode::CREATED, Json(ApiKeyView { key }))
}

pub fn router() -> Router {
    let state: AuthState = AuthState::default();
    Router::new()
        .route("/signup", post(signup))
        .route("/login", post(login))
        .route("/me", get(me))
        .route("/logout", post(logout))
        .route("/admin/accounts", get(list_accounts))
        .route("/api-keys", post(create_api_key))
        .with_state(state)
}

#[cfg(test)]
mod tests;

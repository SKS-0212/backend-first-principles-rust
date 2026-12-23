use argon2::{Argon2, PasswordHash, PasswordHasher};
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock, RwLockWriteGuard};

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

#[derive(Serialize)]
struct AccountView {
    id: u64,
    email: String,
}

#[derive(Default)]
struct AuthStore {
    accounts: HashMap<String, Account>,
    next_id: u64,
}

type AuthState = Arc<RwLock<AuthStore>>;

fn hash_password(password: &str) -> String {
    let argon2: Argon2 = Argon2::default();
    let hash: PasswordHash = argon2.hash_password(password.as_bytes()).unwrap();
    hash.to_string()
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

pub fn router() -> Router {
    let state: AuthState = AuthState::default();
    Router::new()
        .route("/signup", post(signup))
        .with_state(state)
}

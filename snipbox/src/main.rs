mod auth;
pub mod fields;
mod middleware;
mod snippets;
mod validation;

use crate::middleware::RequestId;
use axum::extract::{Extension, Path, Query};
use axum::http::StatusCode;
use axum::middleware::from_fn;
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use tokio::net::TcpListener;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct User {
    id: u64,
    full_name: String,
    bio: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NewUser {
    full_name: String,
    bio: Option<String>,
}

#[derive(Deserialize)]
struct UserQuery {
    page: Option<u64>,
}

#[derive(Serialize)]
struct UserPage {
    page: u64,
    users: Vec<User>,
}

async fn home() -> &'static str {
    "welcome"
}

async fn create_user(Json(new_user): Json<NewUser>) -> (StatusCode, Json<User>) {
    let user = User {
        id: 1,
        full_name: new_user.full_name,
        bio: new_user.bio,
    };
    (StatusCode::CREATED, Json(user))
}

async fn get_user(Path(id): Path<u64>) -> Json<User> {
    let user = User {
        id,
        full_name: "Sachin".to_string(),
        bio: None,
    };
    Json(user)
}

async fn list_users(Query(query): Query<UserQuery>) -> Json<UserPage> {
    let page = query.page.unwrap_or(1);
    let user = User {
        id: 42,
        full_name: "Sachin".to_string(),
        bio: None,
    };
    Json(UserPage {
        page,
        users: vec![user],
    })
}

async fn not_found(Extension(request_id): Extension<RequestId>) -> (StatusCode, String) {
    (
        StatusCode::NOT_FOUND,
        format!("not found (request id {})", request_id.0),
    )
}

#[tokio::main]
async fn main() {
    let api = Router::new()
        .route("/users", get(list_users).post(create_user))
        .route("/users/{id}", get(get_user))
        .merge(snippets::router())
        .merge(auth::router());

    let app = Router::new()
        .route("/", get(home))
        .nest("/api/v1", api)
        .fallback(not_found)
        .layer(from_fn(middleware::log_request));

    let listener = TcpListener::bind("127.0.0.1:7878").await.unwrap();
    println!("listening on http://127.0.0.1:7878");
    axum::serve(listener, app).await.unwrap();
}

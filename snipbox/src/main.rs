use axum::Router;
use axum::extract::{Path, Query};
use axum::http::StatusCode;
use axum::routing::get;
use std::collections::HashMap;
use tokio::net::TcpListener;

async fn home() -> &'static str {
    "welcome"
}

async fn create_user(body: String) -> (StatusCode, String) {
    (StatusCode::CREATED, format!("user created: {body}"))
}

async fn get_user(Path(id): Path<u64>) -> String {
    format!("user {id}")
}

async fn list_users(Query(query): Query<HashMap<String, String>>) -> String {
    match query.get("page") {
        Some(page) => format!("users, page {page}"),
        _ => "all users".to_string(),
    }
}

async fn not_found() -> (StatusCode, &'static str) {
    (StatusCode::NOT_FOUND, "not found")
}

#[tokio::main]
async fn main() {
    let api = Router::new()
        .route("/users", get(list_users).post(create_user))
        .route("/users/{id}", get(get_user));

    let app = Router::new()
        .route("/", get(home))
        .nest("/api/v1", api)
        .fallback(not_found);

    let listener = TcpListener::bind("127.0.0.1:7878").await.unwrap();
    println!("listening on http://127.0.0.1:7878");
    axum::serve(listener, app).await.unwrap();
}

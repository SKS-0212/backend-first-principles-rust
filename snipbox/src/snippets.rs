use crate::fields::SnippetTitle;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};

#[derive(Clone, Serialize)]
struct Snippet {
    id: u64,
    title: String,
    language: String,
    code: String,
}

#[derive(Deserialize)]
struct NewSnippet {
    title: SnippetTitle,
    language: String,
    code: String,
}

#[derive(Default)]
struct Store {
    snippets: HashMap<u64, Snippet>,
    next_id: u64,
}

type AppState = Arc<RwLock<Store>>;

async fn create_snippet(
    State(state): State<AppState>,
    Json(new): Json<NewSnippet>,
) -> (StatusCode, Json<Snippet>) {
    let mut store: RwLockWriteGuard<Store> = state.write().unwrap();
    store.next_id += 1;
    let snippet: Snippet = Snippet {
        id: store.next_id,
        title: new.title.into_string(),
        language: new.language,
        code: new.code,
    };
    store.snippets.insert(snippet.id, snippet.clone());
    (StatusCode::CREATED, Json(snippet))
}

async fn get_snippet(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<Snippet>, StatusCode> {
    let store: RwLockReadGuard<Store> = state.read().unwrap();

    match store.snippets.get(&id) {
        Some(snippet) => Ok(Json(snippet.clone())),
        None => Err(StatusCode::NOT_FOUND),
    }
}

async fn list_snippets(State(state): State<AppState>) -> Json<Vec<Snippet>> {
    let store: RwLockReadGuard<Store> = state.read().unwrap();
    let mut list: Vec<Snippet> = store.snippets.values().cloned().collect();
    list.sort_by_key(|snippet: &Snippet| snippet.id);
    Json(list)
}

async fn update_snippet(
    State(state): State<AppState>,
    Path(id): Path<u64>,
    Json(new): Json<NewSnippet>,
) -> Result<Json<Snippet>, StatusCode> {
    let mut store: RwLockWriteGuard<Store> = state.write().unwrap();
    match store.snippets.get_mut(&id) {
        Some(snippet) => {
            snippet.title = new.title.into_string();
            snippet.language = new.language;
            snippet.code = new.code;
            Ok(Json(snippet.clone()))
        }
        None => Err(StatusCode::NOT_FOUND),
    }
}

async fn delete_snippet(State(state): State<AppState>, Path(id): Path<u64>) -> StatusCode {
    let mut store: RwLockWriteGuard<Store> = state.write().unwrap();
    let removed: Option<Snippet> = store.snippets.remove(&id);
    match removed {
        Some(_) => StatusCode::NO_CONTENT,
        None => StatusCode::NOT_FOUND,
    }
}

pub fn router() -> Router {
    let state = AppState::default();
    Router::new()
        .route("/snippets", get(list_snippets).post(create_snippet))
        .route(
            "/snippets/{id}",
            get(get_snippet).put(update_snippet).delete(delete_snippet),
        )
        .with_state(state)
}

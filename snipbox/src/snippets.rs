mod repo;
mod service;
#[cfg(test)]
mod tests;

use crate::fields::SnippetTitle;
use crate::snippets::service::SnippetError;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use repo::MemoryRepo;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Deserialize)]
struct ListQuery {
    page: Option<usize>,
    limit: Option<usize>,
    language: Option<String>,
    sort: Option<String>,
}

#[derive(Serialize)]
struct SnippetPage {
    data: Vec<Snippet>,
    page: usize,
    limit: usize,
    total: usize,
}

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

type AppState = Arc<MemoryRepo>;

fn status_for(error: SnippetError) -> StatusCode {
    match error {
        SnippetError::UnknownLanguage => StatusCode::UNPROCESSABLE_ENTITY,
        SnippetError::NotFound => StatusCode::NOT_FOUND,
    }
}

async fn create_snippet(
    State(repo): State<AppState>,
    Json(new): Json<NewSnippet>,
) -> Result<(StatusCode, Json<Snippet>), StatusCode> {
    let snippet: Snippet = service::create(&repo, new.title.into_string(), new.language, new.code)
        .map_err(status_for)?;

    Ok((StatusCode::CREATED, Json(snippet)))
}

async fn get_snippet(
    State(repo): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<Snippet>, StatusCode> {
    let snippet: Snippet = service::get(&repo, id).map_err(status_for)?;
    Ok(Json(snippet))
}

async fn list_snippets(
    State(repo): State<AppState>,
    Query(query): Query<ListQuery>,
) -> Json<SnippetPage> {
    let list: SnippetPage =
        service::list(&repo, query.page, query.limit, query.language, query.sort);
    Json(list)
}

async fn update_snippet(
    State(repo): State<AppState>,
    Path(id): Path<u64>,
    Json(new): Json<NewSnippet>,
) -> Result<Json<Snippet>, StatusCode> {
    let snippet: Snippet =
        service::update(&repo, id, new.title.into_string(), new.language, new.code)
            .map_err(status_for)?;
    Ok(Json(snippet))
}

async fn delete_snippet(
    State(repo): State<AppState>,
    Path(id): Path<u64>,
) -> Result<StatusCode, StatusCode> {
    service::delete(&repo, id).map_err(status_for)?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn router() -> Router {
    let state: AppState = AppState::default();
    Router::new()
        .route("/snippets", get(list_snippets).post(create_snippet))
        .route(
            "/snippets/{id}",
            get(get_snippet).put(update_snippet).delete(delete_snippet),
        )
        .with_state(state)
}

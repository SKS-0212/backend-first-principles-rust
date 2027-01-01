use super::*;
use axum::body::{Body, Bytes, to_bytes};
use axum::http::{Request, Response};
use serde_json::{Value, json};
use tower::ServiceExt;

async fn send(app: &Router, method: &str, uri: &str, body: Option<Value>) -> Response<Body> {
    let request: Request<Body> = match body {
        Some(json) => Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .body(Body::from(json.to_string()))
            .unwrap(),
        None => Request::builder()
            .method(method)
            .uri(uri)
            .body(Body::empty())
            .unwrap(),
    };
    app.clone().oneshot(request).await.unwrap()
}

async fn body_json(response: Response<Body>) -> Value {
    let bytes: Bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

fn snippet(title: &str) -> Option<Value> {
    Some(json!({ "title": title, "language": "rust", "code": "fn main() {}" }))
}

#[tokio::test]
async fn create_gives_201_and_get_finds_it() {
    let app: Router = router();
    let created: Response<Body> = send(&app, "POST", "/snippets", snippet("Hello")).await;
    assert_eq!(created.status(), StatusCode::CREATED);
    assert_eq!(body_json(created).await["id"], 1);

    let found: Response<Body> = send(&app, "GET", "/snippets/1", None).await;
    assert_eq!(found.status(), StatusCode::OK);
    assert_eq!(body_json(found).await["title"], "Hello");

    let missing: Response<Body> = send(&app, "GET", "/snippets/99", None).await;
    assert_eq!(missing.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn list_is_sorted_by_id() {
    let app: Router = router();
    for title in ["one", "two", "three"] {
        send(&app, "POST", "/snippets", snippet(title)).await;
    }
    let list: Value = body_json(send(&app, "GET", "/snippets", None).await).await;
    let ids: Vec<u64> = list["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item: &Value| item["id"].as_u64().unwrap())
        .collect();
    assert_eq!(ids, vec![1, 2, 3]);
}

#[tokio::test]
async fn update_changes_it_and_is_404_when_missing() {
    let app: Router = router();
    send(&app, "POST", "/snippets", snippet("old")).await;

    let updated: Response<Body> = send(&app, "PUT", "/snippets/1", snippet("new")).await;
    assert_eq!(updated.status(), StatusCode::OK);
    assert_eq!(body_json(updated).await["title"], "new");

    let missing: Response<Body> = send(&app, "PUT", "/snippets/99", snippet("new")).await;
    assert_eq!(missing.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn delete_gives_204_then_404() {
    let app: Router = router();
    send(&app, "POST", "/snippets", snippet("bye")).await;

    let first: Response<Body> = send(&app, "DELETE", "/snippets/1", None).await;
    assert_eq!(first.status(), StatusCode::NO_CONTENT);

    let second: Response<Body> = send(&app, "DELETE", "/snippets/1", None).await;
    assert_eq!(second.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn blank_title_is_422() {
    let app: Router = router();
    let response: Response<Body> = send(&app, "POST", "/snippets", snippet("   ")).await;
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn unknown_language_is_422() {
    let app: Router = router();
    let body: Option<Value> =
        Some(json!({ "title": "Hi", "language": "cobol", "code": "DISPLAY 'HI'." }));
    let response: Response<Body> = send(&app, "POST", "/snippets", body).await;
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}
#[tokio::test]
async fn update_with_unknown_language_is_422() {
    let app: Router = router();
    send(&app, "POST", "/snippets", snippet("Hi")).await;
    let body: Option<Value> = Some(json!({ "title": "Hi", "language": "cobol", "code": "x" }));
    let response: Response<Body> = send(&app, "PUT", "/snippets/1", body).await;
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

fn snippet_in(title: &str, language: &str) -> Option<Value> {
    Some(json!({ "title": title, "language": language, "code": "x" }))
}

fn ids_of(page: &Value) -> Vec<u64> {
    page["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item: &Value| item["id"].as_u64().unwrap())
        .collect()
}

async fn make_snippets(app: &Router, languages: &[&str]) {
    for (n, language) in languages.iter().enumerate() {
        let title: String = format!("s{}", n + 1);
        send(app, "POST", "/snippets", snippet_in(&title, language)).await;
    }
}

#[tokio::test]
async fn list_defaults_to_page_1_of_20() {
    let app: Router = router();
    make_snippets(&app, &["rust", "rust"]).await;
    let page: Value = body_json(send(&app, "GET", "/snippets", None).await).await;
    assert_eq!(page["page"], 1);
    assert_eq!(page["limit"], 20);
    assert_eq!(page["total"], 2);
}

#[tokio::test]
async fn page_and_limit_pick_the_right_items() {
    let app: Router = router();
    make_snippets(&app, &["rust"; 5]).await;
    let page: Value = body_json(send(&app, "GET", "/snippets?page=2&limit=2", None).await).await;
    assert_eq!(ids_of(&page), vec![3, 4]);
    assert_eq!(page["total"], 5);
}

#[tokio::test]
async fn limit_is_capped_and_page_0_is_page_1() {
    let app: Router = router();
    make_snippets(&app, &["rust"]).await;
    let page: Value = body_json(send(&app, "GET", "/snippets?limit=1000&page=0", None).await).await;
    assert_eq!(page["limit"], 100);
    assert_eq!(page["page"], 1);
    assert_eq!(ids_of(&page), vec![1]);
}

#[tokio::test]
async fn language_filter_runs_before_paging() {
    let app: Router = router();
    make_snippets(&app, &["rust", "python", "rust"]).await;
    let page: Value =
        body_json(send(&app, "GET", "/snippets?language=rust&limit=1&page=2", None).await).await;
    assert_eq!(ids_of(&page), vec![3]);
    assert_eq!(page["total"], 2);
}

#[tokio::test]
async fn sort_minus_id_is_newest_first() {
    let app: Router = router();
    make_snippets(&app, &["rust"; 3]).await;
    let page: Value = body_json(send(&app, "GET", "/snippets?sort=-id", None).await).await;
    assert_eq!(ids_of(&page), vec![3, 2, 1]);
}

#[tokio::test]
async fn a_page_that_is_not_a_number_is_400() {
    let app: Router = router();
    let response: Response<Body> = send(&app, "GET", "/snippets?page=abc", None).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

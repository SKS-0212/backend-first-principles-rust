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
    let ids: Vec<u64> = list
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

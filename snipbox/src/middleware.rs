use axum::extract::Request;
use axum::http::{HeaderValue, Method};
use axum::middleware::Next;
use axum::response::Response;
use std::time::{Duration, Instant};

#[derive(Clone)]
pub struct RequestId(pub String);

pub async fn log_request(mut request: Request, next: Next) -> Response {
    let id: String = new_request_id();
    request.extensions_mut().insert(RequestId(id.clone()));

    let method: Method = request.method().clone();
    let path: String = request.uri().path().to_string();
    let start: Instant = Instant::now();
    let mut response: Response = next.run(request).await;
    let value: HeaderValue = HeaderValue::from_str(&id).unwrap();
    response.headers_mut().insert("x-request-id", value);
    let took: Duration = start.elapsed();

    println!("{id} {method} {path} -> {} in {took:?}", response.status());
    response
}

fn new_request_id() -> String {
    let bytes: [u8; 8] = rand::random();
    bytes
        .iter()
        .map(|byte: &u8| format!("{byte:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::Router;
    use axum::body::{Body, Bytes, to_bytes};
    use axum::extract::Extension;
    use axum::http::StatusCode;
    use axum::middleware::from_fn;
    use axum::routing::get;
    use tower::ServiceExt;

    async fn echo_id(Extension(request_id): Extension<RequestId>) -> String {
        request_id.0
    }

    fn app() -> Router {
        Router::new()
            .route("/id", get(echo_id))
            .layer(from_fn(log_request))
    }

    async fn send(app: &Router, uri: &str) -> Response {
        let request: Request = Request::builder().uri(uri).body(Body::empty()).unwrap();
        app.clone().oneshot(request).await.unwrap()
    }

    fn header_id(response: &Response) -> String {
        response.headers()["x-request-id"]
            .to_str()
            .unwrap()
            .to_string()
    }

    #[tokio::test]
    async fn response_has_a_16_char_hex_request_id() {
        let response: Response = send(&app(), "/id").await;
        let id: String = header_id(&response);
        assert_eq!(id.len(), 16);
        assert!(id.chars().all(|c: char| c.is_ascii_hexdigit()));
    }

    #[tokio::test]
    async fn handler_sees_the_same_id_as_the_header() {
        let response: Response = send(&app(), "/id").await;
        let id: String = header_id(&response);
        let bytes: Bytes = to_bytes(response.into_body(), 1024).await.unwrap();
        assert_eq!(bytes, id.as_bytes());
    }

    #[tokio::test]
    async fn every_request_gets_a_new_id() {
        let app: Router = app();
        let first: String = header_id(&send(&app, "/id").await);
        let second: String = header_id(&send(&app, "/id").await);
        assert_ne!(first, second);
    }

    #[tokio::test]
    async fn a_404_still_gets_an_id() {
        let response: Response = send(&app(), "/nope").await;
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert_eq!(header_id(&response).len(), 16);
    }
}

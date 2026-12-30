use axum::body::{Body, Bytes, to_bytes};
use axum::extract::{Extension, Request};
use axum::http::HeaderValue;
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::get;
use axum::Router;
use tower::ServiceExt;

#[derive(Clone)]
struct Visitor(String);

async fn find_visitor(mut request: Request, next: Next) -> Response {
    let name: String = request
        .headers()
        .get("x-name")
        .and_then(|value: &HeaderValue| value.to_str().ok())
        .unwrap_or("stranger")
        .to_string();

    request.extensions_mut().insert(Visitor(name));
    next.run(request).await
}

async fn hello(Extension(visitor): Extension<Visitor>) -> String {
    format!("hello, {}", visitor.0)
}

async fn body_text(response: Response) -> String {
    let bytes: Bytes = to_bytes(response.into_body(), 1024).await.unwrap();
    String::from_utf8_lossy(&bytes).to_string()
}

#[tokio::main]
async fn main() {
    let app: Router = Router::new()
        .route("/hello", get(hello))
        .layer(middleware::from_fn(find_visitor));

    let plain: Request = Request::builder()
        .uri("/hello")
        .body(Body::empty())
        .unwrap();
    let named: Request = Request::builder()
        .uri("/hello")
        .header("x-name", "Asha")
        .body(Body::empty())
        .unwrap();

    for request in [plain, named] {
        let response: Response = app.clone().oneshot(request).await.unwrap();
        println!("{}", body_text(response).await);
    }
}

use axum::Router;
use axum::body::Body;
use axum::extract::Request;
use axum::http::HeaderValue;
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::get;
use tower::ServiceExt;

async fn hello() -> &'static str {
    "hello"
}

async fn add_server_header(request: Request, next: Next) -> Response {
    let mut response: Response = next.run(request).await;
    let value: HeaderValue = HeaderValue::from_static("snipbox");
    response.headers_mut().insert("x-server", value);
    response
}

#[tokio::main]
async fn main() {
    let app: Router = Router::new()
        .route("/hello", get(hello))
        .layer(middleware::from_fn(add_server_header));

    let request: Request = Request::builder()
        .uri("/hello")
        .body(Body::empty())
        .unwrap();
    let response: Response = app.oneshot(request).await.unwrap();

    println!("status: {}", response.status());
    println!("x-server: {:?}", response.headers().get("x-server"));
}

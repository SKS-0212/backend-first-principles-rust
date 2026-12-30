use axum::Router;
use axum::body::Body;
use axum::extract::Request;
use axum::http::Method;
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::get;
use tower::ServiceExt;

async fn hello() -> &'static str {
    println!("  handler runs");
    "hello"
}

async fn log(request: Request, next: Next) -> Response {
    let method: Method = request.method().clone();
    let path: String = request.uri().path().to_string();
    println!("in: {method} {path}");

    let response: Response = next.run(request).await;
    println!("out: {method} {path} -> {}", response.status());
    response
}

#[tokio::main]
async fn main() {
    let app: Router = Router::new()
        .route("/hello", get(hello))
        .layer(middleware::from_fn(log));

    for path in ["/hello", "/nope"] {
        let request: Request = Request::builder().uri(path).body(Body::empty()).unwrap();
        let _response: Response = app.clone().oneshot(request).await.unwrap();
    }
}

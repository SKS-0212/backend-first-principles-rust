use axum::Json;
use axum::body::{Bytes, to_bytes};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};

struct NotFound {
    what: &'static str,
}

impl IntoResponse for NotFound {
    fn into_response(self) -> Response {
        let body: Value = json!({"error": format!("{} not found", self.what)});
        (StatusCode::NOT_FOUND, Json(body)).into_response()
    }
}

#[tokio::main]
async fn main() {
    let response: Response = NotFound { what: "snippet" }.into_response();
    println!("{}", response.status());
    println!("{:?}", response.headers().get("content-type"));
    let bytes: Bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    println!("{}", String::from_utf8(bytes.to_vec()).unwrap());
}

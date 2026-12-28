use axum::Router;
use axum::body::{Body, Bytes, to_bytes};
use axum::extract::{FromRequest, Request};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::post;
use tower::ServiceExt;

struct Shout(String);

impl<S> FromRequest<S> for Shout
where
    S: Send + Sync,
{
    type Rejection = (StatusCode, &'static str);

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        // String is an extractor too: it reads the whole body as text
        let text: String = match String::from_request(request, state).await {
            Ok(text) => text,
            Err(_) => return Err((StatusCode::BAD_REQUEST, "body is not text")),
        };
        if text.trim().is_empty() {
            return Err((StatusCode::UNPROCESSABLE_ENTITY, "say something"));
        }
        Ok(Shout(text.to_uppercase()))
    }
}

async fn echo(Shout(text): Shout) -> String {
    text
}

#[tokio::main]
async fn main() {
    let app: Router = Router::new().route("/echo", post(echo));
    for body in ["hello", "   "] {
        let request: Request = Request::post("/echo").body(Body::from(body)).unwrap();
        let response: Response = app.clone().oneshot(request).await.unwrap();
        let status: StatusCode = response.status();
        let bytes: Bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        println!("{body:?} -> {status} {}", String::from_utf8_lossy(&bytes));
    }
}

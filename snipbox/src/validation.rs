use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{FromRequest, Request};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Debug, Default)]
pub struct FieldErrors(BTreeMap<&'static str, &'static str>);

impl FieldErrors {
    pub fn add(&mut self, field: &'static str, message: &'static str) {
        self.0.insert(field, message);
    }
}

impl IntoResponse for FieldErrors {
    fn into_response(self) -> Response {
        let body: Value = json!({ "errors": self.0 });
        (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
    }
}

pub trait Validate: Sized {
    type Raw: DeserializeOwned;
    fn validate(raw: Self::Raw) -> Result<Self, FieldErrors>;
}

pub struct ValidJson<T>(pub T);

impl<S, T> FromRequest<S> for ValidJson<T>
where
    S: Send + Sync,
    T: Validate,
{
    type Rejection = Response;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let raw: T::Raw = match Json::<T::Raw>::from_request(request, state).await {
            Ok(Json(raw)) => raw,
            Err(rejection) => return Err(body_error(rejection)),
        };
        match T::validate(raw) {
            Ok(value) => Ok(ValidJson(value)),
            Err(errors) => Err(errors.into_response()),
        }
    }
}

fn body_error(rejection: JsonRejection) -> Response {
    let body: Value = json!({ "errors": { "body": rejection.body_text() } });
    (rejection.status(), Json(body)).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{Bytes, to_bytes};

    #[tokio::test]
    async fn field_errors_become_a_422_json() {
        let mut errors: FieldErrors = FieldErrors::default();
        errors.add("password", "password must be 8 to 128 bytes long");
        errors.add("email", "email must contain @");

        let response: Response = errors.into_response();
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

        let bytes: Bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let text: String = String::from_utf8(bytes.to_vec()).unwrap();
        println!("{text}");
        assert_eq!(
            text,
            r#"{"errors":{"email":"email must contain @","password":"password must be 8 to 128 bytes long"}}"#
        );
    }
}

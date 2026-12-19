use crate::routes::Context;
use crate::status::StatusCode;

pub fn home(_context: &Context) -> (StatusCode, String) {
    (StatusCode::Ok, "welcome".to_string())
}

pub fn list_users(context: &Context) -> (StatusCode, String) {
    let body = match context.query.get("page") {
        Some(page) => format!("users, page {page}"),
        None => "all users".to_string(),
    };
    (StatusCode::Ok, body)
}

pub fn create_user(context: &Context) -> (StatusCode, String) {
    (
        StatusCode::Created,
        format!("user created: {}", context.body),
    )
}

pub fn get_user(context: &Context) -> (StatusCode, String) {
    let body = match context.params.get("id") {
        Some(id) => format!("user {id}"),
        None => "no id".to_string(),
    };
    (StatusCode::Ok, body)
}

pub fn big(_context: &Context) -> (StatusCode, String) {
    (StatusCode::Ok, "hello ".repeat(20_000))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn creating_a_user_answers_201() {
        let context = Context {
            params: HashMap::new(),
            query: HashMap::new(),
            body: "name=sachin".to_string(),
        };
        let (status, body) = create_user(&context);
        assert_eq!(status, StatusCode::Created);
        assert_eq!(body, "user created: name=sachin");
    }
}

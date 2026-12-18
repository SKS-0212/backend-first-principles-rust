use crate::routes::Context;

pub fn home(_context: &Context) -> String {
    "welcome".to_string()
}

pub fn list_users(context: &Context) -> String {
    match context.query.get("page") {
        Some(page) => format!("users, page {page}"),
        None => "all users".to_string(),
    }
}

pub fn create_user(context: &Context) -> String {
    format!("user created: {}", context.body)
}

pub fn get_user(context: &Context) -> String {
    match context.params.get("id") {
        Some(id) => format!("user {id}"),
        None => "no id".to_string(),
    }
}

pub fn big(_context: &Context) -> String {
    "hello ".repeat(20_000)
}

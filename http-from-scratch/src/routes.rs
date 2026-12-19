use crate::status::StatusCode;
use std::collections::HashMap;

pub struct Context {
    pub params: HashMap<String, String>,
    pub query: HashMap<String, String>,
    pub body: String,
}

pub type Handler = fn(&Context) -> (StatusCode, String);

pub struct Route {
    pub method: &'static str,
    pub path: &'static str,
    pub handler: Handler,
}

pub enum RouteMatch {
    Found(Handler, HashMap<String, String>),
    MethodNotAllowed(Vec<&'static str>),
    NotFound,
}

pub fn find_route(routes: &[Route], method: &str, path: &str) -> RouteMatch {
    let mut allowed: Vec<&'static str> = Vec::new();

    for route in routes {
        if let Some(params) = match_path(route.path, path) {
            if route.method == method {
                return RouteMatch::Found(route.handler, params);
            }

            allowed.push(route.method);
        }
    }

    if allowed.is_empty() {
        RouteMatch::NotFound
    } else {
        RouteMatch::MethodNotAllowed(allowed)
    }
}

pub fn match_path(pattern: &str, path: &str) -> Option<HashMap<String, String>> {
    let pattern_parts: Vec<&str> = pattern.split('/').collect();
    let path_parts: Vec<&str> = path.split('/').collect();

    if pattern_parts.len() != path_parts.len() {
        return None;
    }

    let mut params: HashMap<String, String> = HashMap::new();

    for (expected, actual) in pattern_parts.iter().zip(path_parts.iter()) {
        if let Some(name) = expected.strip_prefix(':') {
            if actual.is_empty() {
                return None;
            }
            params.insert(name.to_string(), actual.to_string());
        } else if expected != actual {
            return None;
        }
    }
    Some(params)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list_users(_context: &Context) -> (StatusCode, String) {
        (StatusCode::Ok, "all users".to_string())
    }

    fn create_user(_context: &Context) -> (StatusCode, String) {
        (StatusCode::Created, "user created".to_string())
    }

    const ROUTES: &[Route] = &[
        Route {
            method: "GET",
            path: "/users",
            handler: list_users,
        },
        Route {
            method: "POST",
            path: "/users",
            handler: create_user,
        },
    ];

    #[test]
    fn picks_the_handler_by_method_and_path() {
        let context = Context {
            params: HashMap::new(),
            query: HashMap::new(),
            body: String::new(),
        };
        let RouteMatch::Found(handler, _) = find_route(ROUTES, "GET", "/users") else {
            panic!("GET /users was not found");
        };
        assert_eq!(handler(&context), (StatusCode::Ok, "all users".to_string()));

        let RouteMatch::Found(handler, _) = find_route(ROUTES, "POST", "/users") else {
            panic!("POST /users was not found");
        };
        assert_eq!(
            handler(&context),
            (StatusCode::Created, "user created".to_string())
        );
    }

    #[test]
    fn unknown_path_is_not_found() {
        assert!(matches!(
            find_route(ROUTES, "GET", "/banana"),
            RouteMatch::NotFound
        ));
    }

    #[test]
    fn static_path_must_be_the_same() {
        assert!(match_path("/users", "/users").is_some());
        assert!(match_path("/users", "/banana").is_none());
        assert!(match_path("/", "/").is_some());
    }

    #[test]
    fn dynamic_part_is_captured() {
        let params = match_path("/users/:id", "/users/42").unwrap();
        assert_eq!(params.get("id").unwrap(), "42");
    }

    #[test]
    fn two_dynamic_parts() {
        let params = match_path("/users/:id/posts/:post_id", "/users/42/posts/7").unwrap();
        assert_eq!(params.get("id").unwrap(), "42");
        assert_eq!(params.get("post_id").unwrap(), "7");
    }

    #[test]
    fn a_different_number_of_parts_does_not_match() {
        assert!(match_path("/users/:id", "/users").is_none());
        assert!(match_path("/users/:id", "/users/42/posts").is_none());
    }

    #[test]
    fn an_empty_dynamic_part_does_not_match() {
        assert!(match_path("/users/:id", "/users/").is_none());
    }

    #[test]
    fn known_path_with_another_method_lists_the_allowed_ones() {
        let RouteMatch::MethodNotAllowed(allowed) = find_route(ROUTES, "DELETE", "/users") else {
            panic!("DELETE /users should not be allowed");
        };
        assert_eq!(allowed, vec!["GET", "POST"]);
    }
}

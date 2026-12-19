#[derive(Debug, PartialEq)]
pub enum StatusCode {
    Ok,
    Created,
    NotModified,
    BadRequest,
    NotFound,
    MethodNotAllowed,
}

impl StatusCode {
    pub fn code(&self) -> u16 {
        match self {
            StatusCode::Ok => 200,
            StatusCode::Created => 201,
            StatusCode::NotModified => 304,
            StatusCode::BadRequest => 400,
            StatusCode::NotFound => 404,
            StatusCode::MethodNotAllowed => 405,
        }
    }

    pub fn reason(&self) -> &'static str {
        match self {
            StatusCode::Ok => "OK",
            StatusCode::Created => "Created",
            StatusCode::NotModified => "Not Modified",
            StatusCode::BadRequest => "Bad Request",
            StatusCode::NotFound => "Not Found",
            StatusCode::MethodNotAllowed => "Method Not Allowed",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gives_the_number() {
        assert_eq!(StatusCode::Ok.code(), 200);
        assert_eq!(StatusCode::Created.code(), 201);
        assert_eq!(StatusCode::NotModified.code(), 304);
        assert_eq!(StatusCode::BadRequest.code(), 400);
    }

    #[test]
    fn gives_the_reason_text() {
        assert_eq!(StatusCode::Ok.reason(), "OK");
        assert_eq!(StatusCode::Created.reason(), "Created");
        assert_eq!(StatusCode::NotModified.reason(), "Not Modified");
        assert_eq!(StatusCode::BadRequest.reason(), "Bad Request");
    }
}

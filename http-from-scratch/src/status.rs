pub enum StatusCode {
    Ok,
    NotModified,
    BadRequest,
}

impl StatusCode {
    pub fn code(&self) -> u16 {
        match self {
            StatusCode::Ok => 200,
            StatusCode::NotModified => 304,
            StatusCode::BadRequest => 400,
        }
    }

    pub fn reason(&self) -> &'static str {
        match self {
            StatusCode::Ok => "OK",
            StatusCode::NotModified => "Not Modified",
            StatusCode::BadRequest => "Bad Request",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gives_the_number() {
        assert_eq!(StatusCode::Ok.code(), 200);
        assert_eq!(StatusCode::NotModified.code(), 304);
        assert_eq!(StatusCode::BadRequest.code(), 400);
    }

    #[test]
    fn gives_the_reason_text() {
        assert_eq!(StatusCode::Ok.reason(), "OK");
        assert_eq!(StatusCode::NotModified.reason(), "Not Modified");
        assert_eq!(StatusCode::BadRequest.reason(), "Bad Request");
    }
}

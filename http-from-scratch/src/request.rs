pub struct RequestLine {
    pub method: String,
    pub path: String,
    pub version: String,
}

pub fn parse_request_line(line: &str) -> Option<RequestLine> {
    let mut parts = line.split(' ');

    let method = parts.next()?.to_string();
    let path = parts.next()?.to_string();
    let version = parts.next()?.to_string();

    if parts.next().is_some() {
        return None;
    }

    if !version.starts_with("HTTP/") {
        return None;
    }

    Some(RequestLine {
        method,
        path,
        version,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_method_path_and_version() {
        let line = parse_request_line("GET /hello HTTP/1.1").unwrap();
        assert_eq!(line.method, "GET");
        assert_eq!(line.path, "/hello");
        assert_eq!(line.version, "HTTP/1.1");
    }

    #[test]
    fn keeps_the_query_string_in_the_path() {
        let line = parse_request_line("GET /hello?name=sachin HTTP/1.1").unwrap();
        assert_eq!(line.path, "/hello?name=sachin");
    }

    #[test]
    fn rejects_a_line_with_missing_parts() {
        assert!(parse_request_line("").is_none());
        assert!(parse_request_line("GET").is_none());
        assert!(parse_request_line("GET /hello").is_none());
    }

    #[test]
    fn rejects_extra_parts() {
        assert!(parse_request_line("GET /hello world HTTP/1.1").is_none());
        assert!(parse_request_line("GET /hello HTTP/1.1 extra").is_none());
    }

    #[test]
    fn rejects_a_version_that_is_not_http() {
        assert!(parse_request_line("GET /hello BANANA/1.1").is_none());
        assert!(parse_request_line("GET /hello xHTTP/1.1").is_none());
    }
}

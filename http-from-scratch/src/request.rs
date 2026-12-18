use std::collections::HashMap;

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

pub fn parse_headers(text: &str) -> Option<HashMap<String, String>> {
    let mut headers: HashMap<String, String> = HashMap::new();

    for line in text.lines() {
        let (name, value) = line.split_once(':')?;
        headers.insert(name.to_lowercase(), value.trim().to_string());
    }

    Some(headers)
}

pub fn is_complete(data: &[u8]) -> bool {
    let Some(end) = data.windows(4).position(|w| w == b"\r\n\r\n") else {
        return false;
    };
    let head = String::from_utf8_lossy(&data[..end]);
    let (_, header_text) = head.split_once("\r\n").unwrap_or((&head, ""));
    let Some(headers) = parse_headers(header_text) else {
        return true;
    };

    let promised: usize = headers
        .get("content-length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);

    let arrived = data.len() - (end + 4);

    arrived >= promised
}

pub fn split_query(target: &str) -> (&str, HashMap<String, String>) {
    let (path, query_text) = target.split_once('?').unwrap_or((target, ""));

    let mut query = HashMap::new();

    for pair in query_text.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        query.insert(name.to_string(), value.to_string());
    }

    (path, query)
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

    #[test]
    fn parses_headers_into_a_map() {
        let headers = parse_headers("Host: 127.0.0.1:7878\r\nAccept: */*").unwrap();
        assert_eq!(headers.len(), 2);
        assert_eq!(headers.get("host").unwrap(), "127.0.0.1:7878");
        assert_eq!(headers.get("accept").unwrap(), "*/*");
    }

    #[test]
    fn header_names_ignore_case() {
        let headers = parse_headers("CONTENT-Length: 5").unwrap();
        assert_eq!(headers.get("content-length").unwrap(), "5");
    }

    #[test]
    fn no_headers_gives_an_empty_map() {
        assert!(parse_headers("").unwrap().is_empty());
    }

    #[test]
    fn rejects_a_header_without_a_colon() {
        assert!(parse_headers("Host: localhost\r\nbanana").is_none());
    }

    #[test]
    fn waits_for_the_blank_line() {
        assert!(!is_complete(b""));
        assert!(!is_complete(b"GET / HTTP/1.1\r\nHost: localhost\r\n"));
    }

    #[test]
    fn a_request_without_a_body_ends_at_the_blank_line() {
        assert!(is_complete(b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n"));
    }

    #[test]
    fn waits_for_the_whole_body() {
        assert!(!is_complete(
            b"POST / HTTP/1.1\r\nContent-Length: 5\r\n\r\nhel"
        ));
        assert!(is_complete(
            b"POST / HTTP/1.1\r\nContent-Length: 5\r\n\r\nhello"
        ));
    }

    #[test]
    fn stops_waiting_when_the_headers_are_broken() {
        assert!(is_complete(b"GET / HTTP/1.1\r\nbanana\r\n\r\n"));
    }
    #[test]
    fn extra_bytes_do_not_make_it_wait() {
        assert!(is_complete(
            b"POST / HTTP/1.1\r\nContent-Length: 5\r\n\r\nhello!!"
        ));
    }

    #[test]
    fn splits_the_query_from_the_path() {
        let (path, query) = split_query("/users?page=2&sort=name");
        assert_eq!(path, "/users");
        assert_eq!(query.get("page").unwrap(), "2");
        assert_eq!(query.get("sort").unwrap(), "name");
    }

    #[test]
    fn a_path_without_a_query_gives_an_empty_map() {
        let (path, query) = split_query("/users");
        assert_eq!(path, "/users");
        assert!(query.is_empty());
    }

    #[test]
    fn a_name_without_a_value_is_empty_text() {
        let (_, query) = split_query("/users?active");
        assert_eq!(query.get("active").unwrap(), "");
    }
}

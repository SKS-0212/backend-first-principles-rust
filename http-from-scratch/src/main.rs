mod compress;
mod etag;
mod handlers;
mod request;
mod routes;
mod status;

use crate::routes::{Route, RouteMatch};
use status::StatusCode;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

const CORS_HEADERS: &str = "Access-Control-Allow-Origin: http://127.0.0.1:7878\r\n\
    Access-Control-Allow-Methods: GET, POST, PUT, PATCH, DELETE\r\n\
    Access-Control-Allow-Headers: Content-Type\r\n";

const ROUTES: &[Route] = &[
    Route {
        method: "GET",
        path: "/",
        handler: handlers::home,
    },
    Route {
        method: "GET",
        path: "/users",
        handler: handlers::list_users,
    },
    Route {
        method: "POST",
        path: "/users",
        handler: handlers::create_user,
    },
    Route {
        method: "GET",
        path: "/big",
        handler: handlers::big,
    },
    Route {
        method: "GET",
        path: "/users/:id",
        handler: handlers::get_user,
    },
];

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    println!("listening on http://127.0.0.1:7878");

    for stream in listener.incoming() {
        let stream = stream.unwrap();
        thread::spawn(move || {
            handle_client(stream);
        });
    }
}

fn handle_client(mut stream: TcpStream) {
    println!("client connected");

    if let Err(e) = stream.set_read_timeout(Some(Duration::from_secs(5))) {
        eprintln!("time error: {e}");
        return;
    }

    loop {
        let mut data: Vec<u8> = Vec::new();
        let mut buf = [0u8; 4096];
        loop {
            match stream.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    println!("read {n} bytes");
                    data.extend_from_slice(&buf[..n]);
                }
                Err(e) => {
                    eprintln!("read error: {e}");
                    break;
                }
            };

            if request::is_complete(&data) {
                break;
            }
        }

        if !request::is_complete(&data) {
            return;
        }

        println!("--- {} bytes ---", data.len());
        let text = String::from_utf8_lossy(&data);
        let (head, request_body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
        let (first_line, header_text) = head.split_once("\r\n").unwrap_or((head, ""));

        let headers = request::parse_headers(header_text);
        let keep_alive = match &headers {
            Some(h) => h.get("connection").map(|v| v.as_str()) != Some("close"),
            None => false,
        };

        let accepts_gzip = match &headers {
            Some(h) => h.get("accept-encoding").is_some_and(|v| v.contains("gzip")),
            None => false,
        };

        let (status, extra_headers, body) = match (request::parse_request_line(first_line), headers)
        {
            (Some(request), Some(_)) if request.method == "OPTIONS" => {
                println!("OPTIONS {}", request.path);
                (StatusCode::Ok, String::new(), String::new())
            }
            (Some(request), Some(header)) => {
                println!("{} {} {}", request.method, request.path, request.version);
                println!("Content-Length: {:?}", header.get("content-length"));
                println!("request body: {} bytes", request_body.len());

                let (path, query) = request::split_query(&request.path);
                let (status, allow_header, body) =
                    match routes::find_route(ROUTES, &request.method, path) {
                        RouteMatch::Found(handler, params) => {
                            println!("params: {params:?}");
                            let context = routes::Context {
                                params,
                                query,
                                body: request_body.to_string(),
                            };
                            let (status, body) = handler(&context); // run the handler
                            (status, String::new(), body)
                        }
                        RouteMatch::MethodNotAllowed(allowed) => (
                            StatusCode::MethodNotAllowed,
                            format!("Allow: {}\r\n", allowed.join(", ")),
                            "method not allowed".to_string(),
                        ),
                        RouteMatch::NotFound => {
                            (StatusCode::NotFound, String::new(), "not found".to_string())
                        }
                    };
                let found = matches!(status, StatusCode::Ok);

                let etag = etag::make_etag(&body);
                let etag_header = format!("ETag: {etag}\r\n");

                let client_has_it = header.get("if-none-match") == Some(&etag);

                if found && request.method == "GET" && client_has_it {
                    (StatusCode::NotModified, etag_header, String::new())
                } else {
                    (status, format!("{allow_header}{etag_header}"), body)
                }
            }
            _ => (
                StatusCode::BadRequest,
                String::new(),
                "bad request".to_string(),
            ),
        };

        let (body_bytes, encoding_header) = if accepts_gzip && body.len() > 1000 {
            match compress::gzip(&body) {
                Ok(packed) => (packed, "Content-Encoding: gzip\r\n"),
                Err(_) => (body.into_bytes(), ""),
            }
        } else {
            (body.into_bytes(), "")
        };

        let length_header = match status {
            StatusCode::NotModified => String::new(),
            _ => format!("Content-Length: {}\r\n", body_bytes.len()),
        };

        let connection = if keep_alive { "keep-alive" } else { "close" };

        let head = format!(
            "HTTP/1.1 {} {}\r\nContent-Type: text/plain\r\n{length_header}{extra_headers}{encoding_header}Vary: Accept-Encoding\r\n{CORS_HEADERS}Connection: {connection}\r\n\r\n",
            status.code(),
            status.reason()
        );

        let mut response = head.into_bytes();
        response.extend_from_slice(&body_bytes);

        if let Err(e) = stream.write_all(&response) {
            eprintln!("write error: {e}");
            return;
        }

        if !keep_alive {
            return;
        }
    }
}

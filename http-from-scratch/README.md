# http-from-scratch

A small HTTP/1.1 server in Rust, written on a raw TCP socket. No web framework: the code reads the bytes, works out what the client wants, and writes the reply by hand.

I built it in the first week of [learning backend from first principles](../README.md), to find out what a framework does for me. It is for learning, not for production.

## Run it

```
cargo run
```

It listens on `http://127.0.0.1:7878`. Run the tests with `cargo test`.

## Try it

On Windows PowerShell, type `curl.exe` instead of `curl`.

| Command | Status | Reply |
|---|---|---|
| `curl -i http://127.0.0.1:7878/` | `200` | `welcome` |
| `curl -i http://127.0.0.1:7878/users` | `200` | `all users` |
| `curl -i "http://127.0.0.1:7878/users?page=2"` | `200` | `users, page 2` |
| `curl -i http://127.0.0.1:7878/users/42` | `200` | `user 42` |
| `curl -i -d name=sachin http://127.0.0.1:7878/users` | `201` | `user created: name=sachin` |
| `curl -i -X DELETE http://127.0.0.1:7878/users` | `405` | `method not allowed`, with `Allow: GET, POST` |
| `curl -i http://127.0.0.1:7878/banana` | `404` | `not found` |

The users aren't stored anywhere. The handlers only build a text reply.

## What it can do

- Reads requests of any length: it keeps reading until the whole body has arrived.
- Parses the request line, the headers and the query.
- Routes by method and path, with dynamic parts such as `/users/:id`.
- Answers with `200`, `201`, `304`, `400`, `404` or `405`.
- Sends an `ETag`, and answers `304` with no body when the client already has the same copy.
- Packs replies over 1000 bytes with gzip when the client accepts it. `/big` goes from 120,000 bytes to 218.
- Answers CORS preflight (`OPTIONS`) requests.
- Keeps a connection open for more requests, and closes it after 5 seconds of silence.
- Runs each client in its own thread, so a slow client doesn't block the others.

## What happens to a request

1. `main` accepts the connection and starts a thread for it.
2. `handle_client` reads until `is_complete` says the whole request is there.
3. The request line and the headers are parsed. If either is broken, the reply is `400`.
4. `split_query` cuts the query off the path.
5. `find_route` goes through the route table. The result is a handler, a `404`, or a `405` with the allowed methods.
6. The handler returns a status and a body.
7. The server adds the headers, packs the body if that helps, and sends everything.
8. If the client wants to keep the connection, it goes back to step 2.

## The files

| File | What it does |
|---|---|
| `src/main.rs` | The route table, the connection loop and the response |
| `src/request.rs` | Reads the request line, headers and query, and checks if a request is complete |
| `src/routes.rs` | Finds the handler for a method and path |
| `src/handlers.rs` | One function per route |
| `src/status.rs` | The status codes and their text |
| `src/etag.rs` | Makes an ETag from the body |
| `src/compress.rs` | gzip, with the `flate2` crate (the only dependency) |
| `examples/` | The small steps that led here, from a TCP server that only says "hello" to parsing headers |

## What it doesn't do

- No limit on the size of a body.
- A `Content-Length` that isn't a number counts as 0. It should get a `400`.
- `%20` and other encoded characters in a query aren't decoded.
- A `201` should also say where the new thing is, in a `Location` header.
- The plain and the gzip version of a page share one ETag.
- No HTTPS.
- No test sends a real request through the whole server. I check that by hand with curl.

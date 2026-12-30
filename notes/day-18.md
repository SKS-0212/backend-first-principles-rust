# FP Day 18: middleware and request context

Video: [10. What are controllers, services, repositories, middlewares and request context?](https://www.youtube.com/watch?v=hyc-7w3pee8&t=1800s), 30:00 to the end.

Today snipbox got its first middleware, in `src/middleware.rs`. It wraps every request: it logs it, times it, gives it an id, and leaves that id in the request for handlers to read.

## What middleware is

Middleware **wraps** the handler. Code before `next.run(request).await` runs on the way in, and code after it runs on the way out. It can also stop early and never call the handler.

```
request  ──► log_request ──► router ──► handler
response ◄── log_request ◄── router ◄── handler
```

My answers, with corrections:
1. **Middleware** is a function that sits between the request and the handler. *More exactly, it wraps the handler: some code before it, some after it.*
2. **Jobs it does so handlers don't repeat them:** error handling and CORS. *Also logging, auth, rate limits, compression, security headers. A request id is something middleware adds, not checks.*
3. **Order matters**, and logging goes before auth. *Right: logging on the outside sees every request, even the ones auth rejects. The outermost layer runs first on the way in and last on the way out.*
4. **Request context** is data kept for one request's lifetime. *Right. In axum it's the request's extensions, and the key is a type, not a string.*
5. **If auth returns 401, the handler doesn't run.** *Right. And a logger outside it does see the 401: whatever comes back through `next.run()` passes through it.*

## The code

```rust
#[derive(Clone)]
pub struct RequestId(pub String);

pub async fn log_request(mut request: Request, next: Next) -> Response {
    let id: String = new_request_id();
    request.extensions_mut().insert(RequestId(id.clone())); // request context

    // next.run() takes the request, so save what the log line needs first
    let method: Method = request.method().clone();
    let path: String = request.uri().path().to_string();
    let start: Instant = Instant::now();

    let mut response: Response = next.run(request).await; // the router and handler run here

    let value: HeaderValue = HeaderValue::from_str(&id).unwrap();
    response.headers_mut().insert("x-request-id", value);
    let took: Duration = start.elapsed();

    println!("{id} {method} {path} -> {} in {took:?}", response.status());
    response
}
```

In `main.rs` it goes **last** in the chain, so it wraps everything above it, the fallback too:

```rust
let app: Router = Router::new()
    .route("/", get(home))
    .nest("/api/v1", api)
    .fallback(not_found)
    .layer(from_fn(middleware::log_request));
```

A route added after `.layer(...)` would not be logged.

## How `api` and `app` fit together

- `api` holds paths without the prefix: `/users`, `/users/{id}`.
- `.merge(snippets::router())` and `.merge(auth::router())` put those routes into `api` at the same level, with no prefix.
- `.nest("/api/v1", api)` mounts all of `api` under `/api/v1`. `app` cuts off `/api/v1` and `api` sees only the rest (`/users/7`).
- `.fallback(not_found)` catches what nothing matched, like `/zzz` or `/users` without the prefix.

## What the log showed

```
GET /api/v1/snippets -> 200 OK in 229.4µs
POST /api/v1/signup -> 201 Created in 23.1532ms
GET /zzz -> 404 Not Found
GET /api/v1/me -> 401 Unauthorized
```

- I guessed signup was slower because of the store. It is slower, 100 times slower, but the store insert takes less than a microsecond. The time goes to **argon2** hashing the password, which is slow on purpose (day 11).
- `/api/v1/me` with no token is logged as a 401 even though its handler never ran: the `AuthUser` extractor rejected it inside the router, and the response still came back out through the logger.

## Request id

Every request gets 8 random bytes in hex (16 characters). The id goes into the log line and into an `x-request-id` header. A user who reports a failed request sends the id, and I can find that exact log line.

I first copied `[u8; 32]` from `new_session_id`. That made a 64-character id. A session id is a secret, so it must be impossible to guess (32 bytes). A request id isn't a secret; it only needs to be unique enough to find one log line, and short enough to copy.

## Request context

The middleware puts the id into the request's extensions, and any handler can take it out:

```rust
async fn not_found(Extension(request_id): Extension<RequestId>) -> (StatusCode, String) {
    (StatusCode::NOT_FOUND, format!("not found (request id {})", request_id.0))
}
```

```
x-request-id: f3c18aae641eb58c
not found (request id f3c18aae641eb58c)
f3c18aae641eb58c GET /zzz -> 404 Not Found in 78µs
```

The same id shows up in the header, the body and the log line.

- The key is the **type**, so `RequestId` is a newtype: a plain `String` could clash with any other string someone stores.
- It needs `#[derive(Clone)]`, because `Extension` hands each handler its own copy.
- If no middleware inserted it, `Extension<RequestId>` fails and the request gets a 500. The layer has to wrap every route that asks for it.

## Why auth stays an extractor

The plan said to also write auth as middleware. Snipbox already has the `AuthUser` extractor (day 12): a route that needs a user asks for `AuthUser`, and a route that doesn't need one leaves it out. In axum that's the usual way to protect a route. Auth middleware makes sense when a whole group of routes needs it, so it can wait until snippets get owners.

## Example files

| File | Shows |
|---|---|
| `examples/middleware1.rs` | the order: in, handler, out, also for a 404 |
| `examples/timing1.rs` | `Instant::now()` and `.elapsed()` |
| `examples/header1.rs` | changing the response on the way out (`let mut response`) |
| `examples/extensions1.rs` | a middleware inserts `Visitor`, a handler reads `Extension<Visitor>` |

Mistakes:
- The IDE imported `std::fmt::from_fn` instead of `axum::middleware::from_fn`, which gave error E0593 ("expected function that takes 1 argument"). Check that a suggested import starts with `axum::`.
- `[u8; 32]` copied from the session id (see above).

## Tests (written by Claude)

In `src/middleware.rs`, with a small router of its own:

| Test | Checks |
|---|---|
| `response_has_a_16_char_hex_request_id` | the header is 16 hex characters |
| `handler_sees_the_same_id_as_the_header` | the handler's `Extension<RequestId>` equals the header |
| `every_request_gets_a_new_id` | two requests, two ids |
| `a_404_still_gets_an_id` | the layer wraps unmatched paths too |

`cargo test`: **39 passed** (35 from before, 4 new). `cargo clippy --all-targets`: no warnings in the app code.

## Questions to test myself

1. Why must method and path be saved before `next.run(request)`? *`next.run` takes the request by value, so it's gone after that line.*
2. Why does the layer go last in the chain? *`.layer()` wraps only what was added before it.*
3. Why did `/api/v1/me` show 401 in the log when its handler never ran? *The logger wraps everything inside, and gets whatever response comes back.*
4. Why 8 bytes for a request id but 32 for a session id? *The session id is a secret that must not be guessed; the request id only has to be unique enough to find a log line.*
5. Why is `RequestId` its own type instead of a `String`? *Extensions are keyed by type. Its own type means nothing else can clash with it.*

## Still open

- The log uses `println!`. Real logging (levels, structured fields) is the logging day.
- No auth middleware yet; snippets still have no owner.
- No CORS or rate-limit layer yet.

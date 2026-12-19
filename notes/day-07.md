# FP Day 7: recap of week 1

No new video. I fixed two leftovers in the server, wrote its README and looked back at the week.

## The week in one table

| Day | Idea | In one line |
|---|---|---|
| 1 | Think in logic | Frameworks change. HTTP, databases and queues stay. |
| 2 | What a backend is | A program that listens on a port and answers. |
| 3 | HTTP is text | A request line, headers, a blank line, then the body. |
| 4 | Methods and CORS | One read is not one request. The browser asks first (`OPTIONS`). |
| 5 | Status codes, caching, gzip | The server can send less: `304` sends nothing, gzip sends it packed. |
| 6 | Routing | Method and path together choose the handler. |

## Fix 1: a 405 now says what is allowed

A `405` means: this path exists, but not with this method. HTTP says the reply must list the methods that do work:

```
HTTP/1.1 405 Method Not Allowed
Allow: GET, POST
```

Before, `find_route` only remembered yes or no (`path_exists`). Now it collects the method of every row whose path matches:

- the list is empty: no row has this path, so `404`
- the list isn't empty: the path exists, so `405` with the list

## Fix 2: creating something answers 201

`POST /users` answered `200 OK`. The right status is `201 Created`.

The router can't know this. Only the handler knows what it did, so each handler now returns two things, a status and a body:

```rust
pub type Handler = fn(&Context) -> (StatusCode, String);
```

## What I built

- `src/routes.rs`: `MethodNotAllowed` carries the list of allowed methods.
- `src/handlers.rs`: every handler returns its own status.
- `src/status.rs`: `201 Created`.
- `src/main.rs`: sends the `Allow` header.
- `README.md` for `http-from-scratch`.
- 34 tests in total.

## What I learned by running it

- **A lifetime error can be a logic bug.** I wrote `allowed.push(method)` and Rust refused it. `method` is what the client asked for, and that text is gone after the request. I needed `route.method`, which is written in the code and lives for the whole program (`'static`). With the wrong one, the server would have said "DELETE is not allowed. Allowed: DELETE, DELETE."
- When an enum variant gets a value inside it, every place that uses the variant has to change, including old tests. The compiler lists them all.
- An old test that no longer fits is removed or rewritten. The new test checks the same thing and more.
- Without `\r\n` after a header, the next header sticks to it. The client sees one broken line: `Allow: GET, POSTETag: "1989670131073860476"`.

## Questions to test myself

1. Why does the server read in a loop? *One read gives only the bytes that have arrived so far. The body may need more.*
2. What ends the headers? *An empty line: `\r\n\r\n`.*
3. 404 or 405? *404: no row has this path. 405: the path exists, but not with this method.*
4. Does a `304` have a body? *No. The client uses the copy it already has.*
5. Why a thread per client? *With one thread, a silent client makes everyone else wait.*
6. Why does the browser send `OPTIONS` first? *To ask if a page from another origin is allowed to send this request.*

## Still open

These stay open. axum handles most of them, and I'll meet them again in `snipbox`.

- no limit on the body size, and a broken `Content-Length` counts as 0
- encoded characters in the query (`%20`) aren't decoded
- a `201` should have a `Location` header
- the plain and gzip versions share one ETag
- no test sends a whole request through the server

## Post idea

The first weekly thread: "My tests passed. My server was still wrong. 6 things HTTP taught me."

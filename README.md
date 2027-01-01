---
total: 74
unit: days
---
# Backend from first principles, in Rust 🦀

I'm learning backend engineering from the ground up and building every idea myself in Rust. I post what I learn on X every day.

I'm following the [Backend from first principles](https://www.youtube.com/playlist?list=PLui3EUkuMTPgZcV0QhQrOcwMPcBCcd_Q1) playlist by Sriniously.

The rule: understand the logic underneath before reaching for a framework. So the first server is written on a raw TCP socket, and the framework (axum) only comes in once I know what it hides.

## What's in here

| Folder | What it is |
|---|---|
| [`http-from-scratch/`](http-from-scratch/README.md) | An HTTP/1.1 server and router on a raw TCP socket, with no framework *(FP day 2)* |
| [`snipbox/`](snipbox/) | A code-snippet sharing API that grows with each topic: auth, Postgres, caching, queues, search, realtime, deployment *(FP day 8)* |
| `notes/` | My notes for each day |
| `ROADMAP.md` | The full 74-day plan |

## Progress

| Day | Topic | Notes |
|---|---|---|
| 1 | The roadmap: think in logic, not frameworks | [day-01](notes/day-01.md) |
| 2 | What a backend is: a raw TCP echo server, one client at a time | [day-02](notes/day-02.md) |
| 3 | HTTP is text: reading and parsing a real request | [day-03](notes/day-03.md) |
| 4 | Methods, idempotency and CORS: headers, full bodies, answering a preflight | [day-04](notes/day-04.md) |
| 5 | Status codes, ETag and 304, gzip, keep-alive, a thread per client | [day-05](notes/day-05.md) |
| 6 | Routing: a hand-written router with `/users/:id`, queries, 404 and 405 | [day-06](notes/day-06.md) |
| 7 | Recap of week 1: `Allow` header, `201 Created`, the server's README | [day-07](notes/day-07.md) |
| 8 | axum: the same routes in 37 lines, extractors, nested routes, async and await | [day-08](notes/day-08.md) |
| 9 | Serialization: serde, JSON in and out of axum, 415 vs 400 vs 422, JSON vs binary | [day-09](notes/day-09.md) |
| 10 | Snippet CRUD kept in memory: shared state with `Arc<RwLock>`, 201, 200, 204 and 404 | [day-10](notes/day-10.md) |
| 11 | Auth part 1: sessions vs tokens, signup with argon2 inside `spawn_blocking`, 409 and 422 | [day-11](notes/day-11.md) |
| 12 | Auth part 2: login with a session cookie and a JWT, `/me`, logout, an `AuthUser` extractor | [day-12](notes/day-12.md) |
| 13 | Auth part 3: timing leak fixed with a dummy hash, roles, an `AdminUser` extractor for 401 vs 403, API keys hashed with SHA-256 | [day-13](notes/day-13.md) |
| 14 | Recap of week 2: 15 auth tests with `oneshot`, argon2 optimized in debug builds, clippy clean | [day-14](notes/day-14.md) |
| 15 | Validation part 1: syntactic, semantic and type checks; `Email` and `SnippetTitle` newtypes with `TryFrom` (parse, don't validate), 422 at the door | [day-15](notes/day-15.md) |
| 16 | Validation part 2: trim and lowercase before checking, a `Password` type, every error at once with a `Validate` trait and a `ValidJson<T>` extractor, JSON 422 | [day-16](notes/day-16.md) |
| 17 | Layers: snippets split into handler, service and repo, with tests first; the service has its own error, one `status_for` turns it into a status code | [day-17](notes/day-17.md) |
| 18 | Middleware and request context: one `log_request` layer that logs and times every request, gives it an `x-request-id`, and leaves a `RequestId` in the request extensions for handlers | [day-18](notes/day-18.md) |
| 19 | REST design, part 1: resources, URI rules, safe and idempotent methods; the whole snipbox API reviewed and redesigned in [`snipbox/docs/api.md`](snipbox/docs/api.md) | [day-19](notes/day-19.md) |
| 20 | Pagination, filtering, sorting: `GET /snippets?language=&sort=&page=&limit=` returns `{ data, page, limit, total }`; sort, filter, count, then page; offset now, cursor on the database days | [day-20](notes/day-20.md) |

# Backend from First Principles, in Rust: learn-in-public roadmap

Source: the YouTube playlist **"Backend from first principles"** by Sriniously (31 videos, about 34 hours).
https://www.youtube.com/playlist?list=PLui3EUkuMTPgZcV0QhQrOcwMPcBCcd_Q1

The plan: **74 days**, one post on X every day. Each day you watch one segment, build that idea in Rust, and post what you learned. Every 7th day is a recap day with a weekly thread and time to fix anything left over.

---

## 1. What you build

Two crates, created only when the roadmap reaches them:

| Crate | Days | What it is |
|---|---|---|
| `http-from-scratch` | 2 to 7 | An HTTP/1.1 server and router on raw `std::net::TcpListener`, with no frameworks. You feel what axum later hides. |
| `snipbox` | 8 to 74 | A **code-snippet sharing API** that grows one video at a time. It ends up with users, auth, Postgres, a Redis cache, background jobs, search, file attachments, live comments, webhooks, OpenAPI docs, Docker, CI and a deployment. |

Why snippets: the domain is small, but it needs every topic in the playlist (search over code, uploads, realtime comments, webhooks), and developers on X understand it at a glance.

Folder: `D:\Rust\backend\first-principles\`
- `http-from-scratch\` (Day 2)
- `snipbox\` (Day 8)
- `notes\day-NN.md`: your own notes for each day, written in your own words. These are the raw material for your posts.

## 2. Rust stack (added on the day it is needed)

| Topic | Crates and tools |
|---|---|
| Async runtime, HTTP | `tokio`, `axum`, `tower`, `tower-http` |
| Serialization | `serde`, `serde_json`, `postcard` (only for a size comparison) |
| Auth | `argon2`, `jsonwebtoken`, `axum-extra` (cookies), `rand` |
| Validation | newtypes with `TryFrom`, `validator` |
| Database | Postgres 16 in Docker, `sqlx` (migrations, `query!` macros) |
| Cache | `moka` (in-process), Redis with the `redis` crate |
| Jobs | your own Postgres queue (`FOR UPDATE SKIP LOCKED`) |
| Search | Postgres full-text search first, then Elasticsearch over its REST API with `reqwest` |
| Errors | `thiserror` in the library, `anyhow` in binaries |
| Config | `figment` or `config`, `secrecy`, `dotenvy` |
| Observability | `tracing`, `tracing-subscriber` (JSON), `metrics` + Prometheus, OpenTelemetry + Jaeger |
| Security | `tower_governor` (rate limits), `tower-http` headers and CORS, `cargo audit`, `cargo deny` |
| Performance | `oha` (load testing), `cargo flamegraph`, `rayon` |
| Object storage | MinIO in Docker, `aws-sdk-s3` (presigned URLs) |
| Realtime | axum SSE and WebSockets, Redis pub/sub |
| Testing | `cargo test`, hand-written fakes or `mockall`, `#[sqlx::test]`, `tower::ServiceExt::oneshot`, `cargo-llvm-cov` |
| API contract | `utoipa`, Swagger UI or Scalar |
| Webhooks | `hmac`, `sha2` |
| DevOps | multi-stage Dockerfile with `cargo-chef`, Docker Compose, GitHub Actions, a host such as Fly.io or a small VPS |

## 3. The daily loop (about 2 hours)

1. **Watch** (25 to 45 minutes): only that day's segment. Pause and write `notes\day-NN.md` in your own words.
2. **Build** (60 to 75 minutes): the "Build in Rust" task for the day. Code first, then `cargo clippy` and `cargo test`.
3. **Format**: `cargo fmt` once at the end of the day.
4. **Post** (15 minutes): use the post angle in the table and the template in section 6.

If a day runs long, finish it the next day and keep the day number. A recap day absorbs the slip. **Post every day anyway**, even when you are stuck. "Today I got stuck on X, here is why" is a good learn-in-public post.

Segment times such as `0:00–0:26` are approximate splits of long videos. Stop at the nearest natural topic break.

---

## 4. Day-by-day plan

### Phase 0: Why backend (Days 1 to 2)

| Day | Video (segment) | Learn | Build in Rust | X post angle |
|---|---|---|---|---|
| 1 | V1 Roadmap (31m) | The map of everything ahead | Install Rust, Docker Desktop, `curl`, `oha`. Create the folder and a public GitHub repo. | Announcement post (draft in section 6). |
| 2 | V2, V3, V4 (33m) | What a backend is, and why first principles | `http-from-scratch`: a TCP echo server with `TcpListener`, tested with `curl` or `telnet` | "A backend is just a program listening on a port. Here it is in 20 lines of Rust." |

### Phase 1: The request (Days 3 to 10)

| Day | Video (segment) | Learn | Build in Rust | X post angle |
|---|---|---|---|---|
| 3 | V5 HTTP (0:00–16:23) | What HTTP is, statelessness, its versions, the message shape, headers | Read raw bytes from the socket, parse the request line (method, path, version) | "Every HTTP request is just text. Here is one I caught on a raw socket." |
| 4 | V5 HTTP (16:23–38:51) | Methods, headers, idempotency, CORS preflight | Parse headers into a `HashMap`, read the body using `Content-Length`, answer `OPTIONS` | "GET vs POST vs PUT: idempotency explained with curl." |
| 5 | V5 HTTP (38:51–1:18:00) | Status codes, HTTP caching, compression, keep-alive, HTTPS | A `StatusCode` enum, `ETag` returning `304`, gzip with `flate2`, keep-alive loop | "I implemented ETag by hand. Here is how a 304 saves bandwidth." |
| 6 | V6 Routing (24m) | Static and dynamic routes, query params, 404 vs 405 | A hand-written router: match method and path, capture `/users/:id`, parse `?q=` | "Writing a router from scratch taught me what frameworks do for free." |
| 7 | **Recap 1** | Review week 1 | README for `http-from-scratch`, fix leftovers | Weekly thread: 6 things I learned about HTTP by not using a framework. |
| 8 | (no video) | What axum hides: tokio, extractors, `Router` | Create `snipbox`. Port the same routes to axum with `Path`, `Query`, `/api/v1` nesting and a fallback | "My 200-line raw server vs 25 lines of axum: side by side." |
| 9 | V7 Serialization (21m) | Wire formats, JSON, text vs binary | `serde` deep dive: `rename_all`, `Option`, tagged enums, `skip`. Compare JSON vs `postcard` size | "Same struct: 112 bytes as JSON, 31 as binary. When does that matter?" |
| 10 | (build day) | Using the right status codes | `Snippet` CRUD kept in memory (`Arc<RwLock<HashMap>>`) returning 201, 200, 204 and 404 | "My first real API: snippet CRUD. Every status code is chosen on purpose." |

### Phase 2: Who are you, and is this valid? (Days 11 to 22)

| Day | Video (segment) | Learn | Build in Rust | X post angle |
|---|---|---|---|---|
| 11 | V8 Auth (0:00–0:32) | History, sessions vs tokens, stateful vs stateless | Signup with `argon2` hashing inside `spawn_blocking` | "Why password hashing is slow on purpose (and why I run it off the async runtime)." |
| 12 | V8 Auth (0:32–1:04) | Cookies, sessions, JWT | Login: session cookie (`HttpOnly`, `SameSite`) plus a JWT access token. An `AuthUser` extractor | "Sessions vs JWT: I built both. Here is when I would pick each." |
| 13 | V8 Auth (1:04–1:35) | Authorization, RBAC, OAuth, API keys, timing attacks | Roles (user, admin) and hashed API keys. Generic "invalid credentials" errors | "401 vs 403, in one diagram." |
| 14 | **Recap 2** | Review week 2 | Tests for auth, fix leftovers | Weekly thread: auth from first principles in Rust. |
| 15 | V9 Validation (0:00–0:21) | Syntactic, semantic and type validation, and where each belongs | Newtypes `Email`, `Username`, `SnippetTitle` with `TryFrom` (parse, don't validate) | "Parse, don't validate: make invalid data impossible to hold in Rust." |
| 16 | V9 Validation (0:21–0:42) | Transformations, error shape | Trim and lowercase input, a `ValidJson<T>` extractor, 422 with per-field errors | "What a good validation error response looks like." |
| 17 | V10 Layers (0:00–0:30) | Controllers (handlers), services, repositories | Split `snipbox` into `handlers`, `services`, `repos`, with a `SnippetRepo` trait | "Handlers, services, repos: why I split my 300-line `main.rs`." |
| 18 | V10 Layers (0:30–0:59) | Middleware, request context | `tower` layers: request id, timing, auth. Context passed through request extensions | "Middleware is just a function that wraps a function. Here is mine." |
| 19 | V11 REST (0:00–0:40) | Resources, URIs, methods, idempotency | Design the whole snipbox API on paper in `docs\api.md` | "I designed my API before writing code. Here is the table." |
| 20 | V11 REST (0:40–1:20) | Pagination, filtering, sorting, versioning | `GET /snippets?page=&limit=&sort=&tag=` | "Offset vs cursor pagination: what I picked and why." |
| 21 | **Recap 3** | Review week 3 | Fix leftovers | Weekly thread: designing a REST API from first principles. |
| 22 | V11 REST (1:20–2:03) | Error envelopes, PUT vs PATCH, custom actions | A consistent error body everywhere, `PATCH /snippets/:id`, `POST /snippets/:id/fork` | "PUT replaces, PATCH changes. Same endpoint, two meanings." |

### Phase 3: Data (Days 23 to 35)

| Day | Video (segment) | Learn | Build in Rust | X post angle |
|---|---|---|---|---|
| 23 | V12 Postgres (0:00–0:40) | Why databases, Postgres, data types | Postgres in Docker Compose, `sqlx` connection pool, health check | "Connecting Rust to Postgres: what a pool actually is." |
| 24 | V12 Postgres (0:40–1:20) | Schema design, keys, constraints, migrations | `sqlx migrate`: `users`, `snippets`, `tags`, `snippet_tags` | "My schema, and the constraints that stop bad data at the door." |
| 25 | V12 Postgres (1:20–2:00) | Queries, joins, many-to-many | Swap the in-memory repo for `PgSnippetRepo`. Compile-time checked `query!` | "My SQL is checked at compile time. Here is the error when I typo a column." |
| 26 | V12 Postgres (2:00–2:45) | Indexes, `EXPLAIN ANALYZE`, transactions, N+1 | Indexes, snippet plus tags created in one transaction, fix an N+1 | "One index took my query from X ms to Y ms." (real numbers) |
| 27 | (build day) | Measuring | Seed 100k snippets, measure before and after indexes | Post the `EXPLAIN ANALYZE` screenshots. |
| 28 | **Recap 4** | Review week 4 | Fix leftovers | Weekly thread: Postgres for backend engineers. |
| 29 | V13 Caching (0:00–0:32) | Cache levels, cache-aside, write-through, eviction | In-process cache with `moka` | "The fastest query is the one you never run." |
| 30 | V13 Caching (0:32–1:04) | Redis, TTLs, invalidation | Redis in Compose, cache-aside for `GET /snippets/:id`, invalidate on update, hit-rate log | "Cache invalidation is hard. Here is my bug and the fix." |
| 31 | V14 Queues (0:00–0:28) | Producers, consumers, why background jobs | A `jobs` table and a worker using `FOR UPDATE SKIP LOCKED` | "I built a job queue with one Postgres table. Here is the trick." |
| 32 | V14 Queues (0:28–0:55) | Retries, backoff, dead letters, idempotency, scheduled jobs | Exponential backoff, a dead-letter state, a fake welcome email job, a cleanup cron | "Jobs fail. Retries, backoff and a dead-letter queue in Rust." |
| 33 | V15 Search (0:00–0:16) | Why `LIKE '%x%'` does not scale, inverted indexes | Postgres full-text search (`tsvector`), then Elasticsearch in Docker | "How search engines find words fast: the inverted index." |
| 34 | V15 Search (0:16–0:32) | Relevance, fuzzy matching, highlighting, keeping indexes in sync | `GET /search?q=`, indexing done by the job queue on create, update and delete | "Typo-tolerant search over code snippets." (demo gif) |
| 35 | **Recap 5** | Review week 5 | Fix leftovers | Weekly thread: cache, queue, search. |

### Phase 4: Production-grade (Days 36 to 46)

| Day | Video (segment) | Learn | Build in Rust | X post angle |
|---|---|---|---|---|
| 36 | V16 Errors (0:00–0:35) | Error categories, never leaking internals | `AppError` with `thiserror` plus `IntoResponse`, `anyhow` only in binaries | "One error type, one place that turns it into HTTP." |
| 37 | V16 Errors (0:35–1:09) | Timeouts, retries, circuit breakers, fallbacks | `tower` timeouts. When Elasticsearch is down, fall back to Postgres search | "I killed Elasticsearch mid-request. My API kept working. Here is how." |
| 38 | V17 Config (36m) | Layered config, secrets, fail fast | A typed `Settings` struct (defaults, then file, then env), `SecretString`, `.env.example` | "My app refuses to start with a bad config. That is a feature." |
| 39 | V18 Observability (0:00–0:20) | Logs vs metrics vs traces, structured logging | `tracing` with JSON output and spans carrying the request id | "Stop using println!. Structured logs in Rust." |
| 40 | V18 Observability (0:20–0:39) | Metrics, RED method, distributed tracing | Prometheus `/metrics`, OpenTelemetry traces in Jaeger | Screenshot of one request traced through handler, DB and Redis. |
| 41 | V19 Graceful shutdown (35m) | Signals, draining, closing resources | `with_graceful_shutdown`, `CancellationToken` for workers, finish in-flight jobs, close the pool | "What happens to in-flight requests when you deploy? Graceful shutdown in Rust." |
| 42 | **Recap 6** | Review week 6 | Fix leftovers | Weekly thread: making an API production-grade. |
| 43 | V20 Security (0:00–0:45) | Security mindset, OWASP Top 10, injection | A test that proves `sqlx` bind parameters block SQL injection, beside an unsafe `format!` query | "I tried to SQL-inject my own API." |
| 44 | V20 Security (0:45–1:30) | Brute force, rate limiting, lockout | `tower_governor` or a Redis counter on login, account lockout | "Rate limiting my login endpoint: before and after with oha." |
| 45 | V20 Security (1:30–2:15) | XSS, CSRF, CORS, security headers | `tower-http` CORS and security headers, cookie flags reviewed | "The 6 HTTP headers I added to every response." |
| 46 | V20 Security (2:15–2:50) | Secrets, supply chain, body size limits, sensitive logs | `cargo audit`, `cargo deny`, request body limits, redact secrets in logs | "Auditing my Rust dependencies. Here is what I found." |

### Phase 5: Scale and performance (Days 47 to 54)

| Day | Video (segment) | Learn | Build in Rust | X post angle |
|---|---|---|---|---|
| 47 | V21.1 Scaling 1 (0:00–0:55) | Latency vs throughput, p50, p95 and p99 | Baseline load test with `oha`, saved numbers | "My API's p99 is X ms. Why averages lie." |
| 48 | V21.1 Scaling 1 (0:55–1:47) | Profiling, DB bottlenecks, pool sizing | `cargo flamegraph`, fix one hotspot, re-measure | My first flamegraph, explained. |
| 49 | **Recap 7** | Review week 7 | Fix leftovers | Weekly thread: security and performance. |
| 50 | V21.2 Scaling 2 (0:00–0:45) | Vertical vs horizontal, stateless servers, load balancers | Three `snipbox` instances behind nginx in Compose | "Same app, three copies, one load balancer. What broke." |
| 51 | V21.2 Scaling 2 (0:45–1:30) | Read replicas, connection pooling, partitioning | PgBouncer in Compose, explain where read replicas would go | "Why 3 servers × 20 connections can kill Postgres." |
| 52 | V21.2 Scaling 2 (1:30–2:18) | CDNs, edge caching, async work | `Cache-Control` on public snippets, re-run the load test | Before and after numbers for the whole scaling phase. |
| 53 | V22 Concurrency (0:00–0:45) | Concurrency vs parallelism, IO-bound vs CPU-bound | tokio experiments: `join!`, `spawn`, and a demo of blocking the runtime | "I froze my whole async server with one loop. Here is why." |
| 54 | V22 Concurrency (0:45–1:28) | `spawn_blocking`, thread pools, limiting concurrency | Syntax highlighting with `syntect` (CPU-bound) via `spawn_blocking` or `rayon`, a `Semaphore` limit | "IO-bound goes to tokio, CPU-bound goes to threads. Benchmarks inside." |

### Phase 6: Files, realtime, tests (Days 55 to 63)

| Day | Video (segment) | Learn | Build in Rust | X post angle |
|---|---|---|---|---|
| 55 | V23 Object storage 1 (0:00–0:45) | Object vs file vs DB storage, buckets, keys | MinIO in Compose, put and get with `aws-sdk-s3` | "Why you don't store files in your database." |
| 56 | **Recap 8** | Review week 8 | Fix leftovers | Weekly thread: concurrency in Rust backends. |
| 57 | V23 Object storage 1 (0:45–1:29) | Presigned URLs, metadata vs bytes | Snippet attachments: presigned upload and download, metadata kept in Postgres | "My server never touches the file bytes. Presigned URLs explained." |
| 58 | V24 Object storage 2 (49m) | Multipart uploads, lifecycle rules, processing after upload | Content-type and size checks, a job that makes a thumbnail with `image` after upload | Diagram: upload, then queue, then process. |
| 59 | V25 Realtime (0:00–0:25) | Polling, long polling, SSE, WebSockets | An SSE endpoint for snippet updates | "4 ways to push data to a client, compared." |
| 60 | V25 Realtime (0:25–0:51) | WebSockets, scaling realtime | Live comments over WebSockets, Redis pub/sub so all three instances see them | "Realtime across 3 servers with Redis pub/sub." |
| 61 | V26 Testing (0:00–0:42) | The test pyramid, unit tests, mocks vs fakes | Unit tests for services with a fake repo | "Fakes vs mocks: why I hand-write fakes in Rust." |
| 62 | V26 Testing (0:42–1:24) | Integration tests, TDD, coverage | `#[sqlx::test]`, API tests with `oneshot`, one feature done TDD-style, `cargo-llvm-cov` | Coverage report screenshot and what it misses. |
| 63 | **Recap 9** | Review week 9 | Fix leftovers | Weekly thread: files, realtime, testing. |

### Phase 7: Contracts and shipping (Days 64 to 74)

| Day | Video (segment) | Learn | Build in Rust | X post angle |
|---|---|---|---|---|
| 64 | V27 Twelve-Factor (0:00–0:47) | Factors 1 to 6 | Audit snipbox against each factor in a table | "Is my Rust API twelve-factor? Scorecard, part 1." |
| 65 | V27 Twelve-Factor (0:47–1:33) | Factors 7 to 12 | Fix the gaps, for example a separate `snipbox-admin` binary for migrations | Scorecard, part 2, with the fixes. |
| 66 | V28 OpenAPI (43m) | API contracts, schema-first vs code-first | `utoipa` annotations, Swagger UI or Scalar at `/docs` | "My API docs are generated from the code, so they never go stale." |
| 67 | V29 Webhooks (0:00–0:28) | How servers call you, signing | Users register webhook URLs. Payloads signed with HMAC-SHA256 and delivered by the job queue | "Webhooks are just an HTTP request your server sends. Here is mine." |
| 68 | V29 Webhooks (0:28–0:56) | Retries, idempotency keys, replay protection | Timestamped signatures, retries, a tiny receiver binary that verifies them | "How to verify a webhook properly (most tutorials skip this)." |
| 69 | V30 DevOps (0:00–0:36) | Containers, images, environments | Multi-stage Dockerfile with `cargo-chef`, a small final image, the full stack in Compose | "My Rust API image went from 1.2 GB to X MB." |
| 70 | **Recap 10** | Review week 10 | Fix leftovers | Weekly thread: shipping a Rust backend. |
| 71 | V30 DevOps (0:36–1:12) | CI/CD | GitHub Actions: fmt, clippy, tests against a Postgres service, `cargo audit`, image build | Screenshot of a green pipeline and what each step catches. |
| 72 | V30 DevOps (1:12–1:48) | Deploying, health checks, rollbacks | Deploy, `/healthz` and `/readyz`, migrations on deploy | "It's live. Here is the URL." |
| 73 | (polish) | Explaining your system | README with an architecture diagram, a 2-minute demo video | The demo video. |
| 74 | (finale) | Reflection | Tidy the repo | The final thread (template in section 6). |

---

## 5. Playlist reference (all 31 videos)

| # | Title | Length | Day(s) |
|---|---|---|---|
| 1 | Roadmap for backend from first principles | 31m | 1 |
| 2 | Walk the path of a true backend engineer | 4m | 2 |
| 3 | What is a Backend, how do they work and why do we need them? | 19m | 2 |
| 4 | Benefits of learning backend engineering from first principles | 10m | 2 |
| 5 | Understanding HTTP for backend engineers, where it all starts | 1h 18m | 3–5 |
| 6 | What is Routing in Backend? How Requests Find Their Way Home | 24m | 6 |
| 7 | Serialization and Deserialization for backend engineers | 21m | 9 |
| 8 | Authentication and authorization for backend engineers | 1h 35m | 11–13 |
| 9 | Validations and transformations for backend engineers | 42m | 15–16 |
| 10 | What are controllers, services, repositories, middlewares and request context? | 59m | 17–18 |
| 11 | Complete REST API Design | 2h 3m | 19, 20, 22 |
| 12 | Mastering Databases with Postgres | 2h 45m | 23–26 |
| 13 | Caching, the secret behind it all | 1h 4m | 29–30 |
| 14 | Task queues and background jobs | 55m | 31–32 |
| 15 | Full text search using Elasticsearch for blazingly fast search | 32m | 33–34 |
| 16 | Error Handling and Building Fault Tolerant Systems | 1h 9m | 36–37 |
| 17 | Production-grade Configuration Management | 36m | 38 |
| 18 | Logging, Monitoring and Observability | 39m | 39–40 |
| 19 | Graceful Shutdown | 35m | 41 |
| 20 | Backend Security: Everything You Need to Know | 2h 50m | 43–46 |
| 21.1 | Backend Scaling and Performance Engineering: Part 1 | 1h 47m | 47–48 |
| 21.2 | Backend Scaling and Performance Engineering: Part 2 | 2h 18m | 50–52 |
| 22 | Concurrency & Parallelism: IO Bound vs CPU Bound | 1h 28m | 53–54 |
| 23 | Object Storage: Part 1 | 1h 29m | 55, 57 |
| 24 | Object Storage: Part 2 | 49m | 58 |
| 25 | Real-Time Backends | 51m | 59–60 |
| 26 | Testing for Backend Engineers: mocks, TDD and coverage | 1h 24m | 61–62 |
| 27 | The Twelve-Factor App | 1h 33m | 64–65 |
| 28 | OpenAPI: The universal contract between clients and servers | 43m | 66 |
| 29 | Webhooks: how the server calls you | 56m | 67–68 |
| 30 | DevOps for backend engineers | 1h 48m | 69, 71, 72 |

---

## 6. Posting on X

### Rules

- **Same time every day.** Pick one slot and keep it.
- **One idea per post.** Teach one thing you understood today, not a list of everything you did.
- **Always attach something visual:** a code screenshot (ray.so or carbon), a terminal or `curl -v` output, a diagram (Excalidraw), or a short screen recording.
- **Write it in your own words** from `notes\day-NN.md`. Never paste the video's slides or script.
- **Credit the source.** Link the playlist in your Day 1 post and in each weekly thread. Look up the creator's X handle before tagging them; don't guess.
- **Link your repo** in the first reply, not in the main post (posts with links get less reach).
- **Reply to every comment** for the first hour. Learning in public is a conversation.
- **Keep one spare draft.** On a day you can't finish, post the spare or post about where you are stuck.
- Hashtags: 2 or 3 at most, for example `#RustLang #LearnInPublic #Backend`.

### Daily post template

```
Day N/74 of learning backend from first principles in Rust 🦀

Today: <topic in 3 to 6 words>

<The one idea, in 1 to 3 short lines, explained as if to a friend.>

<What I built, in 1 line.>

<Optional: one surprise, bug or number.>

#RustLang #LearnInPublic
[image: code / curl output / diagram]
```

Example (Day 3):

```
Day 3/74 of learning backend from first principles in Rust 🦀

Today: what an HTTP request really is

It's just text over a TCP socket.
"GET /hello HTTP/1.1", a few "Key: Value" lines, a blank line, then the body.

I read the raw bytes off a socket and parsed the request line by hand. No framework.

The blank line (\r\n\r\n) is the only thing telling the server the headers ended.

#RustLang #LearnInPublic
```

### Day 1 announcement draft

```
Starting today: 74 days of learning backend engineering from first principles, in Rust 🦀

I'm following the "Backend from first principles" playlist and building every concept myself:
HTTP from raw sockets → auth → Postgres → caching → queues → search → security → scaling → realtime → deploy.

One post every day. Mistakes included.

Day 1/74 👇
#RustLang #LearnInPublic
```
(First reply: the playlist link and your repo link.)

### Weekly recap thread (every 7th day)

```
1/ Week W of backend from first principles in Rust is done. Days A to B. Here's what I learned 🧵
2/ <Concept 1>: one line + image
3/ <Concept 2>: one line + image
4/ <Concept 3>: one line + image
5/ The bug that cost me the most time this week: ...
6/ Next week: <topics>. Repo: <link>
```

### Final thread (Day 74)

```
1/ 74 days ago I couldn't explain what happens between a curl command and a database row. Today my Rust API is live. 🧵
2/ What I built: <architecture diagram>
3/ The 5 ideas that changed how I think about backends: ...
4/ What was hardest: ...
5/ What I would do differently: ...
6/ Everything is open source: <repo>. Thanks to <creator> for the playlist.
```

---

## 7. Progress

| Day | Date | Done | Post link |
|---|---|---|---|
| 1 | 2026-12-14 | ✅ Video, notes, repo, announcement | [post](https://x.com/sks_0212/status/2132196094163693592) |
| 2 | 2026-12-15 | ✅ Videos 2–4, notes, echo server | [post](https://x.com/sks_0212/status/2132578536250888562) |
| 3 | 2026-12-16 | ✅ Video 5 to 16:23, notes, request-line parser | [post](https://x.com/sks_0212/status/2132921902482305251) |
| 4 | 2026-12-17 | ✅ Video 5 to 38:51, notes, headers, body, `OPTIONS` | [post](https://x.com/sks_0212/status/2133294088128745573) |
| 5 | 2026-12-18 | ✅ Video 5 finished, notes, `StatusCode`, ETag, gzip, keep-alive, threads | [post](https://x.com/sks_0212/status/2133654868988657732) |
| 6 | 2026-12-19 | ✅ Video 6, notes, router with dynamic routes and queries | [post](https://x.com/sks_0212/status/2134007183193129274) |
| 7 | 2026-12-19 | ✅ Recap 1: `Allow` header, `201`, README for `http-from-scratch`, weekly thread | [thread](https://x.com/sks_0212/status/2134353076584894732) |
| 8 | 2026-12-21 | ✅ `snipbox` started: the same routes with axum, extractors, `/api/v1`, fallback, async basics | [post](https://x.com/sks_0212/status/2135034075031470333) |
| 9 | 2026-12-21 | ✅ Serialization: serde, `Json` in and out, the query as a struct, JSON vs binary | [post](https://x.com/sks_0212/status/2135411489653862867) |
| 10 | 2026-12-22 | ✅ Snippet CRUD in memory: `Arc<RwLock<HashMap>>`, 201, 200, 204, 404, `type`, macros | [post](https://x.com/sks_0212/status/2135772446154498179) |
| 11 | 2026-12-23 | ✅ Video 8 part 1, signup: argon2 hash in `spawn_blocking`, salt, 409 for a taken email, 422 for bad lengths | [post](https://x.com/sks_0212/status/2136133960875028775) |
| 12 | 2026-12-25 | ✅ Video 8 part 2: login with argon2 verify, session cookie (`HttpOnly`, `SameSite`), JWT, `/me`, logout, `AuthUser` extractor | [post](https://x.com/sks_0212/status/2136503466524877035) |
| 13 | 2026-12-26 | ✅ Video 8 part 3: login timing leak fixed (dummy argon2 hash), `Role`, `AdminUser` extractor (401 vs 403), API keys stored as SHA-256 | [post](https://x.com/sks_0212/status/2136842054126993425) |
| 14 | 2026-12-27 | ✅ Recap 2: 15 auth tests (`tower` `oneshot`), the timing test proven against the old bug, argon2 at `opt-level = 3` in debug, clippy clean, weekly thread | [thread](https://x.com/sks_0212/status/2137158100121702855) |
| 15 | 2026-12-28 | ✅ Video 9 part 1: syntactic, semantic and type validation; `Email` and `SnippetTitle` newtypes (private field + `TryFrom` + `#[serde(try_from)]`), a bad value is a 422 before the handler runs. `Username` skipped (no usernames yet) | post link to come |
| 16 | 2026-12-29 | ✅ Video 9 part 2: `Email` trims and lowercases (signup and login), `Password` type, `FieldErrors` as a JSON 422 (`IntoResponse`, `BTreeMap`), `Validate` trait, `ValidJson<T>` extractor (`FromRequest`), 28 tests | post link to come |
| 17 | 2026-12-30 | ✅ Video 10 part 1: 5 snippet tests first, then `MemoryRepo` (repo.rs), service functions with `SnippetError` (language rule, `NotFound`), `status_for` + `map_err` in handlers, 35 tests. `SnippetRepo` trait moved to the database day | post link to come |
| 18 | 2026-12-31 | ✅ Video 10 part 2: `log_request` middleware (`from_fn`, layer last in `app`), timing with `Instant`, 8-byte request id in the log and an `x-request-id` header, `RequestId` in request extensions read by `not_found` via `Extension`, 39 tests. Auth stays the `AuthUser` extractor | post link to come |
| 19 | 2027-01-01 | ✅ Video 11 part 1: REST rules (nouns, id in path, query shapes lists, safe vs idempotent), `snipbox/docs/api.md` with today's API, a review (`/signup`, `/login`, `/logout`, `/me`, `/admin/accounts`, `/users` break the rules) and the target API with the day each change lands. No code | post link to come |
| 20 | 2027-01-02 | ✅ Video 11 part 2: `?page=&limit=` (default 20, capped at 100), `?language=` filter, `?sort=` (id, -id, title, -title), `{ data, page, limit, total }` wrapper (a breaking change caught by an old test), 45 tests. Offset paging chosen; cursor on the database days. `tag` waits for tags | post link to come |

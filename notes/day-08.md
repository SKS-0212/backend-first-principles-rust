# FP Day 8: the same server with axum

No video today. I started `snipbox` and rebuilt the routes from week 1 with the axum framework, to see what a framework really does.

## What async and await mean

One waiter, two tables. A blocking waiter stands at table A until A has decided, and table B gets nothing. An async waiter says "call me when you're ready" and serves B in the meantime.

| In the restaurant | In the code |
|---|---|
| the waiter | a thread |
| the tables | the clients |
| "call me when you're ready" | `.await` |
| the manager who remembers who is waiting | tokio |

- `async fn`: a function that is allowed to pause.
- `.await`: wait here, and let the thread do other work meanwhile.
- Calling an `async fn` without `.await` runs nothing. It only gives back a plan of the work, a `Future`.

I tried it with one thread and two clients, A waiting 3 seconds and B 1 second (`examples/await1.rs`):

```
A: start
B: start
B: done
A: done
```

Both wait at the same time, so it takes about 3 seconds, not 4.

## How a request finds its handler

```rust
let api = Router::new()
    .route("/users", get(list_users).post(create_user))
    .route("/users/{id}", get(get_user));

let app = Router::new()
    .route("/", get(home))
    .nest("/api/v1", api)
    .fallback(not_found);
```

1. **Which path?** If none matches, the `fallback` runs: `404`.
2. **Which method?** If the path exists but not with this method: `405`, with the `Allow` header.

`nest` puts a small router inside a bigger one. It cuts `/api/v1` off, so the small router only sees `/users/42`.

## Extractors

A handler lists what it needs as arguments, and axum fills them in.

| Argument | What it gives | What I wrote by hand for it |
|---|---|---|
| `Path(id): Path<u64>` | the dynamic part, as a number | `match_path` |
| `Query(query): Query<HashMap<..>>` | the query parameters, decoded | `split_query` |
| `body: String` | the whole body | the read loop and `is_complete` |

If the data doesn't fit the type, axum refuses the request before my handler runs. `/users/banana` gets a `400`, because "banana" isn't a number.

## The two servers side by side

| | By hand | With axum |
|---|---|---|
| My code (no tests, no empty lines) | 357 lines | 37 lines |
| Other crates it needs | 6 | 47 |
| `%20` in a query | stays `%20` | becomes a space |
| A broken `Content-Length` | counts as 0 | `400` |
| A 3 MB body | accepted | `413 Payload Too Large` |
| `/users/banana` | `200`, `user banana` | `400` |
| `HEAD` | `405` | works wherever `GET` does |
| gzip, ETag, CORS | yes | not yet |

The comparison isn't completely fair, because my server also does gzip, ETag and CORS. But axum closed three open items from week 1 without me writing anything.

## What I learned by running it

- **The wrong argument can compile.** I wrote `.fallback("/")`, thinking it wanted a path. axum accepts a plain text as a handler, so every unknown page got the text `/` with `200 OK`. The compiler's hint was `function not_found is never used`.
- **A wrong key in a map gives no error.** I wrote `query.get("query")` instead of `query.get("page")` and got `None` every time. It's the same kind of bug as `Accept-Encoding` on day 5.
- A handler is passed without `()`. With `()` I would call it myself, right there.
- axum 0.8 writes a dynamic part as `{id}`, not `:id`.
- A framework isn't magic. Every part of it was something I had already written: the read loop, the route table, the status codes, the `Allow` header.

## Still open

- The query should be a struct, so a mistyped name is a compile error.
- Replies are plain text. An API should send JSON (tomorrow).
- gzip, ETag and CORS in `snipbox`.

## Post idea

"I wrote an HTTP server by hand: 357 lines. The same routes with axum: 37."

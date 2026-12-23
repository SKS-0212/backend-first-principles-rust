# FP Day 10: snippet CRUD, kept in memory

No video today, a build day. `snipbox` can now create, read, list, update and delete snippets, and every reply has a status chosen on purpose. The code is in `snipbox/src/snippets.rs`.

## The routes

| Request | Success | Failure |
|---|---|---|
| `POST /api/v1/snippets` | `201 Created` + the snippet | `415`, `400`, `422` from axum (day 9) |
| `GET /api/v1/snippets` | `200` + all snippets, sorted by id | |
| `GET /api/v1/snippets/{id}` | `200` + the snippet | `404`, or `400` for `abc` |
| `PUT /api/v1/snippets/{id}` | `200` + the new snippet | `404`, `422` if a field is missing |
| `DELETE /api/v1/snippets/{id}` | `204 No Content` | `404` |

## One map, many threads

axum runs requests on several threads at once, and they all need the same data.

```rust
type AppState = Arc<RwLock<Store>>;
```

Read it from the inside out:

| Layer | What it does |
|---|---|
| `Store` | the data: a `HashMap<u64, Snippet>` and `next_id` |
| `RwLock<...>` | many readers at once, or one writer. Two POSTs can never get the same id. |
| `Arc<...>` | a handle that can be shared between threads. Cloning it copies the handle, not the Store. |

- `.with_state(state)` gives the state to the router, and the `State(state)` extractor gives each handler its own handle.
- `state.read()` returns a guard, `RwLockReadGuard<Store>`; `state.write()` returns `RwLockWriteGuard<Store>`. The lock stays taken while the guard lives and opens at the `}` where it is dropped. No `unlock()`.
- `.unwrap()` because the lock returns a `Result`: an `Err` only if another thread panicked while holding it.
- `type` only gives a long type a second name. It makes no new type: `type UserId = u64` can still be mixed with any `u64`. For that you need a struct, `struct UserId(u64)`.

## Two kinds of reply from one handler

```rust
async fn get_snippet(...) -> Result<Json<Snippet>, StatusCode> {
    match store.snippets.get(&id) {
        Some(snippet) => Ok(Json(snippet.clone())),   // 200 + JSON
        None => Err(StatusCode::NOT_FOUND),           // 404, empty body
    }
}
```

## Reading, changing and removing in a HashMap

| Call | Gives back | Used for |
|---|---|---|
| `.get(&id)` | `Option<&Snippet>` | reading |
| `.get_mut(&id)` | `Option<&mut Snippet>` | changing in place (PUT) |
| `.remove(&id)` | `Option<Snippet>`, the snippet itself | taking it out (DELETE) |
| `.values().cloned().collect()` | `Vec<Snippet>` | the list |

## What I learned by running it

- **My DELETE answered `200 OK` and deleted nothing.** I wrote `.get_mut(&id)` instead of `.remove(&id)`. Both return an `Option`, so it compiled. The type I had written, `Option<&mut Snippet>`, showed it: `remove` gives back the snippet itself, not a reference.
- A `HashMap` has no order, and it changes on every start. My list came back as 4, 5, 1, 3, 2, so now it is sorted.
- Restarting the server loses everything, because the store lives in RAM. That's why databases exist.
- Ids are never reused. After deleting snippet 1, the next one gets 3, so an old link can't show someone else's code.
- `DELETE` twice gives `204`, then `404`. That is still idempotent: the state is the same after one or many. Only the reply differs.
- `Json` must be the last argument of a handler, because it reads the body. If it isn't, the error is a long `Handler<_, ...> is not implemented`.
- `println!`, `format!`, `write!`, `vec!` and `#[derive]` are macros: code that writes code while compiling. That's how `println!` takes any number of values and checks the `{}` at compile time.

## Still open

- Data is lost on restart (Postgres comes later).
- Error replies are still plain text, or empty, not JSON.
- No checks on the input: an empty title is accepted.
- No `PATCH` to change one field.
- The `/users` routes are still fake.

## Post idea

"My DELETE endpoint answered 200 OK. Nothing was deleted."

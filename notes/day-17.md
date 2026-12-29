# FP Day 17: layers (handlers, services, repos)

Video: [10. What are controllers, services, repositories, middlewares and request context?](https://www.youtube.com/watch?v=hyc-7w3pee8), 0:00 to about 30:00. Middleware and request context are day 18.

Today `snipbox/src/snippets.rs` was split into three layers, without changing what the API does.

## The three layers

| Layer | File | Its job | Knows about HTTP? |
|---|---|---|---|
| Handler (controller) | `src/snippets.rs` | Read the request (path, JSON), call the service, turn the answer into a status code and JSON | yes |
| Service | `src/snippets/service.rs` | The rules: "the language must be one we support", "not found" | no |
| Repo (repository) | `src/snippets/repo.rs` | Store and find data. Today a `HashMap` behind a `RwLock`, later a database | no |

My answers:
1. **Controller:** handles the request and response, and serialization and deserialization.
2. **Service:** performs the required operations, the rules.
3. **Repository:** handles the data and the database.
4. **Only the handler knows status codes like 404.** The service says `SnippetError::NotFound`, and the handler turns that into 404.

## Step 1: a safety net first

Moving code without changing behaviour is a **refactor**. Before moving anything, I added 5 tests for the snippets API in `src/snippets/tests.rs` (create and get, list sorted, update, delete, a blank title). They passed before the move and after every step. That's how I know nothing broke.

## Step 2: the repo

```rust
#[derive(Default)]
pub struct MemoryRepo {
    store: RwLock<Store>, // the HashMap and next_id, hidden inside
}

impl MemoryRepo {
    pub fn get(&self, id: u64) -> Option<Snippet> {
        let store: RwLockReadGuard<Store> = self.store.read().unwrap();
        store.snippets.get(&id).cloned() // Option<&Snippet> -> Option<Snippet>
    }
    // create, list, update, delete the same way
}

type AppState = Arc<MemoryRepo>;
```

- The handlers no longer touch the lock or the `HashMap`. They call `repo.get(id)`.
- The methods take `&self`, not `&mut self`: the `RwLock` inside handles changes, so many requests can share one repo through the `Arc`.
- `repo.rs` can `use super::Snippet;` even though `Snippet` isn't `pub`, because a child module can see its parent's private items.
- `store.snippets.get_mut(&id)?` returns `None` early when there's no such snippet, and `remove(&id).is_some()` turns the removed value into a `bool`.

## Step 3: the service and its own error

```rust
const LANGUAGE: [&str; 4] = ["rust", "python", "javascript", "go"];

#[derive(Debug, PartialEq)]
pub enum SnippetError {
    UnknownLanguage,
    NotFound,
}

pub fn get(repo: &MemoryRepo, id: u64) -> Result<Snippet, SnippetError> {
    repo.get(id).ok_or(SnippetError::NotFound) // Option -> Result
}
```

- The service returns **its own error**, never a status code. It could be used by a CLI or a background job that has no HTTP at all.
- The language rule is in the service, so it applies to both `create` and `update`, and a handler can't forget it.
- The service functions take `&MemoryRepo`. A handler passes `&repo` (an `&Arc<MemoryRepo>`), and Rust looks through the `Arc`.
- When `NotFound` was added, `cargo build` gave **E0004** on the old `match` in `create_snippet`: the compiler points at every match that doesn't handle the new case.

## Step 4: one place for status codes

```rust
fn status_for(error: SnippetError) -> StatusCode {
    match error {
        SnippetError::UnknownLanguage => StatusCode::UNPROCESSABLE_ENTITY,
        SnippetError::NotFound => StatusCode::NOT_FOUND,
    }
}

async fn get_snippet(
    State(repo): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<Snippet>, StatusCode> {
    let snippet: Snippet = service::get(&repo, id).map_err(status_for)?;
    Ok(Json(snippet))
}
```

`.map_err(status_for)` changes the error type and keeps the `Ok` value. Then `?` returns early with the status code. Every handler is now about two lines.

## Why I didn't add a `SnippetRepo` trait yet

The plan said to add a trait. I tried it: with only one repo it brings nothing, and it needs generics plus a fix for `Arc` (`&impl SnippetRepo` doesn't look through the `Arc`, error E0277). A trait is worth it when a second repo exists, so it moves to the database day, where a Postgres repo and the memory repo can share it.

## Tests

| Test | Checks |
|---|---|
| `create_gives_201_and_get_finds_it` | 201 with id 1, GET 200, missing id 404 |
| `list_is_sorted_by_id` | ids 1, 2, 3 |
| `update_changes_it_and_is_404_when_missing` | 200 with the new title, 404 |
| `delete_gives_204_then_404` | 204, then 404 |
| `blank_title_is_422` | `SnippetTitle` from day 15 still works |
| `unknown_language_is_422` | the service rule on create |
| `update_with_unknown_language_is_422` | the same rule on update |

`cargo test`: **35 passed** (28 from before, 7 snippets). `cargo clippy --all-targets`: no warnings in the app code.

## Questions to test myself

1. What is a refactor, and why write tests first? *Moving or reshaping code without changing what it does. The tests prove it still does the same thing.*
2. Why doesn't the service return a `StatusCode`? *Status codes are HTTP. The service holds rules and could be used without HTTP.*
3. What does `.ok_or(...)` do? *Turns `Some(value)` into `Ok(value)`, and `None` into `Err(...)`.*
4. What does `.map_err(status_for)?` do? *Changes the error into a status code, keeps the `Ok` value, and returns early on an error.*
5. Why do repo methods take `&self` even when they change data? *The `RwLock` inside allows changes through a shared reference, so many requests can share one repo.*

## Still open

- No `SnippetRepo` trait yet (database day).
- `NewSnippet` still uses `Json`, not `ValidJson`, so only the first field error is shown.
- Snippets still aren't protected by login, and have no owner. Middleware and request context are day 18.

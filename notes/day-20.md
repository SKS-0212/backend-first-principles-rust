# FP Day 20: pagination, filtering and sorting

Video: [11. Complete REST API Design](https://www.youtube.com/watch?v=RG6q57DwV8Y&t=2400s), about 40:00 to 1:20:00.

Today `GET /snippets` learned to page, filter and sort:

```
GET /api/v1/snippets?language=rust&sort=-id&page=2&limit=20
```

```json
{ "data": [ ... ], "page": 2, "limit": 20, "total": 45 }
```

## My answers, with corrections

1. **Why not send all 100,000 at once?** Processing takes long, the user waits, and serializing takes time. *Right: slow for the server, the network and the client.*
2. **`page=3&limit=20`:** I said no items. *It skips 2 pages (40 items) and returns **41 to 60**.*
3. **Cursor:** not explained in the video. *A cursor means "start after the last item I saw" (`?after=60`). With page numbers, a new snippet added while someone pages shifts everything by one, so an item shows up twice. A cursor doesn't shift.*
4. **"Rust only, newest first":** `searchBy` and `sortOrder`. *The idea is right. Snipbox names filters after the field, with a `-` for biggest first: `?language=rust&sort=-id`.*
5. **`limit=1000000`:** the server checks it and uses a default. *Right, never trust the client's number. Snipbox caps it at 100.*

## The order matters

```rust
let mut list: Vec<Snippet> = repo.list();
match sort.as_deref() {                        // 1. sort
    Some("-id") => list.sort_by(|a: &Snippet, b: &Snippet| b.id.cmp(&a.id)),
    Some("title") => list.sort_by(|a: &Snippet, b: &Snippet| a.title.cmp(&b.title)),
    Some("-title") => list.sort_by(|a: &Snippet, b: &Snippet| b.title.cmp(&a.title)),
    _ => list.sort_by_key(|snippet: &Snippet| snippet.id),
};

let matching: Vec<Snippet> = list
    .into_iter()
    .filter(|snippet| match &language {        // 2. filter
        Some(lang) => snippet.language == *lang,
        None => true,
    })
    .collect();

let total: usize = matching.len();             // 3. count
let data: Vec<Snippet> = matching.into_iter().skip(skip).take(limit).collect(); // 4. page
```

| If you... | You get |
|---|---|
| page, then filter | a short page: `take(3)` grabs 1, 2, 3 and the filter throws them away (`examples/filter1.rs`) |
| page, then sort | page 1 of "newest first" is the first 20 turned around, not the 20 newest |
| page, then count | `total` counts one page. I made this one: `?limit=1` said `"total": 1` with 3 snippets |

## Rules for odd input

| Input | What happens | Where |
|---|---|---|
| no `page` | page 1 | `None => 1` |
| `page=0` | page 1 | `.max(1)` |
| no `limit` | 20 | `DEFAULT_LIMIT` |
| `limit=1000` | 100 | `.clamp(1, MAX_LIMIT)` |
| `sort=banana` | sort by id | the `_` arm (an API could answer 422 instead) |
| `page=abc` | 400 | axum's `Query` can't read it as a `usize` |

## Bugs I hit

- **`None => 0` for the page.** `(0 - 1)` on a `usize` (unsigned size) panics in a debug build: "attempt to subtract with overflow". Every plain `GET /snippets` crashed. The server **kept running**, because each request is its own tokio task, but the client got a closed connection and no answer.
- **`list = match ... { ... list.sort_by(..) }`** gave E0308. `sort_by` sorts in place and returns `()`, so there's nothing to assign. That's why `list` is `let mut`.
- **The handler still said `Json<Vec<...>>`** after the service started returning one `SnippetPage`.
- **The old test broke.** `list_is_sorted_by_id` called `.as_array()` on the body, which is an object now. **A test is a client.** Changing a response's shape breaks every client, which is why the wrapper was planned before anyone uses the API, and why there's a `/api/v1`.

## Offset or cursor?

Offset (page numbers) for now: simple, and a client can jump to page 7. A cursor is better when data changes fast or there's a lot of it: a database can jump straight to "after id 60" with an index, while `OFFSET 100000` still walks past 100,000 rows. That comparison happens on the database days, with real numbers. Written up in [`snipbox/docs/api.md`](../snipbox/docs/api.md).

## Example files

| File | Shows |
|---|---|
| `examples/paging1.rs` | skip and take, `clamp`, `max(1)` |
| `examples/filter1.rs` | filter, then page (and the wrong order) |
| `examples/sort1.rs` | `sort_by`, `cmp`, `as_deref` to match an `Option<String>` |
| `examples/envelope1.rs` | a page wrapped with `page`, `limit`, `total` |

## Tests (Claude wrote the new ones)

| Test | Checks |
|---|---|
| `list_defaults_to_page_1_of_20` | page 1, limit 20, total |
| `page_and_limit_pick_the_right_items` | page 2 of 2 is ids 3 and 4, total 5 |
| `limit_is_capped_and_page_0_is_page_1` | limit 1000 becomes 100, page 0 becomes 1 |
| `language_filter_runs_before_paging` | rust, python, rust: page 2 of 1 is id 3, total 2 |
| `sort_minus_id_is_newest_first` | 3, 2, 1 |
| `a_page_that_is_not_a_number_is_400` | `?page=abc` |

`cargo test`: **45 passed**. `cargo clippy --all-targets`: no warnings in the app code. It suggested `sort_by_key` for the plain id sort, which is now used.

## Questions to test myself

1. Which items does `?page=3&limit=20` return? *41 to 60.*
2. Why is `total` counted before the skip? *It must count everything that matched, not one page.*
3. Why does `sort_by` need `let mut` but no `=`? *It changes the `Vec` in place and returns `()`.*
4. What does `as_deref()` do to an `Option<String>`? *Gives an `Option<&str>`, so you can match it against `"-id"`.*
5. Why did changing `[...]` to `{ "data": [...] }` break a test? *The test reads the response like a client does. A new shape is a breaking change.*

## Still open

- No `tag` or `owner` filter yet (tags and owners come with the database).
- Cursor paging is for the database days.
- `?sort=banana` is silently treated as `id`.

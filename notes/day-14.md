# FP Day 14: recap of week 2

No new video. I fixed the leftovers in `snipbox`, wrote 15 tests for auth and looked back at the week. The user asked Claude to answer the recap questions and write today's code.

## The week in one table

| Day | Idea | In one line |
|---|---|---|
| 8 | axum | The same routes as the raw server, in 37 lines. Extractors pull data out of the request. |
| 9 | Serialization | serde turns structs into JSON and back. 415 vs 400 vs 422. |
| 10 | Shared state | `Arc<RwLock<HashMap>>`: many requests, one store. 201, 200, 204, 404. |
| 11 | Signup | argon2 is slow on purpose, so it runs in `spawn_blocking`. 409 and 422. |
| 12 | Login | A session cookie (stateful) and a JWT (stateless). The `AuthUser` extractor. |
| 13 | Authorization | Timing leak fixed, roles, 401 vs 403, API keys hashed with SHA-256. |
| 14 | Recap | 15 auth tests with `oneshot`, argon2 fast in debug builds, clippy clean. |

## Fix 1: clippy's range suggestion

```rust
if !(8..=128).contains(&length) {
```

Same meaning as `length < 8 || length > 128`, but the allowed range is written once, the way you'd say it: "8 to 128, inclusive". `cargo clippy --all-targets` now gives no warnings.

## Fix 2: argon2 fast in debug builds

In a debug build argon2 is about 20 times slower than in release (333 ms vs 17 ms per hash, day 11). That slowed down every `cargo run` and would have made the tests slow. Cargo can optimize single dependencies while the rest of the project stays a debug build:

```toml
[profile.dev.package.argon2]
opt-level = 3

[profile.dev.package.blake2]
opt-level = 3
```

(`blake2` is the hash argon2 uses inside.) The hash settings don't change (`m=19456,t=2,p=1`), so it's exactly as safe. Only the machine code is faster.

| Debug build | Before | After |
|---|---|---|
| signup | 0.34 s | 0.02 s |
| login, wrong password | 0.32 s | 0.02 s |
| login, unknown email | 0.32 s | 0.04 s |

The unknown email still costs a full hash, so the timing fix from day 13 still holds.

## Fix 3: 15 tests for auth

The tests are in `snipbox/src/auth/tests.rs`. `auth.rs` declares them with `#[cfg(test)] mod tests;`, so they're only compiled for `cargo test`, and `use super::*;` lets them use the private handlers, constants and helpers.

### How a test sends a request without a server

```rust
let app: Router = router();                          // fresh, empty store
let response: Response<Body> = app.clone().oneshot(request).await.unwrap();
```

- A `Router` is a tower `Service`: something that takes a request and gives back a response. `oneshot` (from `tower::ServiceExt`, a dev-dependency) sends it **one** request. There's no port, no TCP and no curl.
- `oneshot` takes the router by value, so each call uses `app.clone()`. That's cheap, and every clone shares the same store, because the state inside is an `Arc`.
- Each test calls `router()` itself, so each one starts with an empty store. That also fixes the "restart wiped my accounts" problem from days 12 and 13.
- `axum::body::to_bytes` reads the body, and `serde_json::from_slice` turns it into a `Value`, so the test can check `json["role"] == "admin"`.

### What is tested

| Test | Checks |
|---|---|
| `signup_gives_201_then_409_for_the_same_email` | 201, then 409 |
| `password_outside_8_to_128_bytes_is_422` | `short` and 129 bytes give 422, exactly 8 bytes gives 201 |
| `first_account_is_admin_and_the_next_is_user` | the roles in `/me` |
| `login_gives_200_with_token_and_cookie` | 200, `session=...; HttpOnly`, a token that starts with `eyJ` |
| `wrong_password_and_unknown_email_are_both_401_with_no_cookie` | the same 401, no `Set-Cookie` |
| `unknown_email_still_matches_the_dummy_hash_password_and_gets_401` | the `id.ok_or(...)?` line |
| `unknown_email_is_not_much_faster_than_a_wrong_password` | the timing leak stays fixed |
| `me_works_with_bearer_or_cookie_and_is_401_without_either` | Bearer 200, cookie 200, nothing / fake cookie / broken token 401 |
| `logout_kills_the_session_but_not_the_jwt` | 204, `Max-Age=0`, old cookie 401, same token 200 |
| `admin_route_is_401_without_login_403_for_user_200_for_admin` | 401 / 403 / 200, accounts sorted by id |
| `creating_an_api_key_needs_login_and_gives_a_new_key_each_time` | 401 without login, `sk_` + 64 hex, two keys differ |
| `api_key_works_like_a_login_and_keeps_the_role` | `/me` 200, fake key 401, user key on admin 403, admin key 200 |
| `api_key_hash_is_the_same_every_time_and_is_not_the_key` | why SHA-256 works for keys |
| `argon2_hash_is_different_every_time_but_both_verify` | why argon2 can't work for keys |
| `dummy_hash_uses_the_same_argon2_settings_as_real_hashes` | the dummy costs the same time as a real hash |

All 15 pass in **0.25 s**.

### The timing test, and proof that it works

```rust
assert!(
    unknown_email * 5 > wrong_password,
    "unknown email took {unknown_email:?}, wrong password took {wrong_password:?}"
);
```

The check is loose (5x), so a busy PC can't make it fail, but the old gap was over 300x. To prove it, the Day 12 code (`None => return Err(StatusCode::UNAUTHORIZED)`) was put back on a scratch copy:

```
auth::tests::unknown_email_is_not_much_faster_than_a_wrong_password --- FAILED
unknown email took 789.2µs, wrong password took 68.3395ms
test result: FAILED. 14 passed; 1 failed
```

The other 14 still passed, because the bug gives the right status code. Only the time was wrong, and only a timing test can see that.

## Questions to test myself

1. What does an axum extractor do? Why must `Json` be the last argument? *It pulls one thing out of the request (a path value, the query, a header, the state, the logged-in user) before the handler runs. If it fails, the handler never runs and its rejection is sent instead. `Json` reads the body, and a body can only be read once, so it must come last. The others only read `Parts`, the request without its body.*
2. In `Arc<RwLock<Store>>`, what does each part do? *`Arc` lets many requests own the same store at the same time: each clone is just a pointer and a count. `RwLock` lets many readers in at once, or one writer alone, so two requests can't change the map at the same moment.*
3. Why does argon2 run in `spawn_blocking`? *It's about 300 ms of pure CPU work with no `.await` inside, so it would hold a tokio worker thread the whole time and every other request on that thread would wait (the ticker in `block1.rs` stopped). `spawn_blocking` moves it to a separate thread pool made for blocking work.*
4. Why does logout stop the cookie but not the JWT? *The session id is only a key into `sessions` on the server, so logout deletes the entry and the cookie points to nothing. The JWT carries everything inside it, signed, and the server stores nothing, so there's nothing to delete. It works until its `exp`.*
5. Why is SHA-256 fine for API keys but not for passwords? *Keys are 32 random bytes (2²⁵⁶ possibilities), so guessing is hopeless however fast the hash is, and the server needs the same hash every time to find the key with `api_keys.get(&hash)`. Passwords are short and guessable, so they need a slow, salted hash to make each guess expensive.*

## What I learned this week

- An extractor is the cleanest place for "who is calling": `me` and `list_accounts` don't contain one line of auth logic.
- Writing a request is cheap in Rust and axum. The expensive things were all on purpose: argon2 (slow) and spawn_blocking (keep the runtime free).
- Stateful vs stateless is not an abstract idea: it's the difference between a 401 and a 200 after logout.
- The same status code can still leak information through time.
- A test that only checks status codes would never have caught the timing bug.

## Still open

- `AuthUser` works only with the auth router's state, so snippets aren't protected yet. Shared app state comes with layers on day 17 and 18.
- The JWT secret is in the code. Config and secrets are day 38.
- Sessions never expire on the server, API keys never expire, and keys can't be listed or deleted.
- No rate limit on login (day 44).
- The admin rule (first account) is only for learning.

## Post idea

Weekly thread: auth from first principles in Rust. The hook: "I broke my login on purpose. A test caught it."

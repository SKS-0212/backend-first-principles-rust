# FP Day 12: authentication part 2, sessions and JWTs

Video 8, from 32:00 to 1:04:00: cookies, sessions and JWTs. Build: login, `/me` and logout in `snipbox/src/auth.rs`, with both a session cookie and a JWT, plus an `AuthUser` extractor. The JWT experiment is in `snipbox/examples/jwt1.rs`.

## From the video

| Idea | In one line |
|---|---|
| Cookie | The server sets it with `Set-Cookie`. The browser stores it and sends it back by itself in a `Cookie` header on every request to that site. |
| `HttpOnly` | JavaScript can't read the cookie, so an injected script (XSS) can't steal it. |
| `Secure` | Sent over HTTPS only. Left out here because localhost is plain `http`. |
| `SameSite=Lax` | Not sent when another site triggers the request, which blocks CSRF. |
| JWT | `header.payload.signature`. The first two are base64 JSON that anyone can read. The signature needs the server's secret. |
| Sessions vs JWT | Sessions: browser apps, instant logout and bans. JWT: many servers or API clients, no shared store. Many apps use both. |

## The routes

| Request | Success | Failure |
|---|---|---|
| `POST /api/v1/login` | `200` + `{id, email, token}` + `Set-Cookie: session=...` | `401` for a wrong password or an unknown email |
| `GET /api/v1/me` | `200` + `{id, email}` | `401` with no valid token and no valid session |
| `POST /api/v1/logout` | `204` + a cookie with `Max-Age=0` | always `204` (idempotent) |

## Login

1. Find the account under a **read lock inside a `{ }` block**. The guard is dropped at the `}` before the `.await`, which axum requires, and only the id and a clone of the hash are copied out.
2. Check the password in `spawn_blocking`. `PasswordHash::new` reads the salt back out of the stored string, and `verify_password` hashes the typed password with that same salt.
3. Give the same `401` for an unknown email and for a wrong password.
4. Make a session id from 32 random bytes (`rand::random()`, printed as 64 hex characters), and store `session id -> user id`.
5. Make a JWT: `Claims { sub: user id, exp: now + 15 minutes }`, signed with HS256.

A handler can return headers: `([(SET_COOKIE, cookie)], Json(view))`. A status goes first: `(StatusCode::NO_CONTENT, [(SET_COOKIE, cookie)])`.

## `?` on Option and Result

```rust
let user_id: u64 = *store.sessions.get(&session_id).ok_or(StatusCode::UNAUTHORIZED)?;
```

`.get` gives `Option<&u64>`. `.ok_or(...)` turns `None` into `Err(401)`. `?` gives the value, or returns the error from the function right there. `*` copies the `u64` out of the reference (`.copied()` does the same on an `Option`). `.ok()?` turns a `Result` into an `Option` and stops on `None`.

## What `jwt1.rs` showed

| Test | Result |
|---|---|
| read the payload with no secret | works: never put secrets in a JWT |
| right secret | `Ok` |
| wrong secret | `InvalidSignature` |
| `sub` changed from 1 to 2, real signature kept | `InvalidSignature`: a one-digit change makes a completely different signature |
| `exp` in the past | `ExpiredSignature` |

- Every JWT starts with `eyJ`, which is `{"` in base64.
- A JWT has no randomness: the same claims and secret give the same token. A session id is safe because it is random. A JWT is safe because of its signature.
- `jsonwebtoken` 12 needs a crypto backend: `--features rust_crypto` (pure Rust).

## The `AuthUser` extractor

```rust
impl FromRequestParts<AuthState> for AuthUser {
    type Rejection = StatusCode;
    async fn from_request_parts(parts: &mut Parts, state: &AuthState) -> Result<Self, Self::Rejection>
}
```

- It tries `Authorization: Bearer <token>` first, with no lock: checking a JWT needs only the secret. That's stateless. Then it tries the session cookie, which needs the store: that's stateful.
- If it fails, the handler never runs and axum sends the rejection (`401`).
- `Parts` is the request without its body. That's why `Json`, which reads the body, must be the last argument, and parts extractors can go anywhere.
- `me` now takes `user: AuthUser` and no longer knows how the user was found.

## What I learned by running it

- **Logout kills the session, but not the JWT.** After logout, the old cookie got `401` and the token still got `200`. The server stored nothing about the token, so there was nothing to delete. It lives until `exp`, which is why tokens are kept short.
- **An unknown email answers 340 times faster than a wrong password** (0.001 s against 0.33 s), because no hash runs. Both say `401`, but the time tells an attacker which emails have accounts. This is a timing attack, and the leak is called user enumeration.
- Every login makes a new session id. Old ones stay valid, which is how a phone and a laptop are both logged in.
- A failed login never creates a session or a token: the `return Err` comes first.
- I hit `401` three times because the server restarted and the accounts in memory were gone. Now signup and login run in one command.

## Still open

- The timing leak on unknown emails (day 13).
- The JWT secret is in the code. It should come from an environment variable.
- Sessions never expire on the server: only the browser drops the cookie after an hour.
- There's no refresh token, so a JWT can't be cancelled before its 15 minutes are up.
- Snippets aren't protected yet: `AuthUser` works only with the auth router's state.
- Clippy still suggests `!(8..=128).contains(&length)`.

## Post idea

"I logged out. My token still worked."

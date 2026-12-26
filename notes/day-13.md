# FP Day 13: authentication part 3, roles, API keys and timing

Video 8, from 1:04:00 to the end (1:35:00): authorization, RBAC, OAuth, API keys and timing attacks. Build in `snipbox/src/auth.rs`: the day 12 timing leak fixed, a `Role` on every account, an `AdminUser` extractor that answers `403`, and API keys stored as SHA-256 hashes.

## From the video

| Idea | In one line |
|---|---|
| Authentication vs authorization | Authentication: who are you? Authorization: are you allowed to do this? |
| `401` vs `403` | `401`: I don't know who you are, so log in. `403`: I know who you are, and the answer is no. Logging in again fixes a `401`, never a `403`. |
| RBAC | Permissions go to roles (manager, member), and people get roles. In Jira, a manager can create and delete tasks, and a member can read and update them. |
| OAuth | "Log in with Google": the app never sees the Google password. It gets a token with limited scopes, and the user can cancel it at any time. |
| API keys | Long random secrets for programs (scripts, other servers), not people. They last a long time and can be cancelled one at a time. |
| Timing attack | Two answers can say the same thing (`401`) but take different times, and the time leaks what the words don't. |

## The routes added today

| Request | Success | Failure |
|---|---|---|
| `GET /api/v1/admin/accounts` | `200` + every account, sorted by id | `401` not logged in, `403` logged in but not admin |
| `POST /api/v1/api-keys` | `201` + `{"key": "sk_..."}`, shown once | `401` not logged in |

`/me` now also shows `role`, and every route that takes `AuthUser` accepts an `X-Api-Key` header.

## 1. The timing leak, fixed

Yesterday an unknown email returned at once, with no hash checked. Now it checks the password against a fake argon2 hash (`DUMMY_HASH`), made with the same settings (`m=19456,t=2,p=1`) so it costs the same time:

```rust
let (id, stored_hash): (Option<u64>, String) = match found {
    Some((id, hash)) => (Some(id), hash),
    None => (None, DUMMY_HASH.to_string()),
};
// ... spawn_blocking(check_password) ...
if !ok {
    return Err(StatusCode::UNAUTHORIZED);
}
let id: u64 = id.ok_or(StatusCode::UNAUTHORIZED)?;
```

| Login | Day 12 | Day 13 |
|---|---|---|
| right password | 200 in 0.33 s | 200 in 0.32 s |
| wrong password | 401 in 0.33 s | 401 in 0.32 s |
| unknown email | 401 in **0.001 s** | 401 in **0.32 s** |
| unknown email + the fake hash's real password | (not tested) | 401 in 0.34 s |

The last row is why both checks are needed. The password matches the fake hash, so `ok` is `true`, but `id` is `None`, and `id.ok_or(...)?` stops it.

## 2. Roles

```rust
#[derive(Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Role {
    User,
    Admin,
}
```

- `rename_all = "lowercase"` makes `Role::Admin` show up as `"admin"` in the JSON.
- `Copy` lets `role: account.role` work without `.clone()`. `PartialEq` lets the code compare with `!=`.
- The rule for now: the first account (id 1) is the admin, and everyone after that is a user.

## 3. `AdminUser`: an extractor built on another extractor

```rust
struct AdminUser; // unit struct: no fields, built by writing `AdminUser`

// inside from_request_parts:
let user: AuthUser = AuthUser::from_request_parts(parts, state).await?; // 401 comes from here
// find the account by user.id ...
if account.role != Role::Admin {
    return Err(StatusCode::FORBIDDEN); // 403 comes from here
}
Ok(AdminUser)
```

A handler becomes admin-only by taking `_admin: AdminUser`. The `_` says "I only need this check to run". `list_accounts` has no `if` about roles at all.

| Call | Result | Decided by |
|---|---|---|
| no token | `401` | the `?` after `AuthUser::from_request_parts(...).await` |
| b's token (user) | `403` | `if account.role != Role::Admin` |
| a's token (admin) | `200` + both accounts | passes both checks |

## 4. API keys: why SHA-256 and not argon2

- A key is `sk_` + 64 hex characters (32 random bytes, the same as a session id). The `sk_` prefix makes a leaked key easy to spot, as with Stripe's `sk_live_` and GitHub's `ghp_`.
- The server returns the key **once** and stores only `sha256(key) -> user id` in `api_keys`.
- **Argon2 can't work here.** Its random salt gives a different hash every time (day 11). A password login finds the account by email first, then checks one hash. An API key arrives on its own, so the server must find it by its hash, `api_keys.get(&hash)`, and that needs the same input to always give the same hash.
- **A fast hash is safe here.** Passwords are weak (`hunter42`), so they need a slow hash to stop guessing. A key is 2²⁵⁶ random possibilities, so guessing is hopeless even at billions of tries a second.

`AuthUser` now tries, in order: Bearer token, then `X-Api-Key`, then the session cookie. The API key check must come after `let store` (it needs the map) and before the session line (whose `?` returns `401`).

| Call (with keys only, no token, no cookie) | Result |
|---|---|
| `/me` with b's key | `200`, user 2 |
| `/me` with `sk_1234` | `401` |
| `/admin/accounts` with b's key | `403` |
| `/admin/accounts` with a's key | `200` |

`AdminUser` accepted keys with no change, because it calls `AuthUser` first.

## Errors I hit

- **E0728 and E0277.** The IDE wrote the long signature `fn from_request_parts(...) -> impl Future<Output = ...> + Send`. A plain `fn` can't use `.await`, and its body returns a `Result`, not a future. Fixed by writing `async fn ... -> Result<Self, Self::Rejection>`, as in `AuthUser`.
- **E0308 (mismatched types).** `.await` gives `Result<AuthUser, StatusCode>`, not `AuthUser`. The missing `?` unwraps it and passes the `401` on.
- **404 on a new route.** `.route("/api-ke")` was unfinished, so the build failed and the **old** server was still answering. When a new route gives 404, check that the new build really started.

## Still open

- The admin rule (first account) is only for learning. A real app would use a setup command or a database flag.
- API keys never expire, and there's no route to list or delete them.
- The JWT secret is still in the code. It should come from an environment variable.
- Snippets aren't protected yet: `AuthUser` works only with the auth router's state.
- Clippy still suggests `!(8..=128).contains(&length)`.
- Day 14 (recap): tests for all of this.

## Post idea

"I fixed a security bug by making my login slower." With the 401 vs 403 diagram.

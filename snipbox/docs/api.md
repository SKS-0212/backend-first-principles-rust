# Snipbox API design

This is the design for the whole snipbox API, written on day 19 before more code. It has three parts:

1. The REST rules snipbox follows.
2. The API **as it is today** (end of day 18), with a review against those rules.
3. The **target** API, and which day each change lands on.

All paths start with `/api/v1`. Bodies are JSON.

---

## 1. The rules

### Resources are nouns

A resource is a **thing** the API stores, not an action. The URI names the thing, and the HTTP method says what to do with it.

| Rule | Good | Bad |
|---|---|---|
| Plural nouns | `/snippets` | `/snippet`, `/getSnippets` |
| No verbs in the path | `POST /snippets` | `POST /createSnippet` |
| The id goes in the path | `/snippets/7` | `/snippet?id=7` |
| The query only shapes a list | `/snippets?language=rust&page=2` | `/snippets?action=delete` |
| Lowercase, with hyphens | `/api-keys` | `/apiKeys`, `/api_keys` |
| Nest only what belongs to something, one level deep | `/accounts/me/api-keys` | `/accounts/3/api-keys/9/uses/2` |
| A version in front | `/api/v1/...` | breaking changes with no version |

Who may call an endpoint is a **rule**, not part of the path. So admin-only lists go at `GET /accounts`, with a 403 for non-admins, not under `/admin/accounts`.

### Methods

| Method | Means | Safe? | Idempotent? | Usual success |
|---|---|---|---|---|
| `GET` | read | yes | yes | 200 |
| `POST` | create (or a custom action) | no | **no** | 201 (+ `Location`) |
| `PUT` | replace the whole thing | no | yes | 200 |
| `PATCH` | change some fields | no | not always | 200 |
| `DELETE` | remove | no | yes | 204 |

- **Safe** means it changes nothing on the server.
- **Idempotent** means sending it once or 10 times leaves the server in the same state. 10 `POST /snippets` make 10 snippets. 10 `DELETE /snippets/7` leave the same result as one: snippet 7 is gone. The response can differ (204, then 404), but the state doesn't.
- Idempotent requests are safe to **retry** when the network drops. A POST retry can create a duplicate, which a later day can fix with an `Idempotency-Key` header.

### Stateless

Each request carries everything the server needs to know who you are: a JWT in `Authorization: Bearer ...`, or an `x-api-key`. The server remembers nothing between requests. Snipbox's **session cookie is the exception**: the server keeps a session store, so that part is stateful.

### Status codes snipbox uses

| Code | When |
|---|---|
| 200 | read, replaced or changed |
| 201 | created |
| 204 | done, no body (delete, logout) |
| 400 | the body isn't valid JSON |
| 401 | not logged in, or a wrong password |
| 403 | logged in, but not allowed (not an admin, not the owner) |
| 404 | no such thing |
| 409 | conflict (the email is taken) |
| 422 | valid JSON, bad values (blank title, unknown language, short password) |

---

## 2. Today's API (end of day 18)

Every response has an `x-request-id` header (day 18).

### Auth

| Method | Path | Auth | Body | Success | Errors |
|---|---|---|---|---|---|
| POST | `/signup` | none | `{ email, password }` | 201 `{ id, email, role }` | 400, 409, 422 `{ "errors": {...} }` |
| POST | `/login` | none | `{ email, password }` | 200 `{ id, email, token }` + session cookie | 401, 422 |
| GET | `/me` | any | none | 200 `{ id, email, role }` | 401 |
| POST | `/logout` | cookie | none | 204, cookie cleared | none |
| GET | `/admin/accounts` | admin | none | 200 `[{ id, email, role }]` | 401, 403 |
| POST | `/api-keys` | any | none | 201 `{ key }` (shown once) | 401 |

"Any" means a Bearer JWT, an `x-api-key`, or the session cookie (`AuthUser`, day 12–13). The first account made is the admin.

### Snippets

| Method | Path | Auth | Body | Success | Errors |
|---|---|---|---|---|---|
| GET | `/snippets` | none | none | 200 `{ data, page, limit, total }` (since day 20) | 400 (bad number) |
| POST | `/snippets` | none | `{ title, language, code }` | 201 `snippet` | 422 |
| GET | `/snippets/{id}` | none | none | 200 `snippet` | 404 |
| PUT | `/snippets/{id}` | none | `{ title, language, code }` | 200 `snippet` | 404, 422 |
| DELETE | `/snippets/{id}` | none | none | 204 | 404 |

A snippet is `{ id, title, language, code }`. `language` must be one of `rust`, `python`, `javascript`, `go`.

### Leftovers from day 9

| Method | Path | What it is |
|---|---|---|
| GET, POST | `/users` | a fake list with one hard-coded user |
| GET | `/users/{id}` | always returns "Sachin" |

### Review: what breaks the rules today

| Today | Problem | Target |
|---|---|---|
| `POST /signup` | a verb; it creates an account | `POST /accounts` |
| `POST /login` | a verb; it creates a session (and a token) | `POST /sessions` |
| `POST /logout` | a verb; it removes your session | `DELETE /sessions/current` |
| `GET /me` | fine to read, but it's an account | `GET /accounts/me` (`me` stands for your own id) |
| `GET /admin/accounts` | "admin" is a permission, not a resource | `GET /accounts`, with a 403 for non-admins |
| `POST /api-keys` | the key belongs to an account; you can't list or revoke keys | `/accounts/me/api-keys`, with GET, POST and DELETE |
| `/users`, `/users/{id}` | fake data, and a second name for accounts | removed |
| `POST /snippets` with no `Location` | the client can't tell where the new snippet lives without reading the body | add `Location: /api/v1/snippets/7` |
| Snippets need no login | anyone can change or delete anyone's snippet | writes need a login, and only the owner may change one (403) |
| Error bodies | some are JSON (`{ "errors": ... }`), some are plain text, some are empty | one error body everywhere |

Auth paths are the place where many real APIs bend REST (`/login` is common and easy to read). Snipbox moves to `/sessions` anyway, so the whole API follows one rule, and so that "log out" is a plain `DELETE`.

---

## 3. Target API

### Resources

| Resource | All of them | One of them | Belongs to |
|---|---|---|---|
| account | `/accounts` | `/accounts/{id}`, `/accounts/me` | none |
| session | none (you only see your own) | `/sessions/current` | an account |
| API key | `/accounts/me/api-keys` | `/accounts/me/api-keys/{id}` | an account |
| snippet | `/snippets` | `/snippets/{id}` | an account (its owner) |
| tag | `/tags` | none | many snippets |

### Accounts and sessions

| Method | Path | Auth | Body | Success | Errors | Idempotent |
|---|---|---|---|---|---|---|
| POST | `/accounts` | none | `{ email, password }` | 201 account + `Location` | 400, 409, 422 | no |
| GET | `/accounts` | admin | none | 200 `[account]` | 401, 403 | yes |
| GET | `/accounts/me` | any | none | 200 account | 401 | yes |
| GET | `/accounts/{id}` | admin, or yourself | none | 200 account | 401, 403, 404 | yes |
| POST | `/sessions` | none | `{ email, password }` | 201 `{ token }` + session cookie | 401, 422 | no |
| DELETE | `/sessions/current` | cookie | none | 204, cookie cleared | none | yes |

An account is `{ id, email, role }`. It never includes the password hash.

### API keys

| Method | Path | Auth | Body | Success | Errors | Idempotent |
|---|---|---|---|---|---|---|
| POST | `/accounts/me/api-keys` | any | `{ name }` | 201 `{ id, name, key }`, the key shown **once** | 401, 422 | no |
| GET | `/accounts/me/api-keys` | any | none | 200 `[{ id, name, prefix, created_at }]`, never the key | 401 | yes |
| DELETE | `/accounts/me/api-keys/{id}` | any | none | 204 | 401, 404 | yes |

Keys need an id and a name so they can be listed and revoked. Only the SHA-256 of a key is stored (day 13). The list shows the first few characters (`sk_3f9a…`) so you can tell keys apart.

### Snippets

| Method | Path | Auth | Body | Success | Errors | Idempotent |
|---|---|---|---|---|---|---|
| GET | `/snippets` | none | none | 200 `{ data, page, limit, total }` | 400 (bad number) | yes |
| POST | `/snippets` | any | `{ title, language, code, tags }` | 201 snippet + `Location` | 401, 422 | no |
| GET | `/snippets/{id}` | none | none | 200 snippet | 404 | yes |
| PUT | `/snippets/{id}` | owner | all fields | 200 snippet | 401, 403, 404, 422 | yes |
| PATCH | `/snippets/{id}` | owner | some fields | 200 snippet | 401, 403, 404, 422 | yes, for these fields |
| DELETE | `/snippets/{id}` | owner | none | 204 | 401, 403, 404 | yes |
| POST | `/snippets/{id}/fork` | any | none | 201 a copy you own + `Location` | 401, 404 | no |

A snippet becomes `{ id, title, language, code, tags, owner_id, created_at, updated_at }`.

- `PUT` replaces everything, so a missing field is a 422, not "keep the old value". `PATCH` changes only the fields that are sent.
- `fork` is a **custom action**: no HTTP method means "copy". It's a `POST` on a sub-path, a verb, and that's the accepted way to do it. Keep custom actions rare.
- Reading stays open to everyone. Snippets are meant to be shared.

### Shaping the list (built on day 20)

```
GET /snippets?language=rust&sort=-id&page=2&limit=20
```

| Param | Meaning | If missing or odd |
|---|---|---|
| `language` | only snippets in this language | missing: all languages |
| `sort` | `id`, `-id`, `title`, `-title`; a `-` means biggest first | missing or unknown: `id` |
| `page` | which page, from 1 | missing or 0: page 1 |
| `limit` | page size | missing: 20; kept within 1 to 100 |
| `tag`, `owner` | filters, once tags (day 24) and owners exist | |

A `page` or `limit` that isn't a number (`?page=abc`) is a 400, from axum's `Query`.

The order inside the service is fixed: **sort, then filter, then count `total`, then skip and take**. Paging before the filter or the sort gives wrong pages, and counting after the paging gives a `total` of one page.

The response wraps the list so there's room for paging info:

```json
{ "data": [ ... ], "page": 2, "limit": 20, "total": 45 }
```

From `total` and `limit` a client can work out the number of pages.

**Offset, not cursor, for now.** Page numbers are simple and let a client jump to page 7. Their weak spot: if a snippet is added while someone is paging, everything shifts by one and an item shows up twice. A cursor (`?after=60`, "start after the last one I saw") doesn't shift, and a database can jump straight to it with an index, while `OFFSET 100000` still walks past 100,000 rows. Cursor paging is worth it on the database days, with real data to measure (days 25 and 27).

### Tags

| Method | Path | Auth | Success |
|---|---|---|---|
| GET | `/tags` | none | 200 `[{ name, count }]` |

Tags are created by using them on a snippet, so there's no `POST /tags`.

### Search (day 34)

`GET /search?q=...` returns snippets ranked by relevance. It isn't a filter on `/snippets`, because results are sorted by how well they match, not by a field.

### One error body (day 22)

Every error, from every endpoint:

```json
{
  "error": {
    "code": "validation_failed",
    "message": "Some fields are not valid.",
    "fields": { "email": "email must be at most 254 characters" },
    "request_id": "f3c18aae641eb58c"
  }
}
```

- `code` is for programs and never changes.
- `message` is for people.
- `fields` appears only for 422.
- `request_id` is the same id as the `x-request-id` header (day 18).

---

## 4. When each change lands

| Change | Day |
|---|---|
| Filters, sorting, paging, the `{ data, page, limit, total }` wrapper | 20 (done) |
| Cursor paging, compared with offset on real data | 25–27 |
| One error body, `PATCH`, `fork`, `Location` on 201 | 22 |
| Accounts, sessions and API keys moved to the new paths, `/users` removed | 22 (with the error body, so the clients change once) |
| Snippet owners, login required for writes, 403 for non-owners | 24 (the schema adds `owner_id`) |
| Tags | 24–25 |
| Search | 34 |
| `Idempotency-Key` for POST | not planned yet |

# FP Day 19: REST API design, part 1

Video: [11. Complete REST API Design](https://www.youtube.com/watch?v=RG6q57DwV8Y), 0:00 to about 40:00.

No Rust code today. The output is a design for the whole snipbox API, written before more code: **[snipbox/docs/api.md](../snipbox/docs/api.md)**. Claude wrote it from the real routes at my request; I read it.

## My answers, with corrections

1. **REST** is Representational State Transfer. I said a resource is "list and get". *Those are actions. A resource is the **thing**: snippets, accounts, sessions, API keys.*
2. **`POST /snippets` beats `POST /createSnippet`**, because it's easier to read. *Also because the method already says the action. The URI only names the thing, so one URI serves both `GET` (list) and `POST` (create).*
3. **Idempotent** means no change after many requests: GET, PUT and DELETE are. *Right. POST isn't: 10 POSTs make 10 snippets. A second DELETE gives 404, but the server's state is the same, so it still counts.*
4. Skipped. *Stateless means every request carries everything needed (a JWT, an API key), and the server remembers nothing between requests. Snipbox's session cookie is the stateful part.*
5. I picked `/snippet?id=7`. *It should be `/snippets/7`: the path says **which thing**, and the query only shapes a list (`/snippets?language=rust`).*

## The rules in one table

| Rule | Good | Bad |
|---|---|---|
| Plural nouns | `/snippets` | `/getSnippets` |
| No verbs in the path | `POST /snippets` | `POST /createSnippet` |
| Id in the path | `/snippets/7` | `/snippet?id=7` |
| Query only shapes a list | `?language=rust&page=2` | `?action=delete` |
| Lowercase with hyphens | `/api-keys` | `/apiKeys` |
| Nest one level, only what belongs | `/accounts/me/api-keys` | deeper |

| Method | Safe? | Idempotent? |
|---|---|---|
| GET | yes | yes |
| POST | no | no |
| PUT | no | yes |
| PATCH | no | not always |
| DELETE | no | yes |

## What the review found in today's snipbox

| Today | Target |
|---|---|
| `POST /signup` | `POST /accounts` |
| `POST /login` | `POST /sessions` |
| `POST /logout` | `DELETE /sessions/current` |
| `GET /me` | `GET /accounts/me` |
| `GET /admin/accounts` | `GET /accounts` (403 for non-admins: a permission isn't a path) |
| `POST /api-keys` | `/accounts/me/api-keys`, with list and revoke |
| `/users` (fake, from day 9) | removed |
| 201 with no `Location` | `Location: /api/v1/snippets/7` |
| anyone can change any snippet | login for writes, only the owner (403) |
| three kinds of error body | one `{ "error": { code, message, fields, request_id } }` |

New endpoints in the target: `PATCH /snippets/{id}`, `POST /snippets/{id}/fork` (a custom action), `GET /tags`, `GET /search?q=`, and paging with `?limit=&cursor=`.

## Questions to test myself

1. Why is `GET /accounts` with a 403 better than `/admin/accounts`? *Who may call an endpoint is a rule, not a resource.*
2. Is `DELETE /snippets/7` still idempotent if the second call returns 404? *Yes. Idempotent is about the server's state, not the response.*
3. When is a verb in the path OK? *For a custom action that no method covers, like `POST /snippets/7/fork`. Keep them rare.*
4. Why does `PUT` with a missing field give 422? *`PUT` replaces the whole thing, so every field must be sent. `PATCH` is for changing some fields.*
5. Why does `POST /snippets` return a `Location` header? *It tells the client the URI of the new thing.*

## Still open

- Nothing changed in code today. The changes land on days 20, 22, 24 and 34 (table at the end of `api.md`).

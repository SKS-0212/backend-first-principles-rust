# FP Day 6: routing

Video: [6. What is Routing in Backend? How Requests Find Their Way Home](https://www.youtube.com/watch?v=SubuU1iOC2s)

## What a router does

It looks at the **method** and the **path** of a request and picks the code that should answer it. That code is called a handler.

The method says *what* to do, the path says *to which thing*. `GET /users` and `POST /users` have the same path, but they go to different handlers.

## Static and dynamic routes

| Kind | Route | Matches |
|---|---|---|
| static | `/users` | only `/users` |
| dynamic | `/users/:id` | `/users/42`, `/users/7`, ... |

A static route is fixed text. A dynamic route has a part that can be anything, and the router passes that value (`id = 42`) to the handler.

## Path or query?

| | Path parameter | Query parameter |
|---|---|---|
| Answers | **which** thing? | **how** should the list look? |
| Example | `/users/42` | `/users?page=2&sort=name` |
| Used for | identifying one resource | filtering, sorting, searching, paging |
| Required? | yes, without it the route is a different one | usually optional |

## Why put a version in the path

When the shape of a request or response changes, apps that still expect the old shape would break. With versions, `/api/v1/users` keeps working for them while new apps use `/api/v2/users`. The old version is removed once nobody needs it.

## 404 or 405?

For a server that has only `GET /users`:

| Request | Status | Why |
|---|---|---|
| `GET /banana` | `404 Not Found` | the path doesn't exist |
| `DELETE /users` | `405 Method Not Allowed` | the path exists, but not with this method |

A `405` response also has to list the allowed methods in an `Allow` header: `Allow: GET`.

## What I built

- `src/routes.rs`: a table of routes. `find_route` goes through it row by row, and `match_path` compares a pattern such as `/users/:id` with a real path, part by part. Each request ends as found, 404 or 405.
- `src/handlers.rs`: one function per route. Each one gets a `Context` with the path parameters, the query and the body.
- `src/request.rs`: `split_query` cuts `/users?page=2` into the path and a map of query parameters.
- `src/status.rs`: two new codes, `404` and `405`.
- 33 tests in total.

| Request | Reply | Status |
|---|---|---|
| `GET /users` | `all users` | `200` |
| `GET /users?page=2` | `users, page 2` | `200` |
| `GET /users/42` | `user 42` | `200` |
| `POST /users` with a body | `user created: name=sachin` | `200` |
| `DELETE /users` | `method not allowed` | `405` |
| `GET /banana` | `not found` | `404` |

## What I learned by running it

- **The text and the status can disagree.** My router chose `NotFound`, but a few lines later I sent `StatusCode::Ok` anyway. The reply said "not found" with `200 OK`. Browsers, caches and other programs read the status, not the text.
- No test caught it, because no test checks the status the server really sends.
- A wrong method only means "not this row". The router knows it is a `405` only after checking every row.
- A function can be stored in a struct: `fn(&Context) -> String`. That is what makes a route table possible.
- All handlers need the same type to fit in one table, so each one takes the context even if it doesn't use it.
- The query must be cut off before routing. Otherwise `/users?page=2` doesn't match `/users`.
- Header names ignore case, but paths and query names don't: `Page` and `page` are different.
- When there are many compiler errors, fix the first one and run again. Later ones are often caused by it.

## Still open

- A `405` has to list the allowed methods in an `Allow` header. Mine doesn't yet.
- Creating something should answer `201 Created`. Every handler sends `200` for now.
- Special characters in the query arrive encoded (`%20` for a space), and I don't decode them.
- No test sends a whole request through the server and checks the reply.

## Post idea

"My server said 'not found' with status 200 OK."

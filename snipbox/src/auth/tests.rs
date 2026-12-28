// Tests for the auth router. Each test builds a fresh `router()`, so each one
// starts with an empty store, and sends requests to it with `oneshot`: no
// port, no server, no curl.

use super::*;
use axum::body::{Body, to_bytes};
use axum::http::{Request, Response};
use serde_json::{Value, json};
use std::time::{Duration, Instant};
use tower::ServiceExt;

const PASSWORD: &str = "hunter42";

// ---------- helpers ----------

async fn send(app: &Router, request: Request<Body>) -> Response<Body> {
    // `oneshot` takes the router by value, and cloning a Router is cheap:
    // the state inside is an Arc, so every clone shares the same store.
    app.clone().oneshot(request).await.unwrap()
}

fn post_json(uri: &str, body: Value) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

fn with_header(method: &str, uri: &str, name: &str, value: &str) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header(name, value)
        .body(Body::empty())
        .unwrap()
}

fn no_auth(method: &str, uri: &str) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .body(Body::empty())
        .unwrap()
}

async fn body_json(response: Response<Body>) -> Value {
    let bytes: axum::body::Bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

async fn sign_up(app: &Router, email: &str, password: &str) -> StatusCode {
    let body: Value = json!({ "email": email, "password": password });
    send(app, post_json("/signup", body)).await.status()
}

async fn log_in(app: &Router, email: &str, password: &str) -> Response<Body> {
    let body: Value = json!({ "email": email, "password": password });
    send(app, post_json("/login", body)).await
}

async fn token_for(app: &Router, email: &str) -> String {
    let response: Response<Body> = log_in(app, email, PASSWORD).await;
    let json: Value = body_json(response).await;
    json["token"].as_str().unwrap().to_string()
}

// "session=ab12...; HttpOnly; ..." -> "session=ab12..."
fn session_cookie(response: &Response<Body>) -> String {
    let set_cookie: &str = response.headers()[SET_COOKIE].to_str().unwrap();
    set_cookie.split(';').next().unwrap().to_string()
}

fn bearer(token: &str) -> String {
    format!("Bearer {token}")
}

// ---------- signup ----------

#[tokio::test]
async fn signup_gives_201_then_409_for_the_same_email() {
    let app: Router = router();

    assert_eq!(
        sign_up(&app, "a@x.com", PASSWORD).await,
        StatusCode::CREATED
    );
    assert_eq!(
        sign_up(&app, "a@x.com", PASSWORD).await,
        StatusCode::CONFLICT
    );
}

#[tokio::test]
async fn password_outside_8_to_128_bytes_is_422() {
    let app: Router = router();
    let too_long: String = "x".repeat(129);

    assert_eq!(
        sign_up(&app, "a@x.com", "short").await,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        sign_up(&app, "a@x.com", &too_long).await,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        sign_up(&app, "a@x.com", "exactly8").await,
        StatusCode::CREATED
    );
}

#[tokio::test]
async fn first_account_is_admin_and_the_next_is_user() {
    let app: Router = router();
    sign_up(&app, "a@x.com", PASSWORD).await;
    sign_up(&app, "b@x.com", PASSWORD).await;

    let a: Value = body_json(log_in(&app, "a@x.com", PASSWORD).await).await;
    let b: Value = body_json(log_in(&app, "b@x.com", PASSWORD).await).await;
    let a_me: Value = body_json(
        send(
            &app,
            with_header(
                "GET",
                "/me",
                "authorization",
                &bearer(a["token"].as_str().unwrap()),
            ),
        )
        .await,
    )
    .await;
    let b_me: Value = body_json(
        send(
            &app,
            with_header(
                "GET",
                "/me",
                "authorization",
                &bearer(b["token"].as_str().unwrap()),
            ),
        )
        .await,
    )
    .await;

    assert_eq!(a_me["role"], "admin");
    assert_eq!(b_me["role"], "user");
}

// ---------- login ----------

#[tokio::test]
async fn login_gives_200_with_token_and_cookie() {
    let app: Router = router();
    sign_up(&app, "a@x.com", PASSWORD).await;

    let response: Response<Body> = log_in(&app, "a@x.com", PASSWORD).await;
    assert_eq!(response.status(), StatusCode::OK);

    let cookie: &str = response.headers()[SET_COOKIE].to_str().unwrap();
    assert!(cookie.starts_with("session="));
    assert!(cookie.contains("HttpOnly"));

    let json: Value = body_json(response).await;
    assert!(json["token"].as_str().unwrap().starts_with("eyJ"));
}

#[tokio::test]
async fn wrong_password_and_unknown_email_are_both_401_with_no_cookie() {
    let app: Router = router();
    sign_up(&app, "a@x.com", PASSWORD).await;

    let wrong: Response<Body> = log_in(&app, "a@x.com", "wrongpass").await;
    let unknown: Response<Body> = log_in(&app, "nobody@x.com", PASSWORD).await;

    assert_eq!(wrong.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(unknown.status(), StatusCode::UNAUTHORIZED);
    assert!(wrong.headers().get(SET_COOKIE).is_none());
    assert!(unknown.headers().get(SET_COOKIE).is_none());
}

#[tokio::test]
async fn unknown_email_still_matches_the_dummy_hash_password_and_gets_401() {
    // The password of DUMMY_HASH passes check_password, so only the
    // `id.ok_or(...)?` line stops this login.
    let app: Router = router();

    let response: Response<Body> = log_in(&app, "nobody@x.com", "never-a-real-password").await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn unknown_email_is_not_much_faster_than_a_wrong_password() {
    // Day 12: unknown email 0.001 s, wrong password 0.33 s. With the dummy
    // hash both run argon2. The check is loose (5x) so a busy PC can't
    // make it fail, but the old 300x gap would.
    let app: Router = router();
    sign_up(&app, "a@x.com", PASSWORD).await;

    let start: Instant = Instant::now();
    log_in(&app, "a@x.com", "wrongpass").await;
    let wrong_password: Duration = start.elapsed();

    let start: Instant = Instant::now();
    log_in(&app, "nobody@x.com", PASSWORD).await;
    let unknown_email: Duration = start.elapsed();

    assert!(
        unknown_email * 5 > wrong_password,
        "unknown email took {unknown_email:?}, wrong password took {wrong_password:?}"
    );
}

// ---------- /me, sessions and tokens ----------

#[tokio::test]
async fn me_works_with_bearer_or_cookie_and_is_401_without_either() {
    let app: Router = router();
    sign_up(&app, "a@x.com", PASSWORD).await;
    let login: Response<Body> = log_in(&app, "a@x.com", PASSWORD).await;
    let cookie: String = session_cookie(&login);
    let token: String = body_json(login).await["token"]
        .as_str()
        .unwrap()
        .to_string();

    let by_token: Response<Body> = send(
        &app,
        with_header("GET", "/me", "authorization", &bearer(&token)),
    )
    .await;
    let by_cookie: Response<Body> = send(&app, with_header("GET", "/me", "cookie", &cookie)).await;
    let by_nothing: Response<Body> = send(&app, no_auth("GET", "/me")).await;
    let by_fake_cookie: Response<Body> =
        send(&app, with_header("GET", "/me", "cookie", "session=1234")).await;
    let by_broken_token: Response<Body> = send(
        &app,
        with_header("GET", "/me", "authorization", "Bearer not.a.jwt"),
    )
    .await;

    assert_eq!(by_token.status(), StatusCode::OK);
    assert_eq!(by_cookie.status(), StatusCode::OK);
    assert_eq!(by_nothing.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(by_fake_cookie.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(by_broken_token.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn logout_kills_the_session_but_not_the_jwt() {
    let app: Router = router();
    sign_up(&app, "a@x.com", PASSWORD).await;
    let login: Response<Body> = log_in(&app, "a@x.com", PASSWORD).await;
    let cookie: String = session_cookie(&login);
    let token: String = body_json(login).await["token"]
        .as_str()
        .unwrap()
        .to_string();

    let logout: Response<Body> =
        send(&app, with_header("POST", "/logout", "cookie", &cookie)).await;
    assert_eq!(logout.status(), StatusCode::NO_CONTENT);
    assert!(
        logout.headers()[SET_COOKIE]
            .to_str()
            .unwrap()
            .contains("Max-Age=0")
    );

    let old_cookie: Response<Body> = send(&app, with_header("GET", "/me", "cookie", &cookie)).await;
    let same_token: Response<Body> = send(
        &app,
        with_header("GET", "/me", "authorization", &bearer(&token)),
    )
    .await;

    // Stateful: the server deleted the session. Stateless: nothing to delete.
    assert_eq!(old_cookie.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(same_token.status(), StatusCode::OK);
}

// ---------- 401 vs 403 ----------

#[tokio::test]
async fn admin_route_is_401_without_login_403_for_user_200_for_admin() {
    let app: Router = router();
    sign_up(&app, "a@x.com", PASSWORD).await;
    sign_up(&app, "b@x.com", PASSWORD).await;
    let admin_token: String = token_for(&app, "a@x.com").await;
    let user_token: String = token_for(&app, "b@x.com").await;

    let nobody: Response<Body> = send(&app, no_auth("GET", "/admin/accounts")).await;
    let user: Response<Body> = send(
        &app,
        with_header(
            "GET",
            "/admin/accounts",
            "authorization",
            &bearer(&user_token),
        ),
    )
    .await;
    let admin: Response<Body> = send(
        &app,
        with_header(
            "GET",
            "/admin/accounts",
            "authorization",
            &bearer(&admin_token),
        ),
    )
    .await;

    assert_eq!(nobody.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(user.status(), StatusCode::FORBIDDEN);
    assert_eq!(admin.status(), StatusCode::OK);

    let accounts: Value = body_json(admin).await;
    assert_eq!(accounts.as_array().unwrap().len(), 2);
    assert_eq!(accounts[0]["id"], 1);
    assert_eq!(accounts[1]["id"], 2);
}

// ---------- API keys ----------

#[tokio::test]
async fn creating_an_api_key_needs_login_and_gives_a_new_key_each_time() {
    let app: Router = router();
    sign_up(&app, "a@x.com", PASSWORD).await;
    let token: String = token_for(&app, "a@x.com").await;

    let nobody: Response<Body> = send(&app, no_auth("POST", "/api-keys")).await;
    assert_eq!(nobody.status(), StatusCode::UNAUTHORIZED);

    let first: Response<Body> = send(
        &app,
        with_header("POST", "/api-keys", "authorization", &bearer(&token)),
    )
    .await;
    let second: Response<Body> = send(
        &app,
        with_header("POST", "/api-keys", "authorization", &bearer(&token)),
    )
    .await;
    assert_eq!(first.status(), StatusCode::CREATED);

    let first_key: String = body_json(first).await["key"].as_str().unwrap().to_string();
    let second_key: String = body_json(second).await["key"].as_str().unwrap().to_string();
    assert!(first_key.starts_with("sk_"));
    assert_eq!(first_key.len(), 3 + 64);
    assert_ne!(first_key, second_key);
}

#[tokio::test]
async fn api_key_works_like_a_login_and_keeps_the_role() {
    let app: Router = router();
    sign_up(&app, "a@x.com", PASSWORD).await;
    sign_up(&app, "b@x.com", PASSWORD).await;
    let admin_token: String = token_for(&app, "a@x.com").await;
    let user_token: String = token_for(&app, "b@x.com").await;

    let admin_key_response: Response<Body> = send(
        &app,
        with_header("POST", "/api-keys", "authorization", &bearer(&admin_token)),
    )
    .await;
    let user_key_response: Response<Body> = send(
        &app,
        with_header("POST", "/api-keys", "authorization", &bearer(&user_token)),
    )
    .await;
    let admin_key: String = body_json(admin_key_response).await["key"]
        .as_str()
        .unwrap()
        .to_string();
    let user_key: String = body_json(user_key_response).await["key"]
        .as_str()
        .unwrap()
        .to_string();

    let me: Response<Body> = send(&app, with_header("GET", "/me", API_KEY_HEADER, &user_key)).await;
    let fake: Response<Body> =
        send(&app, with_header("GET", "/me", API_KEY_HEADER, "sk_1234")).await;
    let user_on_admin: Response<Body> = send(
        &app,
        with_header("GET", "/admin/accounts", API_KEY_HEADER, &user_key),
    )
    .await;
    let admin_on_admin: Response<Body> = send(
        &app,
        with_header("GET", "/admin/accounts", API_KEY_HEADER, &admin_key),
    )
    .await;

    assert_eq!(me.status(), StatusCode::OK);
    assert_eq!(fake.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(user_on_admin.status(), StatusCode::FORBIDDEN);
    assert_eq!(admin_on_admin.status(), StatusCode::OK);
}

// ---------- plain functions, no router ----------

#[test]
fn api_key_hash_is_the_same_every_time_and_is_not_the_key() {
    // This is why SHA-256 works for keys: the same key always gives the
    // same hash, so the server can find it with `api_keys.get(&hash)`.
    let key: &str = "sk_example";

    assert_eq!(hash_api_key(key), hash_api_key(key));
    assert_ne!(hash_api_key(key), key);
    assert_eq!(hash_api_key(key).len(), 64);
}

#[test]
fn argon2_hash_is_different_every_time_but_both_verify() {
    // And this is why argon2 can't be used for keys: a random salt each time.
    let first: String = hash_password(PASSWORD);
    let second: String = hash_password(PASSWORD);

    assert_ne!(first, second);
    assert!(check_password(PASSWORD, &first));
    assert!(check_password(PASSWORD, &second));
    assert!(!check_password("wrongpass", &first));
}

#[test]
fn dummy_hash_uses_the_same_argon2_settings_as_real_hashes() {
    // If the settings differ, the dummy check costs a different time and
    // the timing leak comes back.
    let real: String = hash_password(PASSWORD);
    let settings: &str = "$argon2id$v=19$m=19456,t=2,p=1$";

    assert!(real.starts_with(settings));
    assert!(DUMMY_HASH.starts_with(settings));
}

#[tokio::test]
async fn bad_email_is_422_with_the_reason() {
    let app: Router = router();
    let body: Value = json!({ "email": "no-at-sign", "password": PASSWORD });
    let response: Response<Body> = send(&app, post_json("/signup", body)).await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let bytes: axum::body::Bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let text: String = String::from_utf8(bytes.to_vec()).unwrap();
    println!("{text}");
    assert!(text.contains("email must contain @"), "got: {text}");
}

#[tokio::test]
async fn email_case_and_spaces_do_not_make_a_new_account() {
    let app: Router = router();
    assert_eq!(
        sign_up(&app, "Asha@X.com", PASSWORD).await,
        StatusCode::CREATED
    );
    assert_eq!(
        sign_up(&app, "asha@x.com", PASSWORD).await,
        StatusCode::CONFLICT
    );

    let response: Response<Body> = log_in(&app, "  ASHA@x.COM ", PASSWORD).await;
    assert_eq!(response.status(), StatusCode::OK);

    let json: Value = body_json(response).await;
    assert_eq!(json["email"], "asha@x.com");
}

#[test]
fn signup_validate_collects_every_error() {
    let raw: SignupBody = SignupBody {
        email: String::from("no-at-sign"),
        password: String::from("short"),
    };
    let errors: FieldErrors = match Signup::validate(raw) {
        Ok(_) => panic!("a bad email and a bad password should fail"),
        Err(errors) => errors,
    };
    let text: String = format!("{errors:?}");
    println!("{text}");
    assert_eq!(
        text,
        r#"FieldErrors({"email": "email must contain @", "password": "password must be 8 to 128 bytes long"})"#
    );
}

#[test]
fn signup_validate_cleans_the_email_but_not_the_password() {
    let raw: SignupBody = SignupBody {
        email: String::from("  Asha@X.com "),
        password: String::from(" hunter42 "),
    };
    let signup: Signup = match Signup::validate(raw) {
        Ok(signup) => signup,
        Err(errors) => panic!("should be valid, got {errors:?}"),
    };
    assert_eq!(signup.email.as_str(), "asha@x.com");
    assert_eq!(signup.password.into_string(), " hunter42 ");
}

#[tokio::test]
async fn signup_with_two_bad_fields_lists_both() {
    let app: Router = router();
    let body: Value = json!({ "email": "no-at-sign", "password": "short" });
    let response: Response<Body> = send(&app, post_json("/signup", body)).await;
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let json: Value = body_json(response).await;
    println!("{json}");
    assert_eq!(json["errors"]["email"], "email must contain @");
    assert_eq!(
        json["errors"]["password"],
        "password must be 8 to 128 bytes long"
    );
}

#[tokio::test]
async fn broken_json_is_400_with_a_json_error() {
    let app: Router = router();
    let request: Request<Body> = Request::builder()
        .method("POST")
        .uri("/signup")
        .header("content-type", "application/json")
        .body(Body::from(r#"{"email": "#))
        .unwrap();
    let response: Response<Body> = send(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let json: Value = body_json(response).await;
    println!("{json}");
    assert!(json["errors"]["body"].is_string());
}

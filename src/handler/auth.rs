use axum::Extension;
use axum::{
    Form,
    extract::State,
    http::{StatusCode, header::SET_COOKIE},
    response::{Html, IntoResponse, Redirect, Response},
};

use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use mongodb::bson::{Document, doc};
use serde::Deserialize;

use crate::AppState;
use crate::error::AppError;
use crate::jwt::Claims;
use crate::session;

const LOGIN_HTML: &str = include_str!("../../templates/login.html");
const CREATE_HTML: &str = include_str!("../../templates/create.html");
// Declare structs for em password
#[derive(Deserialize)]
pub(crate) struct LoginPayload {
    email: String,
    password: String,
}

#[derive(Deserialize)]
struct PasswordRecord {
    password_hash: String,
}

pub(crate) async fn login_page() -> Html<&'static str> {
    Html(LOGIN_HTML)
}
pub(crate) async fn create_page(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Response {
    if claims.sub.as_str() != state.admin_email.as_ref() {
        return StatusCode::FORBIDDEN.into_response();
    }

    Html(CREATE_HTML).into_response()
}
// let hash = users.find_one(doc! { "username": username }).projection(doc! { "password_hash": 1, "_id": 0 }).await?.map(|u| u.password_hash);

pub(crate) async fn login(
    State(state): State<AppState>,
    Form(payload): Form<LoginPayload>,
) -> Response {
    // setupL:
    let mut email = payload.email;

    email.make_ascii_lowercase();

    let email = email.trim(); // Check blanks: 
    if email.is_empty()
        || email.len() > 254
        || payload.password.is_empty()
        || payload.password.len() > 1024
        || !email.is_ascii()
    {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let permit = match state.password_slots.clone().try_acquire_owned() {
        Ok(permit) => permit,
        Err(_) => return StatusCode::TOO_MANY_REQUESTS.into_response(),
    };

    let users = state.db.collection::<PasswordRecord>("users");

    let user = match users
        .find_one(doc! { "email_normalized": email })
        .projection(doc! { "password_hash": 1, "_id": 0 })
        .await
    {
        Ok(Some(user)) => user,
        Ok(None) => return StatusCode::UNAUTHORIZED.into_response(),
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };
    // for failed query
    let password = payload.password;

    let allow_access = tokio::task::spawn_blocking(move || {
        let _permit = permit;

        let argon2 = Argon2::default();

        match PasswordHash::new(&user.password_hash) {
            Ok(hash) => argon2.verify_password(password.as_bytes(), &hash).is_ok(),

            Err(_) => false,
        }
    })
    .await;

    match allow_access {
        Ok(true) => {}

        Ok(false) => return StatusCode::UNAUTHORIZED.into_response(),

        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }

    let (session_token, claims) = match state.jwt.generate(email.to_owned()) {
        Ok(result) => result,
        Err(_) => {
            return AppError::InternalServerError.into_response();
        }
    };
    if let Err(error) = session::register(&state.redis, &claims).await {
        return error.into_response();
    }
    let secure = if state.secure_cookie { "; Secure" } else { "" };

    let cookie =
        format!("session={session_token}; Path=/; HttpOnly; SameSite=Lax; Max-Age=7200{secure}");
    return ([(SET_COOKIE, cookie)], Redirect::to("/")).into_response();
}

pub(crate) async fn create_account(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Form(payload): Form<LoginPayload>,
) -> Response {
    if claims.sub.as_str() != state.admin_email.as_ref() {
        return StatusCode::FORBIDDEN.into_response();
    }

    let mut email = payload.email;
    email.make_ascii_lowercase();
    let email = email.trim();
    if email.is_empty()
        || email.len() > 254
        || !email.contains('@')
        || payload.password.chars().count() < 15
        || payload.password.len() > 1024
    {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let permit = match state.password_slots.clone().try_acquire_owned() {
        Ok(permit) => permit,
        Err(_) => return StatusCode::TOO_MANY_REQUESTS.into_response(),
    };

    // Hash password
    let password_hash = match tokio::task::spawn_blocking(move || {
        let _permit = permit;
        Argon2::default()
            .hash_password(payload.password.as_bytes())
            .map(|hash| hash.to_string())
    })
    .await
    {
        Ok(Ok(hash)) => hash,
        _ => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };

    // Load MongoDB collection
    let users = state.db.collection::<Document>("users");

    // Insert new account
    let result = users
        .insert_one(doc! {
            "email_normalized": email,
            "password_hash": password_hash,
        })
        .await;

    // Return result
    match result {
        Ok(_) => StatusCode::CREATED.into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

pub(crate) async fn logout(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Response {
    // Revoke the session in Redis
    if let Err(error) = session::revoke(&state.redis, &claims.jti).await {
        return error.into_response();
    }

    // Preserve production cookie security
    let secure = if state.secure_cookie { "; Secure" } else { "" };

    // Remove browser session cookie
    let cookie = format!("session=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0{secure}");

    // Redirect to login
    ([(SET_COOKIE, cookie)], Redirect::to("/auth")).into_response()
}

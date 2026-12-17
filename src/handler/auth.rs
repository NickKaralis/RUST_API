use axum::response::Html; 
use axum::Form;
use serde::Deserialize; 
// use argon2::{
    // password_hash::{PasswordHash, PasswordVerifier},
    // Argon2,
// };
use argon2::{
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
    Argon2
};

    use axum::{
    http::header::SET_COOKIE,
    response::{IntoResponse, Redirect, Response},
};
use mongodb::bson::DateTime;
use sha2::{Digest, Sha256};
use std::sync::Arc;

// Import AppState from your root crate (defined in main.rs or lib.rs)
use crate::AppState;

const login_html: &str = include_str!("../../templates/login.html");

// Declare structs for em password
#[derive(Deserialize)]
pub(crate) struct LoginPayload {
    email: String,
    password: String,

}

#[derive(Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub message: String,
}

pub(crate) async fn login_page() -> Html<&'static str> { 
    Html(login_html)
}

    // let hash = users.find_one(doc! { "username": username }).projection(doc! { "password_hash": 1, "_id": 0 }).await?.map(|u| u.password_hash);


    
pub(crate) async fn login(
    State(state): State<AppState>,
    Form(payload): Form<LoginPayload>) -> Response { 
    // setupL: 
    let argon2 = Argon2::default();
    let email = payload.email.trim().to_lowercase();
    // Check blanks: 
    if email.is_empty() || payload.password.is_empty() {
        return Html("<p>Email and password are required.</p>").into_response();}
    

    // fetch
    let users = state.db.collection::<User>("users");
    let user = match users.find_one(doc! { "email_normalized": email }).await {
        Ok(Some(user)) => user,
        Ok(None) => return Html("<p>Invalid email or password.</p>").into_response(),
        Err(_) => return Html("<p>Unable to sign in right now.</p>").into_response(),
    };
 
    // for failed query
    let parsed_hash = match PasswordHash::new(&user.password_hash) { 
        Ok(hash) => hash, 
        Err(_) => return Html("<p> Cannot get your password contact owner </p>").into_response(),};



    let allow_access = argon2.verify_password(payload.password.as_bytes(), &parsed_hash).is_ok();
    if !allow_access{ 
        return Html("<p>password dosent match</p>").into_response();
    }

    cookie = format!("session=(session_token); Path=/login; HttpOnly; SameSite=Lax; Secure");
    return ([(SET_COOKIE, cookie)], Redirect::to("/login")).into_response()

    
}
// pub(crate) async fn create_account
use axum::response::Html; 
use axum::Form;
use serde::Deserialize; 
// use argon2::{
    // password_hash::{PasswordHash, PasswordVerifier},
    // Argon2,
// };
// use axum::{
//     extract::State,
//     http::StatusCode,
//     response::IntoResponse,
//     routing::post,
//     Json, Router,
// };
// use serde::{Deserialize, Serialize};
// use std::sync::Arc;

// // Import AppState from your root crate (defined in main.rs or lib.rs)
// use crate::AppState;

const login_html: &str = include_str!("../../templates/login.html");

// Declare structs for em password
pub(crate) struct LoginPayload {
    email: String,
    password: String,
}


pub(crate) async fn login_page() -> Html<&'static str> { 
    Html(login_html)
}


pub(crate) async fn login(Form(payload): Form<LoginPayload>) -> Html<&'static str> { 
    Html(login_html)
}



// AI GENERATED EXAMPLE



// #[derive(Deserialize)]
// pub struct LoginRequest {
//     pub email: String,
//     pub password: String,
// }

// #[derive(Serialize)]
// pub struct LoginResponse {
//     pub token: String,
//     pub message: String,
// }

// /// Group all auth-related routes here
// pub fn auth_routes() -> Router<Arc<AppState>> {
//     Router::new().route("/login", post(login_handler))
//     // Add future routes here, e.g., .route("/register", post(register_handler))
// }

// async fn login_handler(
//     State(state): State<Arc<AppState>>,
//     Json(payload): Json<LoginRequest>,
// ) -> impl IntoResponse {
//     // 1. Fetch user hash from database via `state` (simulated below)
//     let stored_hash = "$argon2id$v=19$m=19456,t=2,p=1$VE0e3g7DalWHgDwou3nuRA$uC6TER156UQpk0lNQ5+jHM0l5poVjPA1he/Tyn9J4Zw";
//     let user_exists = payload.email == "user@example.com";

//     if !user_exists {
//         return (
//             StatusCode::UNAUTHORIZED,
//             Json(serde_json::json!({ "error": "Invalid email or password" })),
//         )
//             .into_response();
//     }

//     // 2. Verify password hash
//     let parsed_hash = match PasswordHash::new(stored_hash) {
//         Ok(hash) => hash,
//         Err(_) => {
//             return (
//                 StatusCode::INTERNAL_SERVER_ERROR,
//                 Json(serde_json::json!({ "error": "Internal authentication error" })),
//             )
//                 .into_response();
//         }
//     };

//     let is_valid = Argon2::default()
//         .verify_password(payload.password.as_bytes(), &parsed_hash)
//         .is_ok();

//     if !is_valid {
//         return (
//             StatusCode::UNAUTHORIZED,
//             Json(serde_json::json!({ "error": "Invalid email or password" })),
//         )
//             .into_response();
//     }

//     // 3. Generate token using `state.jwt_secret`
//     let token = format!("mock_jwt_signed_with_{}", state.jwt_secret);

//     (
//         StatusCode::OK,
//         Json(LoginResponse {
//             token,
//             message: "Login successful".to_string(),
//         }),
//     )
//         .into_response()
// }

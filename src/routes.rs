use axum::{Router, routing::get,}; 

use crate::handler::auth::{login, login_page};
use crate::handler::index::index;
use crate::handler::verification_success::verification_success;
use crate::handler::verify_email::{email_verification_page, verify_email};
// Could use tower, will investiagte

pub fn create_routes() -> Router { 
    Router::new()
        // Base
        .route("/", get(index))
        // .route("/admin_dash", get(pages::admin_dashboard).post(pages::admin_alterations))
        // .route("/contact_us", get(pages::contact_us))

        // auth
        .route("/auth", get(login_page).post(login))
        .route("/verify_email", get(email_verification_page).post(verify_email))
        .route("/verification_success", get(verification_success))

        // Payment
        // .route("/payment/{id}", get(pages::payment_page).post(pages::verify_payment))
        // .route("/payment_success/{id}", get(pages::payment_success))
        
}

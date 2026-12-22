use axum::{
    Router,
    routing::get,
    middleware::from_fn_with_state,
};

use crate::state::AppState;
use crate::handler::auth;
use crate::handler::index::home;
use crate::handler::verification_success::verification_success;
use crate::handler::verify_email::{email_verification_page, verify_email};
use crate::middleware::require_login;

// Could use tower, will investigate

pub(crate) fn create_routes(state: AppState) -> Router {

    // Public routes
    let public = Router::new()
        .route("/auth", get(auth::login_page).post(auth::login));

    // Protected routes
    let protected = Router::new()

        // Base
        .route("/", get(home))
        // .route("/admin_dash", get(pages::admin_dashboard).post(pages::admin_alterations))
        // .route("/contact_us", get(pages::contact_us))

        // Auth
        .route("/verify_email", get(email_verification_page).post(verify_email))
        .route("/verification_success", get(verification_success))
        .route("/create", get(auth::create_page).post(auth::create_account))

        // Payment
        // .route("/payment/{id}", get(pages::payment_page).post(pages::verify_payment))
        // .route("/payment_success/{id}", get(pages::payment_success))

        // Authentication middleware
        .route_layer(
            from_fn_with_state(state.clone(), require_login)
        );

    // Combine routers and attach application state
    public
        .merge(protected)
        .with_state(state)
}
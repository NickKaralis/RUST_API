use axum::http::header::CONTENT_TYPE;
use axum::{Router, middleware::from_fn_with_state, middleware::from_fn, routing::get};
use tower_http::services::ServeDir;
// Crate
use crate::handler::auth;
use crate::handler::index::home;
use crate::handler::verification_success::verification_success;
use crate::handler::verify_email::{email_verification_page, verify_email};
use crate::middleware::require_login;
use crate::middleware::require_same_origin;
use crate::middleware::security_headers;
use crate::state::AppState;
use axum::extract::DefaultBodyLimit;

// Could use tower, will investigate

pub(crate) fn create_routes(state: AppState) -> Router {
    // Public routes
    let public = Router::new()
        .route(
            "/auth",
            get(auth::login_page)
                .post(auth::login)
                .layer(DefaultBodyLimit::max(16 * 1024)),
        )
        // Static stylesheet
        .route(
            "/static/styles.css",
            get(|| async {
                (
                    [(CONTENT_TYPE, "text/css; charset=utf-8")],
                    include_str!("../static/styles.css"),
                )
            }),
        )
        // Static JavaScript
        .route(
            "/static/app.js",
            get(|| async {
                (
                    [(CONTENT_TYPE, "text/javascript; charset=utf-8")],
                    include_str!("../static/app.js"),
                )
            }),
        );

    // Protected routes
    let protected = Router::new()
        // Hosted applications
        .nest_service("/projects/wifi", ServeDir::new("static/projects/wifi"), )
// SVM dashboard
        .nest_service("/projects/svm",ServeDir::new("static/projects/svm"),)

        // SVM evaluation controls
        .route("/api/svm/control",get(crate::handler::svm::control),)
        .route("/api/svm/run",axum::routing::post(crate::handler::svm::run),)
        
        // Base
        .route("/", get(home))
        // .route("/admin_dash", get(pages::admin_dashboard).post(pages::admin_alterations))
        // .route("/contact_us", get(pages::contact_us))
        // Auth
        .route(
            "/verify_email",
            get(email_verification_page).post(verify_email),
        )
        .route("/verification_success", get(verification_success))
        .route(
            "/create",
            get(auth::create_page)
                .post(auth::create_account)
                .layer(DefaultBodyLimit::max(16 * 1024)),
        )
        .route("/logout", axum::routing::post(auth::logout))
        // Payment
        // .route("/payment/{id}", get(pages::payment_page).post(pages::verify_payment))
        // .route("/payment_success/{id}", get(pages::payment_success))
        // Authentication middleware
        .route_layer(from_fn_with_state(state.clone(), require_login));

        // PROJECTS: 


    // Combine routers and attach application state

    public
    .merge(protected)
    .layer(from_fn_with_state(
        state.clone(),
        require_same_origin,
    ))
    .layer(from_fn(security_headers))
    .with_state(state)
}

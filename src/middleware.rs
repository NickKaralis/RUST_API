use axum::{
    extract::{Request, State},
    http::{HeaderValue, Method, StatusCode, header::CACHE_CONTROL, header::ORIGIN},
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};

use crate::error::AppError;
use crate::session;
use crate::state::AppState;
use axum_extra::extract::cookie::CookieJar;

pub(crate) async fn require_login(
    State(state): State<AppState>,
    jar: CookieJar,
    mut request: Request,
    next: Next,
) -> Response {
    // Retrieve and validate the JWT
    let claims = jar
        .get("session")
        .and_then(|cookie| state.jwt.validate(cookie.value()).ok());

    // Reject unauthenticated requests
    let claims = match claims {
        Some(claims) => claims,

        None => {
            if request.method() == Method::GET || request.method() == Method::HEAD {
                return Redirect::to("/auth").into_response();
            }

            return StatusCode::UNAUTHORIZED.into_response();
        }
    };

    match session::is_active(&state.redis, &claims.jti).await {
        Ok(true) => {}
        Ok(false) => {
            if request.method() == Method::GET || request.method() == Method::HEAD {
                return Redirect::to("/auth").into_response();
            }
            return AppError::Unauthorized.into_response();
        }
        Err(error) => return error.into_response(),
    }
    // Attach the authenticated identity
    request.extensions_mut().insert(claims);

    // Continue to the protected handler
    let mut response = next.run(request).await;

    // Prevent caching of protected content
    response
        .headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));

    response
}

pub(crate) async fn require_same_origin(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    let method = request.method();

    // Allow read-only requests
    if method == Method::GET || method == Method::HEAD || method == Method::OPTIONS {
        return next.run(request).await;
    }

    // Extract the request's origin
    let origin = request
        .headers()
        .get(ORIGIN)
        .and_then(|value| value.to_str().ok());

    // Reject requests from untrusted origins
    if origin != Some(state.origin.as_str()) {
        return AppError::Forbidden.into_response();
    }

    // Continue processing the request
    next.run(request).await
}

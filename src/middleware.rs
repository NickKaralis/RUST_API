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

    next.run(request).await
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

pub(crate) async fn security_headers(
    request: Request,
    next: Next,
) -> Response {
    let is_static = matches!(
        request.uri().path(),
        "/static/styles.css" | "/static/app.js"
    );

    // Allow projects:
    let is_wifi = matches!(
        request.uri().path(),
        "/projects/wifi"
            | "/projects/wifi/"
            | "/projects/wifi/index.html"
    );

    let mut response = next.run(request).await;

    let headers = response.headers_mut();

    headers.insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );

    headers.insert(
        "x-frame-options",
        HeaderValue::from_static("DENY"),
    );

    headers.insert(
        "referrer-policy",
        HeaderValue::from_static("same-origin"),
    );

    headers.insert(
        "permissions-policy",
        HeaderValue::from_static(
            "camera=(), microphone=(), geolocation=()"
        ),
    );

    // Apply project-specific Content Security Policy
    let csp = if is_wifi {
        "default-src 'self'; \
         script-src 'self'; \
         style-src 'self' 'sha256-cmgwZQg3NLJDQfFCaGMRH6mwllvCfUHbQVTXQsAWHlo='; \
         object-src 'none'; \
         frame-ancestors 'none'; \
         base-uri 'none'; \
         form-action 'self'"
    } else {
        "default-src 'self'; \
         script-src 'self'; \
         style-src 'self'; \
         object-src 'none'; \
         frame-ancestors 'none'; \
         base-uri 'none'; \
         form-action 'self'"
    };

    headers.insert(
        "content-security-policy",
        HeaderValue::from_static(csp),
    );

    if !is_static {
        headers.insert(
            CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        );
    }

    response
}
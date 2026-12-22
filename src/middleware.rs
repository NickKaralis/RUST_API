use axum::{
    extract::{Request, State},
    http::{Method, StatusCode, HeaderValue, header::CACHE_CONTROL},
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};

use axum_extra::extract::cookie::CookieJar;

use crate::state::AppState;

pub(crate) async fn require_login(
    State(state): State<AppState>,
    jar: CookieJar,
    mut request: Request,
    next: Next,
) -> Response {

    // Retrieve and validate the JWT
    let claims = jar.get("session")
        .and_then(|cookie| {
            state.jwt.validate(cookie.value()).ok()
        });

    // Reject unauthenticated requests
    let claims = match claims {
        Some(claims) => claims,

        None => {
            if request.method() == Method::GET
                || request.method() == Method::HEAD
            {
                return Redirect::to("/auth").into_response();
            }

            return StatusCode::UNAUTHORIZED.into_response();
        }
    };

    // Attach the authenticated identity
    request.extensions_mut().insert(claims);

    // Continue to the protected handler
    let mut response = next.run(request).await;

    // Prevent caching of protected content
    response.headers_mut().insert(
        CACHE_CONTROL,
        HeaderValue::from_static("no-store"),
    );

    response
}
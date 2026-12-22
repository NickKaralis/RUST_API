// DUMMY: 
use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};

pub(crate) enum AppError {
    BadRequest,
    Unauthorized,
    Forbidden,
    NotFound,
    Conflict,
    TooManyRequests,
    ServiceUnavailable,
    InternalServerError,
}

impl IntoResponse for AppError {

    fn into_response(self) -> Response {

        let (status, message) = match self {

            Self::BadRequest =>
                (StatusCode::BAD_REQUEST, "Invalid request"),

            Self::Unauthorized =>
                (StatusCode::UNAUTHORIZED, "Authentication failed"),

            Self::Forbidden =>
                (StatusCode::FORBIDDEN, "Access denied"),

            Self::NotFound =>
                (StatusCode::NOT_FOUND, "Resource not found"),

            Self::Conflict =>
                (StatusCode::CONFLICT, "Resource already exists"),

            Self::TooManyRequests =>
                (StatusCode::TOO_MANY_REQUESTS, "Too many requests"),

            Self::ServiceUnavailable =>
                (StatusCode::SERVICE_UNAVAILABLE, "Service unavailable"),

            Self::InternalServerError =>
                (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"),
        };

        (status, message).into_response()
    }
}
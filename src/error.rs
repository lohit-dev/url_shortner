use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use tracing::warn;

#[derive(Debug)]
pub enum AppError {
    InvalidUrl(&'static str),
    NotFound(&'static str),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, user_message, internal_message) = match &self {
            AppError::InvalidUrl(msg) => {
                (StatusCode::BAD_REQUEST, "Invalid request", *msg)
            }
            AppError::NotFound(msg) => {
                (StatusCode::NOT_FOUND, "Not found", *msg)
            }
        };
        warn!(error = internal_message, "request failed");
        let body = Json(serde_json::json!({ "error": user_message }));
        (status, body).into_response()
    }
}

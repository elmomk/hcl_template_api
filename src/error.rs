use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

#[derive(Debug)]
pub enum AppError {
    Config(String),
    Git(String),
    GitLab(String),
    HclGeneration(String),
    Validation(String),
}

// Map errors to HTTP Status Codes
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            AppError::Config(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
            AppError::Git(msg) => (StatusCode::INTERNAL_SERVER_ERROR, format!("Git Error: {}", msg)),
            AppError::GitLab(msg) => (StatusCode::BAD_GATEWAY, format!("GitLab Error: {}", msg)),
            AppError::HclGeneration(msg) => (StatusCode::INTERNAL_SERVER_ERROR, format!("HCL Gen Error: {}", msg)),
            AppError::Validation(msg) => (StatusCode::BAD_REQUEST, msg),
        };

        let body = Json(json!({
            "error": error_message
        }));

        (status, body).into_response()
    }
}

// Helper to convert anyhow or std errors easily
impl<E> From<E> for AppError
where
    E: Into<anyhow::Error>,
    String: From<E>,
{
    fn from(err: E) -> Self {
        AppError::Git(err.into().to_string())
    }
}

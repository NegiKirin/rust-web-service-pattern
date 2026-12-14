use crate::domain::errors::AppError;
use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;

#[derive(Serialize, utoipa::ToSchema)]
pub(crate) struct ErrorEnvelope {
    error: ErrorDetails,
}

#[derive(Serialize, utoipa::ToSchema)]
struct ErrorDetails {
    code: &'static str,
    message: String,
    #[schema(format = DateTime)]
    timestamp: String,
}

pub(crate) type HttpResult<T> = Result<T, HttpError>;

pub(crate) struct HttpError(AppError);

impl From<AppError> for HttpError {
    fn from(error: AppError) -> Self {
        Self(error)
    }
}

impl IntoResponse for HttpError {
    fn into_response(self) -> Response {
        let error = self.0;
        let (status, message, code) = match &error {
            AppError::UserNotFound(_) => {
                (StatusCode::NOT_FOUND, error.to_string(), "USER_NOT_FOUND")
            }
            AppError::UserAlreadyExists => (
                StatusCode::CONFLICT,
                "User already exists".to_string(),
                "USER_ALREADY_EXISTS",
            ),
            AppError::InvalidInput(_) => {
                (StatusCode::BAD_REQUEST, error.to_string(), "INVALID_INPUT")
            }
            AppError::Database(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Database operation failed".to_string(),
                "DATABASE_ERROR",
            ),
            AppError::Internal(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal server error occurred".to_string(),
                "INTERNAL_ERROR",
            ),
            AppError::Config(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Configuration error".to_string(),
                "CONFIG_ERROR",
            ),
        };

        let body = Json(ErrorEnvelope {
            error: ErrorDetails {
                code,
                message,
                timestamp: chrono::Utc::now().to_rfc3339(),
            },
        });
        (status, body).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use http_body_util::BodyExt;
    use serde_json::json;

    #[tokio::test]
    async fn preserves_application_error_status_and_envelope() {
        let id = uuid::Uuid::nil();
        let cases = [
            (
                AppError::UserNotFound(id),
                StatusCode::NOT_FOUND,
                "USER_NOT_FOUND",
                format!("User with id {id} not found"),
            ),
            (
                AppError::UserAlreadyExists,
                StatusCode::CONFLICT,
                "USER_ALREADY_EXISTS",
                "User already exists".into(),
            ),
            (
                AppError::InvalidInput("invalid".into()),
                StatusCode::BAD_REQUEST,
                "INVALID_INPUT",
                "Invalid input: invalid".into(),
            ),
            (
                AppError::Database("private".into()),
                StatusCode::INTERNAL_SERVER_ERROR,
                "DATABASE_ERROR",
                "Database operation failed".into(),
            ),
            (
                AppError::Internal("private".into()),
                StatusCode::INTERNAL_SERVER_ERROR,
                "INTERNAL_ERROR",
                "Internal server error occurred".into(),
            ),
            (
                AppError::Config("private".into()),
                StatusCode::INTERNAL_SERVER_ERROR,
                "CONFIG_ERROR",
                "Configuration error".into(),
            ),
        ];
        for (error, status, code, message) in cases {
            let response = HttpError::from(error).into_response();
            assert_eq!(response.status(), status);
            assert_eq!(
                response.headers()[axum::http::header::CONTENT_TYPE],
                "application/json"
            );
            let bytes = response.into_body().collect().await.unwrap().to_bytes();
            let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
            let timestamp = value["error"]["timestamp"].as_str().unwrap();
            chrono::DateTime::parse_from_rfc3339(timestamp).unwrap();
            assert_eq!(
                value,
                json!({"error": {"code": code, "message": message, "timestamp": timestamp}})
            );
        }
    }
}

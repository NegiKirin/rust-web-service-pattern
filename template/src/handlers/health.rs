use crate::domain::responses::{ApiResponse, HealthResponse};
use crate::infrastructure::ReadinessProbe;
use axum::{extract::State, http::StatusCode, response::Json};

pub(crate) async fn ready(State(state): State<ReadinessProbe>) -> StatusCode {
    if state.is_ready().await {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    }
}

pub async fn health_check() -> Json<ApiResponse<HealthResponse>> {
    Json(ApiResponse::new(HealthResponse::healthy()))
}

pub async fn root() -> &'static str {
    "🦀 Welcome to the Axum Enterprise Server! Try /api/v1/health for health check."
}

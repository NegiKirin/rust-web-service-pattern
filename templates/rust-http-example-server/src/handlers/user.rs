use super::error::{ErrorEnvelope, HttpResult};
use crate::domain::{
    requests::{CreateUserRequest, ListUsersQuery, UpdateUserRequest},
    responses::{ApiResponse, UserProfileResponse, UserResponse, UsersListResponse},
};
use crate::AppState;
use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode},
    response::{IntoResponse, Json},
};
use uuid::Uuid;

#[utoipa::path(
    get, path = "/api/v1/users", tag = "Users",
    params(
        ("limit" = Option<usize>, Query, minimum = 1, maximum = 100, description = "Page size; defaults to 10"),
        ("offset" = Option<usize>, Query, minimum = 0, description = "Records to skip; defaults to 0")
    ),
    responses(
        (status = 200, description = "Page of users", body = ApiResponse<UsersListResponse>),
        (status = 400, description = "Invalid pagination", content(
            (ErrorEnvelope = "application/json"), (String = "text/plain")
        )),
        (status = 500, description = "Internal error", body = ErrorEnvelope)
    )
)]
pub async fn list_users(
    Query(query): Query<ListUsersQuery>,
    State(service): State<AppState>,
) -> HttpResult<Json<ApiResponse<UsersListResponse>>> {
    let response = service.list_users(query).await?;
    Ok(Json(ApiResponse::new(response)))
}

#[utoipa::path(
    post, path = "/api/v1/users", tag = "Users", request_body = CreateUserRequest,
    responses(
        (status = 201, description = "User created", body = ApiResponse<UserResponse>,
            headers(("Location" = String, description = "Relative URL of the created user"))),
        (status = 400, description = "Invalid input or malformed JSON", content(
            (ErrorEnvelope = "application/json"), (String = "text/plain")
        )),
        (status = 409, description = "User already exists", body = ErrorEnvelope),
        (status = 413, description = "Body too large", body = String, content_type = "text/plain"),
        (status = 415, description = "Expected JSON", body = String, content_type = "text/plain"),
        (status = 422, description = "Invalid JSON fields", body = String, content_type = "text/plain"),
        (status = 500, description = "Internal error", body = ErrorEnvelope)
    )
)]
pub async fn create_user(
    State(service): State<AppState>,
    Json(payload): Json<CreateUserRequest>,
) -> HttpResult<impl IntoResponse> {
    let response = service.create_user(payload).await?;
    let location = format!("/api/v1/users/{}", response.id);
    Ok((
        StatusCode::CREATED,
        [(header::LOCATION, location)],
        Json(ApiResponse::new(response)),
    ))
}

#[utoipa::path(
    get, path = "/api/v1/users/{id}", tag = "Users",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, description = "User found", body = ApiResponse<UserResponse>),
        (status = 400, description = "Invalid UUID", body = String, content_type = "text/plain"),
        (status = 404, description = "User not found", body = ErrorEnvelope),
        (status = 500, description = "Internal error", body = ErrorEnvelope)
    )
)]
pub async fn get_user(
    Path(id): Path<Uuid>,
    State(service): State<AppState>,
) -> HttpResult<Json<ApiResponse<UserResponse>>> {
    let response = service.get_user(id).await?;
    Ok(Json(ApiResponse::new(response)))
}

#[utoipa::path(
    put, path = "/api/v1/users/{id}", tag = "Users",
    params(("id" = Uuid, Path)), request_body = UpdateUserRequest,
    description = "Supply at least one non-null field to update.",
    responses(
        (status = 200, description = "User updated", body = ApiResponse<UserResponse>),
        (status = 400, description = "Invalid input, UUID, or malformed JSON", content(
            (ErrorEnvelope = "application/json"), (String = "text/plain")
        )),
        (status = 404, description = "User not found", body = ErrorEnvelope),
        (status = 409, description = "User already exists", body = ErrorEnvelope),
        (status = 413, description = "Body too large", body = String, content_type = "text/plain"),
        (status = 415, description = "Expected JSON", body = String, content_type = "text/plain"),
        (status = 422, description = "Invalid JSON fields", body = String, content_type = "text/plain"),
        (status = 500, description = "Internal error", body = ErrorEnvelope)
    )
)]
pub async fn update_user(
    Path(id): Path<Uuid>,
    State(service): State<AppState>,
    Json(payload): Json<UpdateUserRequest>,
) -> HttpResult<Json<ApiResponse<UserResponse>>> {
    let response = service.update_user(id, payload).await?;
    Ok(Json(ApiResponse::new(response)))
}

#[utoipa::path(
    delete, path = "/api/v1/users/{id}", tag = "Users",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "User deleted"),
        (status = 400, description = "Invalid UUID", body = String, content_type = "text/plain"),
        (status = 404, description = "User not found", body = ErrorEnvelope),
        (status = 500, description = "Internal error", body = ErrorEnvelope)
    )
)]
pub async fn delete_user(
    Path(id): Path<Uuid>,
    State(service): State<AppState>,
) -> HttpResult<StatusCode> {
    service.delete_user(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get, path = "/api/v1/users/{id}/profile", tag = "Users",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, description = "User profile", body = ApiResponse<UserProfileResponse>),
        (status = 400, description = "Invalid UUID", body = String, content_type = "text/plain"),
        (status = 404, description = "User not found", body = ErrorEnvelope),
        (status = 500, description = "Internal error", body = ErrorEnvelope)
    )
)]
pub async fn get_user_profile(
    Path(id): Path<Uuid>,
    State(service): State<AppState>,
) -> HttpResult<Json<ApiResponse<UserProfileResponse>>> {
    let response = service.get_user_profile(id).await?;
    Ok(Json(ApiResponse::new(response)))
}

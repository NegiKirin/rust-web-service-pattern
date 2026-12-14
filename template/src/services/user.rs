use crate::domain::{
    errors::{AppError, AppResult},
    requests::{CreateUserRequest, ListUsersQuery, UpdateUserRequest},
    responses::{UserProfileResponse, UserResponse, UsersListResponse},
};
use crate::repositories::user::UserRepository;
use std::sync::Arc;
use uuid::Uuid;

#[derive(Debug)]
pub struct UserService {
    repository: Arc<UserRepository>,
}

impl UserService {
    pub fn new(repository: Arc<UserRepository>) -> Self {
        Self { repository }
    }

    pub async fn create_user(&self, request: CreateUserRequest) -> AppResult<UserResponse> {
        request.validate().map_err(AppError::InvalidInput)?;
        let user = self
            .repository
            .create(
                Uuid::new_v4(),
                request.name.trim().to_owned(),
                request.email.trim().to_lowercase(),
                request.age,
            )
            .await?;
        tracing::info!(user_id = %user.id, "User created successfully");
        Ok(user.into())
    }

    pub async fn get_user(&self, id: Uuid) -> AppResult<UserResponse> {
        Ok(self.repository.find_by_id(id).await?.into())
    }

    pub async fn get_user_profile(&self, id: Uuid) -> AppResult<UserProfileResponse> {
        Ok(self.repository.find_by_id(id).await?.into())
    }

    pub async fn list_users(&self, query: ListUsersQuery) -> AppResult<UsersListResponse> {
        query.validate().map_err(AppError::InvalidInput)?;
        let offset = query.get_offset();
        let limit = query.get_limit();
        let (users, total) = self.repository.list(limit, offset).await?;
        Ok(UsersListResponse {
            users: users.into_iter().map(UserResponse::from).collect(),
            total,
            limit,
            offset,
        })
    }

    pub async fn update_user(
        &self,
        id: Uuid,
        request: UpdateUserRequest,
    ) -> AppResult<UserResponse> {
        request.validate().map_err(AppError::InvalidInput)?;
        if !request.has_updates() {
            return Err(AppError::InvalidInput("No updates provided".to_owned()));
        }
        let updated = self
            .repository
            .update(
                id,
                request.name.map(|name| name.trim().to_owned()),
                request.email.map(|email| email.trim().to_lowercase()),
                request.age,
            )
            .await?;
        tracing::info!(user_id = %id, "User updated successfully");
        Ok(updated.into())
    }

    pub async fn delete_user(&self, id: Uuid) -> AppResult<()> {
        self.repository.delete(id).await?;
        tracing::info!(user_id = %id, "User deleted successfully");
        Ok(())
    }
}

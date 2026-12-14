use crate::domain::{
    entities::User,
    errors::{AppError, AppResult},
};
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(sqlx::FromRow)]
struct UserRow {
    id: Uuid,
    name: String,
    email: String,
    age: i32,
    created_at: DateTime<Utc>,
}

impl TryFrom<UserRow> for User {
    type Error = AppError;

    fn try_from(row: UserRow) -> AppResult<Self> {
        Ok(Self {
            id: row.id,
            name: row.name,
            email: row.email,
            age: u32::try_from(row.age)
                .map_err(|_| AppError::Database("Invalid stored age".into()))?,
            created_at: row.created_at,
        })
    }
}

#[derive(Debug)]
pub struct UserRepository {
    pool: PgPool,
}

impl UserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, id: Uuid, name: String, email: String, age: u32) -> AppResult<User> {
        sqlx::query_as::<_, UserRow>(
            "INSERT INTO users (id, name, email, age) VALUES ($1, $2, $3, $4)
             RETURNING id, name, email, age, created_at",
        )
        .bind(id)
        .bind(name)
        .bind(email)
        .bind(db_age(age)?)
        .fetch_one(&self.pool)
        .await
        .map_err(map_db_error)?
        .try_into()
    }

    pub async fn find_by_id(&self, id: Uuid) -> AppResult<User> {
        sqlx::query_as::<_, UserRow>(
            "SELECT id, name, email, age, created_at FROM users WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_db_error)?
        .ok_or(AppError::UserNotFound(id))?
        .try_into()
    }

    pub async fn list(&self, limit: usize, offset: usize) -> AppResult<(Vec<User>, usize)> {
        let mut tx = self.pool.begin().await.map_err(map_db_error)?;
        sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ READ ONLY")
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
            .fetch_one(&mut *tx)
            .await
            .map_err(map_db_error)?;
        let rows = if let Ok(offset) = i64::try_from(offset) {
            sqlx::query_as::<_, UserRow>(
                "SELECT id, name, email, age, created_at FROM users ORDER BY name, id LIMIT $1 OFFSET $2",
            )
            .bind(i64::try_from(limit).map_err(|_| AppError::InvalidInput("Invalid limit".into()))?)
            .bind(offset)
            .fetch_all(&mut *tx).await.map_err(map_db_error)?
        } else {
            Vec::new()
        };
        tx.commit().await.map_err(map_db_error)?;
        let users = rows
            .into_iter()
            .map(User::try_from)
            .collect::<AppResult<_>>()?;
        let total =
            usize::try_from(total).map_err(|_| AppError::Database("Invalid row count".into()))?;
        Ok((users, total))
    }

    pub async fn update(
        &self,
        id: Uuid,
        name: Option<String>,
        email: Option<String>,
        age: Option<u32>,
    ) -> AppResult<User> {
        sqlx::query_as::<_, UserRow>(
            "UPDATE users SET name = COALESCE($2, name), email = COALESCE($3, email),
                age = COALESCE($4, age) WHERE id = $1 RETURNING id, name, email, age, created_at",
        )
        .bind(id)
        .bind(name)
        .bind(email)
        .bind(age.map(db_age).transpose()?)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_db_error)?
        .ok_or(AppError::UserNotFound(id))?
        .try_into()
    }

    pub async fn delete(&self, id: Uuid) -> AppResult<()> {
        let result = sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            return Err(AppError::UserNotFound(id));
        }
        Ok(())
    }
}

fn db_age(age: u32) -> AppResult<i32> {
    i32::try_from(age).map_err(|_| AppError::InvalidInput("Invalid age".into()))
}

fn map_db_error(error: sqlx::Error) -> AppError {
    if let Some(db) = error.as_database_error() {
        if db.is_unique_violation() && db.constraint() == Some("users_email_key") {
            return AppError::UserAlreadyExists;
        }
        tracing::error!(sqlstate = ?db.code(), "Database statement failed");
    } else {
        tracing::error!("Database operation failed outside statement execution");
    }
    AppError::Database("Query failed".into())
}

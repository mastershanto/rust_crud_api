use async_trait::async_trait;
use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::{models::User, repositories::UserRepository};
use crate::error::{AppError, Result};

pub struct PostgresUserRepository {
    pool: PgPool,
}

impl PostgresUserRepository {
    pub fn new(pool: PgPool) -> Self {
        PostgresUserRepository { pool }
    }
}

#[async_trait]
impl UserRepository for PostgresUserRepository {
    async fn create(&self, user: &User) -> Result<User> {
        sqlx::query_as::<_, User>(
            "INSERT INTO users (id, name, email, age, created_at, updated_at) 
             VALUES ($1, $2, $3, $4, $5, $6) 
             RETURNING *",
        )
        .bind(user.id)
        .bind(&user.name)
        .bind(&user.email)
        .bind(user.age)
        .bind(user.created_at)
        .bind(user.updated_at)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| {
            tracing::error!("Database error creating user: {}", e);
            AppError::DatabaseError(e.to_string())
        })
    }

    async fn get_by_id(&self, id: Uuid) -> Result<User> {
        sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| {
                tracing::error!("Database error fetching user: {}", e);
                AppError::DatabaseError(e.to_string())
            })?
            .ok_or(AppError::NotFound)
    }

    async fn get_by_email(&self, email: &str) -> Result<User> {
        sqlx::query_as::<_, User>("SELECT * FROM users WHERE email = $1")
            .bind(email)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| {
                tracing::error!("Database error fetching user by email: {}", e);
                AppError::DatabaseError(e.to_string())
            })?
            .ok_or(AppError::NotFound)
    }

    async fn list(&self, limit: i32, offset: i32) -> Result<(Vec<User>, i64)> {
        let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
            .fetch_one(&self.pool)
            .await
            .map_err(|e| {
                tracing::error!("Database error counting users: {}", e);
                AppError::DatabaseError(e.to_string())
            })?;

        let users = sqlx::query_as::<_, User>(
            "SELECT * FROM users ORDER BY created_at DESC LIMIT $1 OFFSET $2",
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| {
            tracing::error!("Database error listing users: {}", e);
            AppError::DatabaseError(e.to_string())
        })?;

        Ok((users, total))
    }

    async fn update(&self, id: Uuid, user: &User) -> Result<User> {
        sqlx::query_as::<_, User>(
            "UPDATE users SET name = $1, email = $2, age = $3, updated_at = $4 
             WHERE id = $5 
             RETURNING *",
        )
        .bind(&user.name)
        .bind(&user.email)
        .bind(user.age)
        .bind(Utc::now())
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| {
            tracing::error!("Database error updating user: {}", e);
            AppError::DatabaseError(e.to_string())
        })
    }

    async fn delete(&self, id: Uuid) -> Result<()> {
        sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| {
                tracing::error!("Database error deleting user: {}", e);
                AppError::DatabaseError(e.to_string())
            })?;

        Ok(())
    }
}

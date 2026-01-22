use chrono::Utc;
use uuid::Uuid;

use crate::domain::{models::User, repositories::UserRepository};
use crate::error::{AppError, Result};

pub struct UserService {
    repository: std::sync::Arc<dyn UserRepository>,
}

impl UserService {
    pub fn new(repository: std::sync::Arc<dyn UserRepository>) -> Self {
        UserService { repository }
    }

    pub async fn create_user(&self, name: String, email: String, age: Option<i32>) -> Result<User> {
        // Validation
        if name.is_empty() {
            return Err(AppError::ValidationError("Name cannot be empty".to_string()));
        }

        if email.is_empty() || !email.contains('@') {
            return Err(AppError::ValidationError("Invalid email format".to_string()));
        }

        if let Some(age_val) = age {
            if age_val < 0 || age_val > 150 {
                return Err(AppError::ValidationError("Age must be between 0 and 150".to_string()));
            }
        }

        // Check if email already exists
        if let Ok(_) = self.repository.get_by_email(&email).await {
            return Err(AppError::Conflict);
        }

        let user = User::new(name, email, age);
        self.repository.create(&user).await
    }

    pub async fn get_user(&self, id: Uuid) -> Result<User> {
        self.repository.get_by_id(id).await
    }

    pub async fn list_users(&self, limit: i32, offset: i32) -> Result<(Vec<User>, i64)> {
        let limit = limit.min(100).max(1); // Limit between 1 and 100
        let offset = offset.max(0);

        self.repository.list(limit, offset).await
    }

    pub async fn update_user(
        &self,
        id: Uuid,
        name: Option<String>,
        email: Option<String>,
        age: Option<i32>,
    ) -> Result<User> {
        let mut user = self.repository.get_by_id(id).await?;

        if let Some(new_name) = name {
            if new_name.is_empty() {
                return Err(AppError::ValidationError("Name cannot be empty".to_string()));
            }
            user.name = new_name;
        }

        if let Some(new_email) = email {
            if new_email.is_empty() || !new_email.contains('@') {
                return Err(AppError::ValidationError("Invalid email format".to_string()));
            }

            // Check if new email is already taken
            if let Ok(existing_user) = self.repository.get_by_email(&new_email).await {
                if existing_user.id != id {
                    return Err(AppError::Conflict);
                }
            }

            user.email = new_email;
        }

        if let Some(new_age) = age {
            if new_age < 0 || new_age > 150 {
                return Err(AppError::ValidationError("Age must be between 0 and 150".to_string()));
            }
            user.age = Some(new_age);
        }

        user.updated_at = Utc::now();
        self.repository.update(id, &user).await
    }

    pub async fn delete_user(&self, id: Uuid) -> Result<()> {
        // Verify user exists before deleting
        self.repository.get_by_id(id).await?;
        self.repository.delete(id).await
    }
}

use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::models::User;
use crate::error::Result;

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn create(&self, user: &User) -> Result<User>;
    async fn get_by_id(&self, id: Uuid) -> Result<User>;
    async fn get_by_email(&self, email: &str) -> Result<User>;
    async fn list(&self, limit: i32, offset: i32) -> Result<(Vec<User>, i64)>;
    async fn update(&self, id: Uuid, user: &User) -> Result<User>;
    async fn delete(&self, id: Uuid) -> Result<()>;
}

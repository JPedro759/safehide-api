use async_trait::async_trait;
use uuid::Uuid;
use crate::domain::models::user::User;
use crate::domain::repositories::repository_error::RepositoryError;
use crate::domain::types::email::Email;

/// `Send + Sync` permite guardar o repositório em `Arc<dyn UserRepository>`
/// e compartilhá-lo entre requisições.
#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn insert(&self, user: &User) -> Result<(), RepositoryError>;
    async fn update(&self, user: &User) -> Result<(), RepositoryError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, RepositoryError>;
    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, RepositoryError>;
    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError>;
}

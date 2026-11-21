use crate::domain::types::email::Email;
use crate::domain::types::name::Name;
use crate::domain::types::user_status::UserStatus;
use chrono::{DateTime, Utc};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct User {
    id: Uuid,
    name: Name,
    email: Email,
    password_hash: String,
    status: UserStatus,
    failed_login_attempts: u32,
    locked_until: Option<DateTime<Utc>>,
    last_login_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct UserParts {
    pub id: Uuid,
    pub name: Name,
    pub email: Email,
    pub password_hash: String,
    pub status: UserStatus,
    pub failed_login_attempts: u32,
    pub locked_until: Option<DateTime<Utc>>,
    pub last_login_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Error)]
enum UserError {
    #[error("User not found")]
    NotFound,

    #[error("Invalid email or password")]
    InvalidCredentials,

    #[error("This account has been locked")]
    UserLocked,

    #[error("This account has been disabled")]
    UserDisabled,

    #[error("You are not authorized to perform this action")]
    Unauthorized,

    #[error("Database error: {0}")]
    DatabaseError(String),
}

impl User {
    pub fn register(name: Name, email: Email, password_hash: String, now: DateTime<Utc>) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            email,
            password_hash,
            status: UserStatus::Active,
            failed_login_attempts: 0,
            locked_until: None,
            last_login_at: None,
            created_at: now,
            updated_at: now,
        }
    }
    /// Reconstrói um usuário que já existe (reidratação).
    ///
    /// - Não gera `id` nem timestamps: usa os que vieram do banco.
    /// - Não revalida nada: os value objects já são válidos por construção.
    /// - Não é um evento de negócio. Quem cria usuário novo é `register`.
    ///
    /// Deve ser chamado apenas pelo repositório (camada de infraestrutura).
    pub fn from_parts(parts: UserParts) -> Self {
        Self {
            id: parts.id,
            name: parts.name,
            email: parts.email,
            password_hash: parts.password_hash,
            status: parts.status,
            failed_login_attempts: parts.failed_login_attempts,
            locked_until: parts.locked_until,
            last_login_at: parts.last_login_at,
            created_at: parts.created_at,
            updated_at: parts.updated_at,
        }
    }

    // Regra de negócio: 3 erros bloqueiam a conta.
    fn record_login_failure(&mut self) {
        self.failed_login_attempts += 1;
        if self.failed_login_attempts >= 3 {
            self.status = UserStatus::Locked;
        }
    }

    // Getters: os campos são privados para que só os métodos do User
    // (lock, disable, record_login_*...) possam alterar o estado.
    pub fn id(&self) -> Uuid { self.id }
    pub fn name(&self) -> &Name { &self.name }
    pub fn email(&self) -> &Email { &self.email }
    pub fn password_hash(&self) -> &str { &self.password_hash }
    pub fn status(&self) -> UserStatus { self.status }
    pub fn failed_login_attempts(&self) -> u32 { self.failed_login_attempts }
    pub fn locked_until(&self) -> Option<DateTime<Utc>> { self.locked_until }
    pub fn last_login_at(&self) -> Option<DateTime<Utc>> { self.last_login_at }
    pub fn created_at(&self) -> DateTime<Utc> { self.created_at }
    pub fn updated_at(&self) -> DateTime<Utc> { self.updated_at }
}
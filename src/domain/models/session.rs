use std::fmt;
use chrono::{DateTime, Utc};
use thiserror::Error;
use uuid::Uuid;
use crate::domain::models::user::User;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SessionError {
    #[error("The refresh token hash cannot be empty")]
    EmptyRefreshTokenHash,

    #[error("The session must expire at some point in the future")]
    ExpiresInThePast,
}

/// Um login de um usuário num dispositivo.
///
/// Existe para poder encerrar um aparelho específico (`revoke`) sem
/// derrubar os outros.
#[derive(Clone)]
pub struct Session {
    id: Uuid,
    user_id: Uuid,
    device_id: Uuid,
    /// Hash do refresh token. O token em si nunca é guardado.
    refresh_token_hash: String,
    created_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
    revoked_at: Option<DateTime<Utc>>,
}

/// Dados crus de uma sessão que JÁ EXISTE, como vêm do banco.
pub struct SessionParts {
    pub id: Uuid,
    pub user_id: Uuid,
    pub device_id: Uuid,
    pub refresh_token_hash: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
}

impl Session {
    /// Cria uma sessão NOVA.
    ///
    /// Gera o `id` e nasce não revogada. A regra `expires_at > created_at`
    /// é a mesma do `CHECK` da tabela `sessions`.
    pub fn start(
        user_id: Uuid,
        device_id: Uuid,
        refresh_token_hash: String,
        expires_at: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<Self, SessionError> {
        if refresh_token_hash.trim().is_empty() {
            return Err(SessionError::EmptyRefreshTokenHash);
        }
        if expires_at <= now {
            return Err(SessionError::ExpiresInThePast);
        }

        Ok(
            Self {
                id: Uuid::new_v4(),
                user_id,
                device_id,
                refresh_token_hash,
                created_at: now,
                expires_at,
                revoked_at: None
            }
        )
    }

    /// Reconstrói uma sessão que já existe (usado só pelo repositório).
    /// Não gera nada e não revalida.
    pub fn from_parts(parts: SessionParts) -> Self {
        Self {
            id: parts.id,
            user_id: parts.user_id,
            device_id: parts.device_id,
            refresh_token_hash: parts.refresh_token_hash,
            created_at: parts.created_at,
            expires_at: parts.expires_at,
            revoked_at: parts.revoked_at,
        }
    }

    /// Encerra a sessão (logout, troca de senha, suspeita de roubo).
    ///
    /// É idempotente: revogar uma sessão já revogada não faz nada e
    /// preserva o `revoked_at` original, que importa para auditoria.
    pub fn revoke(&mut self, now: DateTime<Utc>) {
        if self.revoked_at.is_none() {
            self.revoked_at = Some(now);
        }
    }

    /// A sessão ainda vale? Não pode estar revogada nem expirada.
    pub fn is_active(&self, now: DateTime<Utc>) -> bool {
        self.revoked_at.is_none() && now < self.expires_at
    }

    /// Esta sessão pertence a este usuário?
    pub fn belongs_to(&self, user: &User) -> bool {
        self.user_id == user.id()
    }

    // Getters
    pub fn id(&self) -> Uuid { self.id }
    pub fn user_id(&self) -> Uuid { self.user_id }
    pub fn device_id(&self) -> Uuid { self.device_id }
    pub fn refresh_token_hash(&self) -> &str { &self.refresh_token_hash }
    pub fn created_at(&self) -> DateTime<Utc> { self.created_at }
    pub fn expires_at(&self) -> DateTime<Utc> { self.expires_at }
    pub fn revoked_at(&self) -> Option<DateTime<Utc>> { self.revoked_at }
}

// Debug manual: o hash do token não deve aparecer em logs.
impl fmt::Debug for Session {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Session")
            .field("id", &self.id)
            .field("user_id", &self.user_id)
            .field("device_id", &self.device_id)
            .field("refresh_token_hash", &"[redacted]")
            .field("created_at", &self.created_at)
            .field("expires_at", &self.expires_at)
            .field("revoked_at", &self.revoked_at)
            .finish()
    }
}
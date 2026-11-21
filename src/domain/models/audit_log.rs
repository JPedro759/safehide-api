use std::net::IpAddr;

use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditAction {
    Register,
    LoginSuccess,
    LoginFailure,
    Upload,
    Download,
    Delete,
    PasswordChange,
}

/// Registro de algo que aconteceu no sistema.
///
/// É IMUTÁVEL de propósito: não há nenhum método que altere um registro
/// depois de criado. O banco reforça isso com o trigger append-only.
///
/// `user_id` e `file_id` são `Option` porque nem todo evento tem os dois
/// (um `LoginFailure` com e-mail inexistente não tem usuário; um `Register`
/// não tem arquivo). Também não há chave estrangeira no banco, para o log
/// sobreviver à exclusão do usuário ou do arquivo.
#[derive(Debug, Clone)]
pub struct AuditLog {
    id: Uuid,
    user_id: Option<Uuid>,
    file_id: Option<Uuid>,
    action: AuditAction,
    ip_address: Option<IpAddr>,
    user_agent: Option<String>,
    created_at: DateTime<Utc>,
}

/// Dados crus de um registro que JÁ EXISTE, como vêm do banco.
pub struct AuditLogParts {
    pub id: Uuid,
    pub user_id: Option<Uuid>,
    pub file_id: Option<Uuid>,
    pub action: AuditAction,
    pub ip_address: Option<IpAddr>,
    pub user_agent: Option<String>,
    pub created_at: DateTime<Utc>,
}

impl AuditLog {
    /// Começa um registro NOVO só com o que é obrigatório: a ação e o momento.
    /// O resto entra pelos métodos abaixo, só quando existe.
    pub fn record(action: AuditAction, now: DateTime<Utc>) -> Self {
        Self {
            id: Uuid::new_v4(),
            user_id: None,
            file_id: None,
            action,
            ip_address: None,
            user_agent: None,
            created_at: now,
        }
    }

    pub fn by_user(mut self, user_id: Uuid) -> Self {
        self.user_id = Some(user_id);
        self
    }

    pub fn on_file(mut self, file_id: Uuid) -> Self {
        self.file_id = Some(file_id);
        self
    }

    pub fn with_client(mut self, ip_address: Option<IpAddr>, user_agent: Option<String>) -> Self {
        self.ip_address = ip_address;
        self.user_agent = user_agent;
        self
    }

    /// Reconstrói um registro que já existe (usado só pelo repositório).
    pub fn from_parts(parts: AuditLogParts) -> Self {
        Self {
            id: parts.id,
            user_id: parts.user_id,
            file_id: parts.file_id,
            action: parts.action,
            ip_address: parts.ip_address,
            user_agent: parts.user_agent,
            created_at: parts.created_at,
        }
    }

    // Getters
    pub fn id(&self) -> Uuid { self.id }
    pub fn user_id(&self) -> Option<Uuid> { self.user_id }
    pub fn file_id(&self) -> Option<Uuid> { self.file_id }
    pub fn action(&self) -> AuditAction { self.action }
    pub fn ip_address(&self) -> Option<IpAddr> { self.ip_address }
    pub fn user_agent(&self) -> Option<&str> { self.user_agent.as_deref() }
    pub fn created_at(&self) -> DateTime<Utc> { self.created_at }
}
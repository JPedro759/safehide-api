use std::fmt;
use std::str::FromStr;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use thiserror::Error;
use uuid::Uuid;
use crate::domain::models::audit_log::AuditLog;
use crate::domain::pagination::{Cursored, Page, PageRequest};
use crate::domain::repositories::repository_error::RepositoryError;
// ---------------------------------------------------------------------
// Cursor
// ---------------------------------------------------------------------

/// Posição na listagem de logs: o último registro da página anterior.
/// Mesmo princípio do `FileCursor`, casando com os índices
/// `(user_id, created_at DESC)` e `(file_id, created_at DESC)` do schema.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuditLogCursor {
    created_at: DateTime<Utc>,
    id: Uuid,
}

impl AuditLogCursor {
    pub fn created_at(&self) -> DateTime<Utc> { self.created_at }
    pub fn id(&self) -> Uuid { self.id }
}

impl From<&AuditLog> for AuditLogCursor {
    fn from(log: &AuditLog) -> Self {
        Self { created_at: log.created_at(), id: log.id() }
    }
}

impl Cursored for AuditLog {
    type Cursor = AuditLogCursor;

    fn cursor(&self) -> AuditLogCursor {
        AuditLogCursor::from(self)
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
#[error("cursor inválido")]
pub struct AuditLogCursorParseError;

/// Formato de texto para a API: `<microssegundos>_<uuid>` (microssegundos é a
/// precisão do `timestamptz`). Não é assinado: o cliente pode forjá-lo, mas
/// a consulta continua filtrada pelo usuário ou arquivo.
impl fmt::Display for AuditLogCursor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}_{}", self.created_at.timestamp_micros(), self.id)
    }
}

impl FromStr for AuditLogCursor {
    type Err = AuditLogCursorParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (micros, id) = s.split_once('_').ok_or(AuditLogCursorParseError)?;
        let micros: i64 = micros.parse().map_err(|_| AuditLogCursorParseError)?;

        Ok(Self {
            created_at: DateTime::from_timestamp_micros(micros).ok_or(AuditLogCursorParseError)?,
            id: id.parse().map_err(|_| AuditLogCursorParseError)?,
        })
    }
}

pub type AuditLogPageRequest = PageRequest<AuditLogCursor>;
pub type AuditLogPage = Page<AuditLog, AuditLogCursor>;

// ---------------------------------------------------------------------
// Porta
// ---------------------------------------------------------------------

/// Porta de saída do log de auditoria.
///
/// Repare no que NÃO existe aqui: `update` e `delete`. O log é append-only,
/// e a trait reflete isso (o banco reforça com um trigger). Como a interface
/// não oferece como alterar ou apagar, nenhum caso de uso consegue fazê-lo
/// por engano. A retenção (apagar logs muito antigos) é feita fora da
/// aplicação, por exemplo descartando partições da tabela por data.
#[async_trait]
pub trait AuditLogRepository: Send + Sync {
    /// Acrescenta um registro.
    async fn insert(&self, log: &AuditLog) -> Result<(), RepositoryError>;

    /// Histórico de um usuário, do mais recente ao mais antigo.
    async fn list_by_user(
        &self,
        user_id: Uuid,
        page: AuditLogPageRequest,
    ) -> Result<AuditLogPage, RepositoryError>;

    /// Histórico de um arquivo (quem enviou, baixou, apagou), do mais
    /// recente ao mais antigo. Quem chama deve ter verificado antes que o
    /// solicitante é o dono do arquivo: este método não checa isso.
    ///
    /// O adaptador deve buscar `page.size().fetch_limit()` linhas e montar o
    /// resultado com `Page::from_overfetched(rows, page.size())`.
    async fn list_by_file(
        &self,
        file_id: Uuid,
        page: AuditLogPageRequest,
    ) -> Result<AuditLogPage, RepositoryError>;
}
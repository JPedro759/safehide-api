use std::fmt;
use std::str::FromStr;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use thiserror::Error;
use uuid::Uuid;

use crate::domain::models::encrypted_file::{EncryptedFile, MediaKind};
use crate::domain::pagination::{Cursored, Page, PageRequest};
use crate::domain::repositories::repository_error::RepositoryError;

// ---------------------------------------------------------------------
// Filtro
// ---------------------------------------------------------------------

/// Filtros da listagem (a galeria).
#[derive(Debug, Clone, Copy, Default)]
pub struct FileFilter {
    pub media_kind: Option<MediaKind>,
}

impl From<MediaKind> for FileFilter {
    fn from(kind: MediaKind) -> Self {
        Self { media_kind: Some(kind) }
    }
}

// ---------------------------------------------------------------------
// Cursor
// ---------------------------------------------------------------------

/// Posição na listagem de arquivos: o último item da página anterior.
///
/// Paginação por cursor (e não por OFFSET): continua rápida com milhares de
/// arquivos e não repete nem pula itens se alguém enviar um arquivo novo
/// enquanto o usuário rola a galeria. Casa com os índices
/// `(owner_id, created_at DESC)` do schema; o `id` desempata arquivos
/// criados no mesmo instante.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileCursor {
    created_at: DateTime<Utc>,
    id: Uuid,
}

impl FileCursor {
    pub fn created_at(&self) -> DateTime<Utc> { self.created_at }
    pub fn id(&self) -> Uuid { self.id }
}

/// O cursor de um arquivo é a posição dele mesmo.
impl From<&EncryptedFile> for FileCursor {
    fn from(file: &EncryptedFile) -> Self {
        Self {
            created_at: file.created_at(),
            id: file.id()
        }
    }
}

impl Cursored for EncryptedFile {
    type Cursor = FileCursor;

    fn cursor(&self) -> FileCursor {
        FileCursor::from(self)
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
#[error("Invalid cursor")]
pub struct CursorParseError;

/// Formato de texto para trafegar na API: `<microssegundos>_<uuid>`.
/// Usa microssegundos porque é a precisão do `timestamptz` do PostgreSQL.
/// Não é assinado: trate como um valor que o cliente pode forjar (ele só
/// consegue escolher um ponto de partida, e a consulta continua filtrada
/// pelo dono).
impl fmt::Display for FileCursor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}_{}", self.created_at.timestamp_micros(), self.id)
    }
}

impl FromStr for FileCursor {
    type Err = CursorParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (micros, id) = s.split_once('_').ok_or(CursorParseError)?;
        let micros: i64 = micros.parse().map_err(|_| CursorParseError)?;

        Ok(Self {
            created_at: DateTime::from_timestamp_micros(micros).ok_or(CursorParseError)?,
            id: id.parse().map_err(|_| CursorParseError)?,
        })
    }
}

pub type FilePageRequest = PageRequest<FileCursor>;
pub type FilePage = Page<EncryptedFile, FileCursor>;

#[async_trait]
pub trait EncryptedFileRepository: Send + Sync {
    /// Grava um arquivo NOVO (início do upload, em `Uploading`).
    /// Devolve `Conflict` se o `blob_ref` já existe.
    async fn insert(&self, file: &EncryptedFile) -> Result<(), RepositoryError>;

    /// Atualiza um arquivo existente (`mark_ready`, `mark_failed`, `soft_delete`).
    /// Devolve `NotFound` se o `id` não existe.
    async fn update(&self, file: &EncryptedFile) -> Result<(), RepositoryError>;

    /// Busca por id, SEM checar o dono. Para jobs e rotinas internas.
    /// Nos casos de uso acionados por um usuário, prefira `find_owned`.
    async fn find_by_id(&self, id: Uuid) -> Result<Option<EncryptedFile>, RepositoryError>;

    /// Busca por id, exigindo que o arquivo seja do `owner_id`.
    ///
    /// Devolve `None` tanto para "não existe" quanto para "existe, mas é de
    /// outra pessoa". Assim a API não revela a existência de arquivos alheios
    /// (responde 404 nos dois casos). Não filtra por `deleted_at`: o caso de
    /// uso decide o que fazer com um arquivo `Deleted`.
    async fn find_owned(
        &self,
        id: Uuid,
        owner_id: Uuid
    ) -> Result<Option<EncryptedFile>, RepositoryError>;

    /// Lista os arquivos NÃO apagados do usuário, do mais recente ao mais
    /// antigo (a galeria).
    ///
    /// O adaptador deve buscar `page.size().fetch_limit()` linhas e montar o
    /// resultado com `Page::from_overfetched(rows, page.size())`.
    async fn list_by_owner(
        &self,
        owner_id: Uuid,
        filter: FileFilter,
        page: FilePageRequest
    ) -> Result<FilePage, RepositoryError>;

    /// Uploads que ficaram em `Uploading` desde antes de `older_than`
    /// (servidor caiu, cliente sumiu). Alimenta o job de limpeza, que marca
    /// como `Failed` e remove o blob órfão do storage.
    async fn find_stale_uploads(
        &self,
        older_than: DateTime<Utc>,
        limit: u32
    ) -> Result<Vec<EncryptedFile>, RepositoryError>;

    /// Arquivos cuja DEK ainda está embrulhada por uma master key mais antiga
    /// que `version`. Alimenta a rotação da master key, em lotes.
    async fn find_with_key_version_below(
        &self,
        version: u32,
        limit: u32
    ) -> Result<Vec<EncryptedFile>, RepositoryError>;

    /// Remove DEFINITIVAMENTE o registro (a miniatura cai em cascata).
    /// Só deve ser chamado depois de apagar o blob do storage; o caminho
    /// normal do usuário é `soft_delete` + `update`.
    /// Devolve `NotFound` se o `id` não existe.
    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError>;
}
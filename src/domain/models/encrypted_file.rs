use chrono::{DateTime, Utc};
use thiserror::Error;
use uuid::Uuid;
use crate::domain::models::user::User;

// ---------------------------------------------------------------------
// Enums
// ---------------------------------------------------------------------
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKind {
    Photo,
    Video,
    Pdf
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileStatus {
    Uploading,
    Ready,
    Failed,
    Deleted
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncryptionAlgorithm {
    XChaCha20Poly1305,
    Aes256Gcm
}

// ---------------------------------------------------------------------
// Value objects
// ---------------------------------------------------------------------
pub const NONCE_LEN: usize = 24;
pub const WRAPPED_DEK_LEN: usize = 48;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrappedKey {
    ciphertext: [u8; WRAPPED_DEK_LEN],
    nonce: [u8; NONCE_LEN],
    master_key_version: u32,
}

impl WrappedKey {
    pub fn new(ciphertext: [u8; WRAPPED_DEK_LEN], nonce: [u8; NONCE_LEN], master_key_version: u32) -> Self {
        Self { ciphertext, nonce, master_key_version }
    }
    pub fn ciphertext(&self) -> &[u8; WRAPPED_DEK_LEN] { &self.ciphertext }
    pub fn nonce(&self) -> &[u8; NONCE_LEN] { &self.nonce }
    pub fn master_key_version(&self) -> u32 { self.master_key_version }
}

/// Nome original do arquivo cifrado. Isso evita vazar "exame.pdf" num dump do banco.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncryptedName {
    ciphertext: Vec<u8>,
    nonce: [u8; NONCE_LEN],
}

impl EncryptedName {
    pub fn new(ciphertext: Vec<u8>, nonce: [u8; NONCE_LEN]) -> Self {
        Self { ciphertext, nonce }
    }

    pub fn ciphertext(&self) -> &[u8] { &self.ciphertext }
    pub fn nonce(&self) -> &[u8; NONCE_LEN] { &self.nonce }
}

// ---------------------------------------------------------------------
// Erros de domínio
// ---------------------------------------------------------------------
#[derive(Debug, Error, PartialEq, Eq)]
pub enum FileError {
    #[error("The MIME type cannot be empty")]
    EmptyMimeType,

    #[error("chunk_size must be greater than zero")]
    InvalidChunkSize,

    #[error("invalid state transition: {from:?} -> {to:?}")]
    InvalidTransition { from: FileStatus, to: FileStatus },
}

// ---------------------------------------------------------------------
// Entidade
// ---------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct EncryptedFile {
    id: Uuid,
    /// Relação com o User: guardamos só o ID, não o objeto User inteiro.
    owner_id: Uuid,
    media_kind: MediaKind,
    mime_type: String,
    status: FileStatus,
    algorithm: EncryptionAlgorithm,
    wrapped_dek: WrappedKey,
    chunk_size: u32,
    nonce_prefix: Vec<u8>,
    // Só existem depois do upload (None enquanto Uploading).
    plaintext_size: Option<u64>,
    ciphertext_size: Option<u64>,
    checksum: Option<[u8; 32]>,
    blob_ref: String,
    encrypted_name: EncryptedName,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    deleted_at: Option<DateTime<Utc>>,
}

/// Dados necessários para INICIAR o upload de um arquivo novo.
pub struct NewEncryptedFile {
    pub owner_id: Uuid,
    pub media_kind: MediaKind,
    pub mime_type: String,
    pub algorithm: EncryptionAlgorithm,
    pub wrapped_dek: WrappedKey,
    pub chunk_size: u32,
    pub nonce_prefix: Vec<u8>,
    pub encrypted_name: EncryptedName,
}

/// Dados crus de um arquivo que JÁ EXISTE, como vêm do banco.
pub struct EncryptedFileParts {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub media_kind: MediaKind,
    pub mime_type: String,
    pub status: FileStatus,
    pub algorithm: EncryptionAlgorithm,
    pub wrapped_dek: WrappedKey,
    pub chunk_size: u32,
    pub nonce_prefix: Vec<u8>,
    pub plaintext_size: Option<u64>,
    pub ciphertext_size: Option<u64>,
    pub checksum: Option<[u8; 32]>,
    pub blob_ref: String,
    pub encrypted_name: EncryptedName,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

impl EncryptedFile {
    /// Registra um arquivo NOVO, no estado `Uploading`.
    ///
    /// Equivale ao `register` do User: gera o `id` e define o estado inicial.
    /// O `blob_ref` é derivado do id (`files/<uuid>`).
    pub fn start_upload(new: NewEncryptedFile, now: DateTime<Utc>) -> Result<Self, FileError> {
        if new.mime_type.trim().is_empty() {
            return Err(FileError::EmptyMimeType);
        }
        if new.chunk_size == 0 {
            return Err(FileError::InvalidChunkSize);
        }

        let id = Uuid::new_v4();

        Ok(Self {
            id,
            owner_id: new.owner_id,
            media_kind: new.media_kind,
            mime_type: new.mime_type,
            status: FileStatus::Uploading,
            algorithm: new.algorithm,
            wrapped_dek: new.wrapped_dek,
            chunk_size: new.chunk_size,
            nonce_prefix: new.nonce_prefix,
            plaintext_size: None,
            ciphertext_size: None,
            checksum: None,
            blob_ref: format!("files/{id}"),
            encrypted_name: new.encrypted_name,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        })
    }

    /// Reconstrói um arquivo que já existe (usado só pelo repositório).
    /// Não gera nada e não revalida: usa os dados exatamente como vieram.
    pub fn from_parts(parts: EncryptedFileParts) -> Self {
        Self {
            id: parts.id,
            owner_id: parts.owner_id,
            media_kind: parts.media_kind,
            mime_type: parts.mime_type,
            status: parts.status,
            algorithm: parts.algorithm,
            wrapped_dek: parts.wrapped_dek,
            chunk_size: parts.chunk_size,
            nonce_prefix: parts.nonce_prefix,
            plaintext_size: parts.plaintext_size,
            ciphertext_size: parts.ciphertext_size,
            checksum: parts.checksum,
            blob_ref: parts.blob_ref,
            encrypted_name: parts.encrypted_name,
            created_at: parts.created_at,
            updated_at: parts.updated_at,
            deleted_at: parts.deleted_at,
        }
    }

    // -----------------------------------------------------------------
    // Transições de estado
    //
    //   Uploading --mark_ready--> Ready
    //   Uploading --mark_failed-> Failed
    //   qualquer (menos Deleted) --soft_delete--> Deleted
    // -----------------------------------------------------------------

    /// Upload terminou com sucesso. Só vale a partir de `Uploading`.
    pub fn mark_ready(
        &mut self,
        plaintext_size: u64,
        ciphertext_size: u64,
        checksum: [u8; 32],
        now: DateTime<Utc>,
    ) -> Result<(), FileError> {
        self.ensure_status(FileStatus::Uploading, FileStatus::Ready)?;
        self.plaintext_size = Some(plaintext_size);
        self.ciphertext_size = Some(ciphertext_size);
        self.checksum = Some(checksum);
        self.status = FileStatus::Ready;
        self.updated_at = now;
        Ok(())
    }

    /// Upload falhou. Só vale a partir de `Uploading`.
    pub fn mark_failed(&mut self, now: DateTime<Utc>) -> Result<(), FileError> {
        self.ensure_status(FileStatus::Uploading, FileStatus::Failed)?;
        self.status = FileStatus::Failed;
        self.updated_at = now;
        Ok(())
    }

    /// Exclusão lógica. Não vale para um arquivo que já está `Deleted`.
    pub fn soft_delete(&mut self, now: DateTime<Utc>) -> Result<(), FileError> {
        if self.status == FileStatus::Deleted {
            return Err(FileError::InvalidTransition {
                from: FileStatus::Deleted,
                to: FileStatus::Deleted,
            });
        }
        self.status = FileStatus::Deleted;
        self.deleted_at = Some(now);
        self.updated_at = now;
        Ok(())
    }

    fn ensure_status(&self, expected: FileStatus, to: FileStatus) -> Result<(), FileError> {
        if self.status == expected {
            Ok(())
        } else {
            Err(FileError::InvalidTransition { from: self.status, to })
        }
    }

    // -----------------------------------------------------------------
    // Relação com o User
    // -----------------------------------------------------------------

    /// Este arquivo pertence a este usuário?
    /// É a checagem que o caso de uso 'DownloadFile' faz antes de decifrar.
    pub fn belongs_to(&self, user: &User) -> bool {
        self.owner_id == user.id()
    }

    /// Só um arquivo `Ready` pode ser baixado.
    pub fn is_downloadable(&self) -> bool {
        self.status == FileStatus::Ready
    }

    // -----------------------------------------------------------------
    // Getters (campos privados: só os métodos acima mudam o estado)
    // -----------------------------------------------------------------
    pub fn id(&self) -> Uuid { self.id }
    pub fn owner_id(&self) -> Uuid { self.owner_id }
    pub fn media_kind(&self) -> MediaKind { self.media_kind }
    pub fn mime_type(&self) -> &str { &self.mime_type }
    pub fn status(&self) -> FileStatus { self.status }
    pub fn algorithm(&self) -> EncryptionAlgorithm { self.algorithm }
    pub fn wrapped_dek(&self) -> &WrappedKey { &self.wrapped_dek }
    pub fn chunk_size(&self) -> u32 { self.chunk_size }
    pub fn nonce_prefix(&self) -> &[u8] { &self.nonce_prefix }
    pub fn plaintext_size(&self) -> Option<u64> { self.plaintext_size }
    pub fn ciphertext_size(&self) -> Option<u64> { self.ciphertext_size }
    pub fn checksum(&self) -> Option<&[u8; 32]> { self.checksum.as_ref() }
    pub fn blob_ref(&self) -> &str { &self.blob_ref }
    pub fn encrypted_name(&self) -> &EncryptedName { &self.encrypted_name }
    pub fn created_at(&self) -> DateTime<Utc> { self.created_at }
    pub fn updated_at(&self) -> DateTime<Utc> { self.updated_at }
    pub fn deleted_at(&self) -> Option<DateTime<Utc>> { self.deleted_at }
}
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("Record not found")]
    NotFound,

    #[error("Conflict: Record already exists")]
    Conflict,

    #[error("Database error: {0}")]
    Database(String),
}
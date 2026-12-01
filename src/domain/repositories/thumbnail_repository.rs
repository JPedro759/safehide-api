use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::models::thumbnail::Thumbnail;
use crate::domain::repositories::repository_error::RepositoryError;

/// Porta de saída das miniaturas cifradas.
///
/// A miniatura não tem `owner_id`: o dono é o do arquivo. Por isso estes
/// métodos NÃO checam permissão. O caso de uso deve obter os `file_id` por
/// um caminho já autorizado (`EncryptedFileRepository::find_owned` ou
/// `list_by_owner`) antes de pedir as miniaturas.
///
/// Miniatura é imutável: não há `update`. Para regenerar, faça
/// `delete_by_file_id` seguido de `insert`.
#[async_trait]
pub trait ThumbnailRepository: Send + Sync {
    /// Grava uma miniatura NOVA.
    /// Devolve `Conflict` se o arquivo já tem miniatura ou o `blob_ref` já existe.
    async fn insert(&self, thumbnail: &Thumbnail) -> Result<(), RepositoryError>;

    /// A miniatura de um arquivo. `Ok(None)` se ainda não foi gerada
    /// (por exemplo, um PDF ou um vídeo recém-enviado).
    async fn find_by_file_id(&self, file_id: Uuid) -> Result<Option<Thumbnail>, RepositoryError>;

    /// As miniaturas de vários arquivos em UMA consulta.
    ///
    /// É o que a galeria usa: depois de listar 30 arquivos, busca as 30
    /// miniaturas de uma vez. Chamar `find_by_file_id` 30 vezes seria o
    /// problema "N+1" (30 idas ao banco em vez de 1). Arquivos sem miniatura
    /// simplesmente não aparecem no resultado, e a ordem não é garantida:
    /// quem chama casa pelo `file_id`.
    async fn find_by_file_ids(&self, file_ids: &[Uuid]) -> Result<Vec<Thumbnail>, RepositoryError>;

    /// Remove a miniatura de um arquivo (para regenerar, ou limpeza manual).
    /// Devolve `NotFound` se o arquivo não tem miniatura. Ao apagar o arquivo
    /// ela cai em cascata no banco, mas o blob no storage NÃO: apague-o à parte.
    async fn delete_by_file_id(&self, file_id: Uuid) -> Result<(), RepositoryError>;
}
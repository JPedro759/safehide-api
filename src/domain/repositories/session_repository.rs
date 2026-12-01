use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::domain::models::session::Session;
use crate::domain::repositories::repository_error::RepositoryError;

#[async_trait]
pub trait SessionRepository: Send + Sync {
    /// Grava uma sessão NOVA (login).
    /// Devolve `Conflict` se o hash do refresh token já existe.
    async fn insert(&self, session: &Session) -> Result<(), RepositoryError>;

    /// Atualiza uma sessão existente (hoje, só `revoke`).
    /// Devolve `NotFound` se o `id` não existe.
    async fn update(&self, session: &Session) -> Result<(), RepositoryError>;

    /// Busca por id. `Ok(None)` quando não existe.
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Session>, RepositoryError>;

    /// Busca pelo hash do refresh token: é a consulta do fluxo de renovação
    /// ("chegou este token, a que sessão ele pertence?").
    ///
    /// Recebe o HASH, nunca o token em claro: quem chama calcula o hash antes.
    /// Devolve a sessão mesmo se estiver revogada ou expirada; quem decide é
    /// `Session::is_active`, para o caso de uso poder distinguir os motivos
    /// (e registrar no audit log uma tentativa com token revogado).
    async fn find_by_refresh_token_hash(&self, hash: &str) -> Result<Option<Session>, RepositoryError>;

    /// Sessões ativas do usuário (tela "meus dispositivos").
    /// Sem paginação: um usuário tem poucas sessões simultâneas. Se a
    /// aplicação passar a permitir centenas, troque por uma versão paginada.
    async fn find_active_by_user(&self, user_id: Uuid, now: DateTime<Utc>) -> Result<Vec<Session>, RepositoryError>;

    /// Revoga TODAS as sessões ativas do usuário de uma vez (troca de senha,
    /// "sair de todos os aparelhos", suspeita de roubo). Devolve quantas
    /// foram revogadas.
    ///
    /// Roda como um único UPDATE no banco, sem carregar cada `Session`. Por
    /// isso o adaptador precisa respeitar a mesma regra de `Session::revoke`:
    /// só preencher `revoked_at` onde ainda é NULL, preservando o horário
    /// original das que já estavam revogadas.
    async fn revoke_all_for_user(&self, user_id: Uuid, now: DateTime<Utc>) -> Result<u64, RepositoryError>;

    /// Remove sessões expiradas antes de `cutoff` (job de limpeza), para a
    /// tabela não crescer sem fim. Devolve quantas foram removidas.
    async fn delete_expired_before(&self, cutoff: DateTime<Utc>) -> Result<u64, RepositoryError>;
}
//! Contexto de execução de um caso de uso.

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::domain::{
    event::{Actor, EventMetadata, OnBehalfOf, Origin},
    ids::{EstabelecimentoId, TenantId},
};

/// Chave de idempotência enviada pelo cliente (`Idempotency-Key`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IdempotencyKey(pub String);

/// Quem pede, para qual tenant e dentro de qual pedido.
///
/// Montado pela casca (middleware HTTP, job, replicação) e passado a todo
/// handler. Os eventos herdam daqui tenant, ator e correlação.
#[derive(Debug, Clone)]
pub struct ExecutionContext {
    /// Tenant do escopo.
    pub tenant: TenantId,
    /// Estabelecimento atual, quando houver.
    pub estabelecimento: Option<EstabelecimentoId>,
    /// Quem pede.
    pub actor: Actor,
    /// Delegação ou elevação em uso, quando houver.
    pub on_behalf_of: Option<OnBehalfOf>,
    /// De onde vem o pedido.
    pub origin: Origin,
    /// Correlação do pedido.
    pub correlation_id: Uuid,
    /// O que causou este comando, quando for reação a um evento.
    pub causation_id: Option<Uuid>,
    /// Chave de idempotência, quando enviada.
    pub idempotency_key: Option<IdempotencyKey>,
}

impl ExecutionContext {
    /// Contexto novo com correlação própria.
    #[must_use]
    pub fn new(tenant: TenantId, actor: Actor) -> Self {
        Self {
            tenant,
            estabelecimento: None,
            actor,
            on_behalf_of: None,
            origin: Origin::Online,
            correlation_id: Uuid::now_v7(),
            causation_id: None,
            idempotency_key: None,
        }
    }

    /// Metadados para os eventos gravados neste contexto.
    #[must_use]
    pub fn metadata(&self, occurred_at: DateTime<Utc>) -> EventMetadata {
        EventMetadata {
            tenant: self.tenant,
            estabelecimento: self.estabelecimento,
            actor: self.actor.clone(),
            on_behalf_of: self.on_behalf_of.clone(),
            origin: self.origin,
            correlation_id: self.correlation_id,
            causation_id: self.causation_id,
            occurred_at,
        }
    }
}

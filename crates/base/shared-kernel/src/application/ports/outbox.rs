//! Mensagens do outbox.
//!
//! Gravadas na mesma transação dos eventos e entregues depois pela fila. O
//! payload é o evento de integração já serializado (`mandacaru-integration`).

use uuid::Uuid;

use crate::domain::ids::TenantId;

/// Uma mensagem de integração a entregar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutboxMessage {
    /// Id da mensagem; o consumidor o guarda no inbox para ser idempotente.
    pub id: Uuid,
    /// Tenant.
    pub tenant: TenantId,
    /// Tipo do evento de integração, como `"vendas.VendaConcluida"`.
    pub topic: String,
    /// Corpo serializado (JSON).
    pub payload: Vec<u8>,
}

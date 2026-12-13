//! Porta do event store.
//!
//! O store guarda payloads já serializados (bytes JSON): é sobre esses bytes,
//! cifrados quando têm dado pessoal, que o `mandacaru-eventstore` calcula o hash
//! e a assinatura da cadeia do nó.

use std::future::Future;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::outbox::OutboxMessage;
use crate::domain::{
    aggregate::Version,
    event::{EventId, EventMetadata},
    ids::{NodeId, TenantId},
};

/// O fluxo de eventos de um agregado.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct StreamId {
    /// Tenant dono.
    pub tenant: TenantId,
    /// Tipo do agregado, como `"pdv.Caixa"`.
    pub aggregate_type: String,
    /// Id do agregado.
    pub aggregate_id: Uuid,
}

/// Um evento a gravar.
#[derive(Debug, Clone, PartialEq)]
pub struct NewEvent {
    /// Id do evento.
    pub event_id: EventId,
    /// Nome estável do evento.
    pub event_type: String,
    /// Versão do esquema do payload.
    pub schema_version: u16,
    /// Payload serializado (JSON).
    pub payload: Vec<u8>,
    /// Metadados.
    pub metadata: EventMetadata,
}

/// Um evento gravado.
#[derive(Debug, Clone, PartialEq)]
pub struct RecordedEvent {
    /// Fluxo do agregado.
    pub stream: StreamId,
    /// Versão do agregado depois deste evento.
    pub version: Version,
    /// Id do evento.
    pub event_id: EventId,
    /// Nome estável do evento.
    pub event_type: String,
    /// Versão do esquema do payload.
    pub schema_version: u16,
    /// Payload serializado (JSON).
    pub payload: Vec<u8>,
    /// Metadados.
    pub metadata: EventMetadata,
    /// Nó que gravou o evento.
    pub author: NodeId,
    /// Posição do evento na cadeia do nó autor.
    pub node_sequence: u64,
    /// Quando foi gravado.
    pub recorded_at: DateTime<Utc>,
}

/// Eventos de um agregado e mensagens do outbox, gravados juntos.
#[derive(Debug, Clone, PartialEq)]
pub struct AppendBatch {
    /// Fluxo.
    pub stream: StreamId,
    /// Versão que o chamador leu; outra versão no store é conflito.
    pub expected: Version,
    /// Eventos novos, em ordem.
    pub events: Vec<NewEvent>,
    /// Mensagens de integração da mesma transação.
    pub outbox: Vec<OutboxMessage>,
}

/// Falhas do event store.
#[derive(Debug, thiserror::Error)]
pub enum EventStoreError {
    /// Outra gravação chegou antes.
    #[error("conflito de versão: esperada {expected}, atual {actual}")]
    Concurrency {
        /// Versão que o chamador leu.
        expected: Version,
        /// Versão no store.
        actual: Version,
    },
    /// Este nó não é o dono do agregado.
    #[error("o agregado pertence ao nó {owner}")]
    NotOwner {
        /// Dono atual.
        owner: NodeId,
    },
    /// O tenant está congelado para escrita.
    #[error("tenant congelado")]
    Frozen,
    /// Falha do armazenamento.
    #[error("falha no event store: {0}")]
    Backend(#[source] Box<dyn std::error::Error + Send + Sync>),
}

/// Leitura e gravação de fluxos de eventos.
pub trait EventStore: Send + Sync {
    /// Todos os eventos do fluxo, em ordem de versão.
    fn load(
        &self,
        stream: &StreamId,
    ) -> impl Future<Output = Result<Vec<RecordedEvent>, EventStoreError>> + Send;

    /// Grava os eventos e o outbox numa transação, com concorrência otimista.
    ///
    /// Devolve a nova versão do agregado.
    fn append(
        &self,
        batch: AppendBatch,
    ) -> impl Future<Output = Result<Version, EventStoreError>> + Send;
}

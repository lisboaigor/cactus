//! Carregar e gravar agregados sobre a porta [`EventStore`].
//!
//! Funções livres, sem objeto repositório: o caso de uso chama [`load`],
//! decide com as funções puras do agregado e chama [`append`].
//!
//! ```text
//! let current = load::<Caixa>(&store, ctx.tenant, id).await?;
//! let events = Caixa::decide(&current.state, &command)?;
//! append::<Caixa>(&store, ctx, clock.now(), id, current.version, &events, outbox).await?;
//! ```

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{
    application::{
        context::ExecutionContext,
        ports::{
            event_store::{AppendBatch, EventStore, EventStoreError, NewEvent, StreamId},
            outbox::OutboxMessage,
        },
    },
    domain::{
        aggregate::{Aggregate, Version, fold},
        event::{DomainEvent, EventId},
        ids::{NodeId, TenantId},
    },
};

/// Falhas ao carregar ou gravar um agregado.
#[derive(Debug, thiserror::Error)]
pub enum RepositoryError {
    /// Outra gravação chegou antes.
    #[error("conflito de versão: esperada {expected}, atual {actual}")]
    Concurrency {
        /// Versão lida.
        expected: Version,
        /// Versão no store.
        actual: Version,
    },
    /// O agregado tem outro nó dono.
    #[error("o agregado pertence ao nó {owner}")]
    NotOwner {
        /// Dono atual.
        owner: NodeId,
    },
    /// O tenant está congelado.
    #[error("tenant congelado")]
    Frozen,
    /// Evento gravado que não corresponde ao tipo do agregado.
    #[error("evento {event_type} v{schema_version} ilegível: {source}")]
    Deserialize {
        /// Nome do evento.
        event_type: String,
        /// Versão do esquema.
        schema_version: u16,
        /// Erro do serde.
        source: serde_json::Error,
    },
    /// Evento que não pôde ser serializado.
    #[error("evento não serializável: {0}")]
    Serialize(#[source] serde_json::Error),
    /// Falha do event store.
    #[error(transparent)]
    Store(EventStoreError),
}

impl From<EventStoreError> for RepositoryError {
    fn from(error: EventStoreError) -> Self {
        match error {
            EventStoreError::Concurrency { expected, actual } => {
                Self::Concurrency { expected, actual }
            }
            EventStoreError::NotOwner { owner } => Self::NotOwner { owner },
            EventStoreError::Frozen => Self::Frozen,
            other @ EventStoreError::Backend(_) => Self::Store(other),
        }
    }
}

/// Um agregado lido do store: o estado e a versão em que foi lido.
#[derive(Debug, Clone)]
pub struct Loaded<S> {
    /// Estado.
    pub state: S,
    /// Versão lida (0 se o agregado não existe).
    pub version: Version,
}

/// O fluxo de um agregado.
#[must_use]
pub fn stream_of<A: Aggregate>(tenant: TenantId, id: Uuid) -> StreamId {
    StreamId {
        tenant,
        aggregate_type: A::TYPE.to_owned(),
        aggregate_id: id,
    }
}

/// Lê o histórico e reconstrói o estado. Sem eventos, volta o estado inicial
/// na versão 0.
///
/// # Errors
///
/// Falha do store ou evento ilegível.
pub async fn load<A: Aggregate>(
    store: &impl EventStore,
    tenant: TenantId,
    id: Uuid,
) -> Result<Loaded<A::State>, RepositoryError> {
    let recorded = store.load(&stream_of::<A>(tenant, id)).await?;
    let events = recorded
        .iter()
        .map(|record| {
            serde_json::from_slice::<A::Event>(&record.payload).map_err(|source| {
                RepositoryError::Deserialize {
                    event_type: record.event_type.clone(),
                    schema_version: record.schema_version,
                    source,
                }
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Loaded {
        state: fold::<A>(&events),
        version: Version::INITIAL.advance(events.len()),
    })
}

/// Grava os eventos decididos e as mensagens do outbox, esperando que o
/// agregado ainda esteja em `expected`. Sem eventos, não grava nada.
///
/// # Errors
///
/// Conflito de versão, nó errado, tenant congelado ou falha do store.
pub async fn append<A: Aggregate>(
    store: &impl EventStore,
    ctx: &ExecutionContext,
    occurred_at: DateTime<Utc>,
    id: Uuid,
    expected: Version,
    events: &[A::Event],
    outbox: Vec<OutboxMessage>,
) -> Result<Version, RepositoryError> {
    if events.is_empty() {
        return Ok(expected);
    }
    let metadata = ctx.metadata(occurred_at);
    let events = events
        .iter()
        .map(|event| {
            Ok(NewEvent {
                event_id: EventId::new(),
                event_type: event.event_type().to_owned(),
                schema_version: event.schema_version(),
                payload: serde_json::to_vec(event).map_err(RepositoryError::Serialize)?,
                metadata: metadata.clone(),
            })
        })
        .collect::<Result<Vec<_>, RepositoryError>>()?;
    let batch = AppendBatch {
        stream: stream_of::<A>(ctx.tenant, id),
        expected,
        events,
        outbox,
    };
    Ok(store.append(batch).await?)
}

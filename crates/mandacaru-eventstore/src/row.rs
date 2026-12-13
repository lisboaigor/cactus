//! Conversão entre as linhas de `events` e os tipos do domínio. Uma linha que
//! não converte é erro, nunca um valor inventado.

use chrono::{DateTime, Utc};
use mandacaru_node::NodeSignature;
use sea_orm::{ActiveValue::Set, DbErr};
use shared_kernel::{
    EstabelecimentoId, EventId, EventMetadata, EventStoreError, NodeId, RecordedEvent, StreamId,
    TenantId, Version,
};

use crate::{
    chain::{ChainHash, SealedEvent},
    entities::events,
};

/// Linha que não corresponde a um evento válido.
#[derive(Debug, thiserror::Error)]
pub(crate) enum RowError {
    #[error("coluna {0} fora do formato")]
    Column(&'static str),
    #[error("JSON ilegível: {0}")]
    Json(#[from] serde_json::Error),
}

pub(crate) fn backend(error: impl std::error::Error + Send + Sync + 'static) -> EventStoreError {
    EventStoreError::Backend(Box::new(error))
}

pub(crate) fn db_error(error: DbErr) -> EventStoreError {
    backend(error)
}

pub(crate) fn to_i64(value: u64, column: &'static str) -> Result<i64, EventStoreError> {
    i64::try_from(value).map_err(|_| backend(RowError::Column(column)))
}

pub(crate) fn to_u64(value: i64, column: &'static str) -> Result<u64, EventStoreError> {
    u64::try_from(value).map_err(|_| backend(RowError::Column(column)))
}

pub(crate) fn bytes<const N: usize>(
    value: Vec<u8>,
    column: &'static str,
) -> Result<[u8; N], EventStoreError> {
    value
        .try_into()
        .map_err(|_| backend(RowError::Column(column)))
}

fn time(micros: i64, column: &'static str) -> Result<DateTime<Utc>, EventStoreError> {
    DateTime::from_timestamp_micros(micros).ok_or_else(|| backend(RowError::Column(column)))
}

fn json<T: serde::Serialize>(value: &T) -> Result<String, EventStoreError> {
    serde_json::to_string(value).map_err(|e| backend(RowError::Json(e)))
}

fn parse<T: serde::de::DeserializeOwned>(value: &str) -> Result<T, EventStoreError> {
    serde_json::from_str(value).map_err(|e| backend(RowError::Json(e)))
}

pub(crate) fn to_row(sealed: SealedEvent) -> Result<events::ActiveModel, EventStoreError> {
    let event = sealed.event;
    let metadata = event.metadata;
    Ok(events::ActiveModel {
        tenant_id: Set(event.stream.tenant.as_uuid()),
        event_id: Set(event.event_id.as_uuid()),
        aggregate_type: Set(event.stream.aggregate_type),
        aggregate_id: Set(event.stream.aggregate_id),
        version: Set(to_i64(event.version.0, "version")?),
        node_id: Set(event.author.as_bytes().to_vec()),
        node_seq: Set(to_i64(event.node_sequence, "node_seq")?),
        event_type: Set(event.event_type),
        schema_version: Set(i32::from(event.schema_version)),
        payload: Set(event.payload),
        estabelecimento_id: Set(metadata.estabelecimento.map(|id| id.as_uuid())),
        actor: Set(json(&metadata.actor)?),
        on_behalf_of: Set(metadata.on_behalf_of.as_ref().map(json).transpose()?),
        origin: Set(json(&metadata.origin)?),
        correlation_id: Set(metadata.correlation_id),
        causation_id: Set(metadata.causation_id),
        occurred_at: Set(metadata.occurred_at.timestamp_micros()),
        recorded_at: Set(event.recorded_at.timestamp_micros()),
        prev_hash: Set(sealed.prev_hash.0.to_vec()),
        hash: Set(sealed.hash.0.to_vec()),
        signature: Set(sealed.signature.0.to_vec()),
    })
}

pub(crate) fn from_row(row: events::Model) -> Result<SealedEvent, EventStoreError> {
    let tenant = TenantId::from_uuid(row.tenant_id);
    let event = RecordedEvent {
        stream: StreamId {
            tenant,
            aggregate_type: row.aggregate_type,
            aggregate_id: row.aggregate_id,
        },
        version: Version(to_u64(row.version, "version")?),
        event_id: EventId::from_uuid(row.event_id),
        event_type: row.event_type,
        schema_version: u16::try_from(row.schema_version)
            .map_err(|_| backend(RowError::Column("schema_version")))?,
        payload: row.payload,
        metadata: EventMetadata {
            tenant,
            estabelecimento: row.estabelecimento_id.map(EstabelecimentoId::from_uuid),
            actor: parse(&row.actor)?,
            on_behalf_of: row.on_behalf_of.as_deref().map(parse).transpose()?,
            origin: parse(&row.origin)?,
            correlation_id: row.correlation_id,
            causation_id: row.causation_id,
            occurred_at: time(row.occurred_at, "occurred_at")?,
        },
        author: NodeId::from_bytes(bytes(row.node_id, "node_id")?),
        node_sequence: to_u64(row.node_seq, "node_seq")?,
        recorded_at: time(row.recorded_at, "recorded_at")?,
    };
    Ok(SealedEvent {
        event,
        prev_hash: ChainHash(bytes(row.prev_hash, "prev_hash")?),
        hash: ChainHash(bytes(row.hash, "hash")?),
        signature: NodeSignature(bytes(row.signature, "signature")?),
    })
}

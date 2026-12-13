//! Apoio comum aos testes do event store.

use std::sync::Arc;

use chrono::Utc;
use mandacaru_eventstore::SqlEventStore;
use mandacaru_node::NodeIdentity;
use sea_orm::DatabaseConnection;
use shared_kernel::{
    Actor, AppendBatch, DeviceId, EstabelecimentoId, EventId, EventMetadata, NewEvent, OnBehalfOf,
    Origin, OutboxMessage, StreamId, TenantId, Version,
};
use uuid::Uuid;

pub fn store(db: &DatabaseConnection, seed: u8) -> SqlEventStore {
    SqlEventStore::new(db.clone(), Arc::new(NodeIdentity::from_seed([seed; 32])))
}

pub fn stream(tenant: TenantId) -> StreamId {
    StreamId {
        tenant,
        aggregate_type: "test.Aggregate".into(),
        aggregate_id: Uuid::now_v7(),
    }
}

/// Lote com `n` eventos, todos os campos opcionais preenchidos, e um outbox.
pub fn batch(stream: &StreamId, expected: u64, n: u8) -> AppendBatch {
    let events = (0..n)
        .map(|i| NewEvent {
            event_id: EventId::new(),
            event_type: "test.Happened".into(),
            schema_version: 1,
            payload: format!(r#"{{"n":{i}}}"#).into_bytes(),
            metadata: EventMetadata {
                tenant: stream.tenant,
                estabelecimento: Some(EstabelecimentoId::new()),
                actor: Actor::Device(DeviceId::new()),
                on_behalf_of: Some(OnBehalfOf::Delegation {
                    delegate: TenantId::new(),
                }),
                origin: Origin::PdvOffline,
                correlation_id: Uuid::now_v7(),
                causation_id: Some(Uuid::now_v7()),
                occurred_at: Utc::now(),
            },
        })
        .collect();
    AppendBatch {
        stream: stream.clone(),
        expected: Version(expected),
        events,
        outbox: vec![OutboxMessage {
            id: Uuid::now_v7(),
            tenant: stream.tenant,
            topic: "test.Happened".into(),
            payload: b"{}".to_vec(),
        }],
    }
}

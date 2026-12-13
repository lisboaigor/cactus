//! Adaptadores em memória das portas do `shared-kernel`.

use std::{
    collections::{HashMap, HashSet},
    sync::{Mutex, MutexGuard, PoisonError},
};

use chrono::{DateTime, Utc};
use shared_kernel::{
    AppendBatch, Clock, EventStore, EventStoreError, NodeId, OutboxMessage, RecordedEvent,
    StreamId, TenantId, Version,
};

/// Relógio parado numa hora fixa.
#[derive(Debug, Clone, Copy)]
pub struct FixedClock(pub DateTime<Utc>);

impl Clock for FixedClock {
    fn now(&self) -> DateTime<Utc> {
        self.0
    }
}

#[derive(Debug, Default)]
struct Data {
    streams: HashMap<StreamId, Vec<RecordedEvent>>,
    outbox: Vec<OutboxMessage>,
    frozen: HashSet<TenantId>,
    sequences: HashMap<TenantId, u64>,
}

/// Event store em memória, com as mesmas regras do real: concorrência
/// otimista, outbox na mesma "transação", tenant congelado e sequência do nó
/// por tenant.
#[derive(Debug)]
pub struct InMemoryEventStore {
    node: NodeId,
    data: Mutex<Data>,
}

impl InMemoryEventStore {
    /// Store de um nó.
    #[must_use]
    pub fn new(node: NodeId) -> Self {
        Self {
            node,
            data: Mutex::new(Data::default()),
        }
    }

    fn data(&self) -> MutexGuard<'_, Data> {
        self.data.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Congela ou libera as escritas de um tenant.
    pub fn set_frozen(&self, tenant: TenantId, frozen: bool) {
        let mut data = self.data();
        if frozen {
            data.frozen.insert(tenant);
        } else {
            data.frozen.remove(&tenant);
        }
    }

    /// Mensagens gravadas no outbox até agora.
    #[must_use]
    pub fn outbox(&self) -> Vec<OutboxMessage> {
        self.data().outbox.clone()
    }
}

impl EventStore for InMemoryEventStore {
    async fn load(&self, stream: &StreamId) -> Result<Vec<RecordedEvent>, EventStoreError> {
        Ok(self.data().streams.get(stream).cloned().unwrap_or_default())
    }

    async fn append(&self, batch: AppendBatch) -> Result<Version, EventStoreError> {
        let mut data = self.data();
        if data.frozen.contains(&batch.stream.tenant) {
            return Err(EventStoreError::Frozen);
        }
        let actual = Version::INITIAL.advance(data.streams.get(&batch.stream).map_or(0, Vec::len));
        if actual != batch.expected {
            return Err(EventStoreError::Concurrency {
                expected: batch.expected,
                actual,
            });
        }
        let now = Utc::now();
        let mut version = actual;
        let tenant = batch.stream.tenant;
        let mut sequence = data.sequences.get(&tenant).copied().unwrap_or(0);
        let recorded: Vec<RecordedEvent> = batch
            .events
            .into_iter()
            .map(|event| {
                version = version.advance(1);
                sequence += 1;
                RecordedEvent {
                    stream: batch.stream.clone(),
                    version,
                    event_id: event.event_id,
                    event_type: event.event_type,
                    schema_version: event.schema_version,
                    payload: event.payload,
                    metadata: event.metadata,
                    author: self.node,
                    node_sequence: sequence,
                    recorded_at: now,
                }
            })
            .collect();
        data.sequences.insert(tenant, sequence);
        data.streams
            .entry(batch.stream)
            .or_default()
            .extend(recorded);
        data.outbox.extend(batch.outbox);
        Ok(version)
    }
}

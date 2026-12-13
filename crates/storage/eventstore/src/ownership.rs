//! Tabela `aggregate_owners`: agregado e nó dono atual. Muda só pelo evento
//! `OwnershipTransferred`.
//!
//! A posse nasce na primeira gravação do agregado. A transferência ainda não
//! está implementada.

use mandacaru_node::OwnershipLookup;
use sea_orm::{ConnectionTrait, EntityTrait};
use shared_kernel::{EventStoreError, NodeId, StreamId};

use crate::{
    entities::aggregate_owners,
    row::{bytes, db_error},
    store::SqlEventStore,
};

pub(crate) async fn owner(
    db: &impl ConnectionTrait,
    stream: &StreamId,
) -> Result<Option<NodeId>, EventStoreError> {
    aggregate_owners::Entity::find_by_id((
        stream.tenant.as_uuid(),
        stream.aggregate_type.clone(),
        stream.aggregate_id,
    ))
    .one(db)
    .await
    .map_err(db_error)?
    .map(|row| bytes(row.node_id, "node_id").map(NodeId::from_bytes))
    .transpose()
}

impl OwnershipLookup for SqlEventStore {
    async fn owner_of(&self, stream: &StreamId) -> Result<Option<NodeId>, EventStoreError> {
        owner(self.db(), stream).await
    }
}

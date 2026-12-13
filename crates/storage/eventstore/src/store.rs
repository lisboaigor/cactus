//! Tabela `events`: só inserção, único em (agregado, versão); só o nó dono grava
//! eventos novos do agregado; RLS por tenant na nuvem.
//!
//! Cada gravação é uma transação que começa travando a cabeça da cadeia do
//! (tenant, nó). Isso serializa as gravações do tenant neste nó, o que a cadeia
//! de hash exige de qualquer forma, e torna exatas as checagens de congelado,
//! posse e versão feitas depois.

use std::sync::Arc;

use chrono::Utc;
use mandacaru_node::{NodeIdentity, OwnershipDecision, decide};
use sea_orm::{
    ActiveValue::Set, ColumnTrait, ConnectionTrait, DatabaseConnection, EntityTrait, ExprTrait,
    QueryFilter, QueryOrder, QuerySelect, TransactionTrait, sea_query::Expr, sea_query::OnConflict,
};
use shared_kernel::{
    AppendBatch, EventStore, EventStoreError, NodeId, RecordedEvent, StreamId, TenantId, Version,
};

use crate::{
    chain::{ChainHash, ChainHead, SealedEvent, seal},
    entities::{aggregate_owners, chain_heads, events, frozen_tenants, outbox},
    row::{RowError, backend, bytes, db_error, from_row, to_i64, to_row, to_u64},
};

/// Event store sobre SeaORM: a conexão do nó e a chave com que ele sela o que grava.
#[derive(Debug, Clone)]
pub struct SqlEventStore {
    db: DatabaseConnection,
    identity: Arc<NodeIdentity>,
}

impl SqlEventStore {
    /// Store de um nó.
    #[must_use]
    pub fn new(db: DatabaseConnection, identity: Arc<NodeIdentity>) -> Self {
        Self { db, identity }
    }

    pub(crate) fn db(&self) -> &DatabaseConnection {
        &self.db
    }

    /// Os eventos selados que um nó gravou para o tenant depois de `after`, em
    /// ordem de sequência. É o que a replicação envia e o que se verifica com
    /// [`crate::verify_chain`].
    ///
    /// # Errors
    ///
    /// Falha do banco ou linha ilegível.
    pub async fn node_log(
        &self,
        tenant: TenantId,
        node: NodeId,
        after: u64,
        limit: u64,
    ) -> Result<Vec<SealedEvent>, EventStoreError> {
        events::Entity::find()
            .filter(events::Column::TenantId.eq(tenant.as_uuid()))
            .filter(events::Column::NodeId.eq(node.as_bytes().to_vec()))
            .filter(events::Column::NodeSeq.gt(to_i64(after, "node_seq")?))
            .order_by_asc(events::Column::NodeSeq)
            .limit(limit)
            .all(&self.db)
            .await
            .map_err(db_error)?
            .into_iter()
            .map(from_row)
            .collect()
    }
}

/// Se o banco já tem a cadeia de algum nó. No modo nó, um banco com log exige
/// a chave que o escreveu.
///
/// # Errors
///
/// Falha do banco.
pub async fn has_log(db: &DatabaseConnection) -> Result<bool, EventStoreError> {
    Ok(chain_heads::Entity::find()
        .one(db)
        .await
        .map_err(db_error)?
        .is_some())
}

/// Trava e lê a cabeça da cadeia do (tenant, nó).
///
/// A primeira instrução é uma escrita, o que pega o bloqueio de linha no
/// Postgres e o de escrita no SQLite antes de qualquer leitura.
async fn lock_head(
    tx: &impl ConnectionTrait,
    tenant: TenantId,
    node: NodeId,
) -> Result<ChainHead, EventStoreError> {
    let node_bytes = node.as_bytes().to_vec();
    chain_heads::Entity::insert(chain_heads::ActiveModel {
        tenant_id: Set(tenant.as_uuid()),
        node_id: Set(node_bytes.clone()),
        sequence: Set(0),
        hash: Set(ChainHash::GENESIS.0.to_vec()),
    })
    .on_conflict(
        OnConflict::columns([chain_heads::Column::TenantId, chain_heads::Column::NodeId])
            .do_nothing()
            .to_owned(),
    )
    .exec_without_returning(tx)
    .await
    .map_err(db_error)?;
    chain_heads::Entity::update_many()
        .col_expr(
            chain_heads::Column::Sequence,
            Expr::col(chain_heads::Column::Sequence).add(0),
        )
        .filter(chain_heads::Column::TenantId.eq(tenant.as_uuid()))
        .filter(chain_heads::Column::NodeId.eq(node_bytes.clone()))
        .exec(tx)
        .await
        .map_err(db_error)?;
    let row = chain_heads::Entity::find_by_id((tenant.as_uuid(), node_bytes))
        .one(tx)
        .await
        .map_err(db_error)?
        .ok_or_else(|| backend(RowError::Column("chain_heads")))?;
    Ok(ChainHead {
        tenant,
        node,
        sequence: to_u64(row.sequence, "sequence")?,
        hash: ChainHash(bytes(row.hash, "hash")?),
    })
}

/// Recusa se outro nó é o dono; registra este nó se o agregado é novo.
async fn claim(
    tx: &impl ConnectionTrait,
    stream: &StreamId,
    local: NodeId,
) -> Result<(), EventStoreError> {
    match decide(local, crate::ownership::owner(tx, stream).await?) {
        OwnershipDecision::Write => Ok(()),
        OwnershipDecision::Owner(owner) => Err(EventStoreError::NotOwner { owner }),
        OwnershipDecision::Claim => {
            aggregate_owners::Entity::insert(aggregate_owners::ActiveModel {
                tenant_id: Set(stream.tenant.as_uuid()),
                aggregate_type: Set(stream.aggregate_type.clone()),
                aggregate_id: Set(stream.aggregate_id),
                node_id: Set(local.as_bytes().to_vec()),
            })
            .exec_without_returning(tx)
            .await
            .map_err(db_error)?;
            Ok(())
        }
    }
}

async fn current_version(
    tx: &impl ConnectionTrait,
    stream: &StreamId,
) -> Result<Version, EventStoreError> {
    let max: Option<Option<i64>> = events::Entity::find()
        .select_only()
        .column_as(events::Column::Version.max(), "version")
        .filter(events::Column::TenantId.eq(stream.tenant.as_uuid()))
        .filter(events::Column::AggregateType.eq(stream.aggregate_type.as_str()))
        .filter(events::Column::AggregateId.eq(stream.aggregate_id))
        .into_tuple()
        .one(tx)
        .await
        .map_err(db_error)?;
    Ok(Version(to_u64(max.flatten().unwrap_or(0), "version")?))
}

/// Um lote que mistura tenants é erro de programação e não entra no banco.
#[derive(Debug, thiserror::Error)]
#[error("o lote mistura tenants")]
struct MixedTenants;

impl EventStore for SqlEventStore {
    async fn load(&self, stream: &StreamId) -> Result<Vec<RecordedEvent>, EventStoreError> {
        events::Entity::find()
            .filter(events::Column::TenantId.eq(stream.tenant.as_uuid()))
            .filter(events::Column::AggregateType.eq(stream.aggregate_type.as_str()))
            .filter(events::Column::AggregateId.eq(stream.aggregate_id))
            .order_by_asc(events::Column::Version)
            .all(&self.db)
            .await
            .map_err(db_error)?
            .into_iter()
            .map(|row| from_row(row).map(|sealed| sealed.event))
            .collect()
    }

    async fn append(&self, batch: AppendBatch) -> Result<Version, EventStoreError> {
        let tenant = batch.stream.tenant;
        if batch.events.iter().any(|e| e.metadata.tenant != tenant)
            || batch.outbox.iter().any(|m| m.tenant != tenant)
        {
            return Err(backend(MixedTenants));
        }
        let node = self.identity.node_id();
        let tx = self.db.begin().await.map_err(db_error)?;

        let mut head = lock_head(&tx, tenant, node).await?;
        if frozen_tenants::Entity::find_by_id(tenant.as_uuid())
            .one(&tx)
            .await
            .map_err(db_error)?
            .is_some()
        {
            return Err(EventStoreError::Frozen);
        }
        claim(&tx, &batch.stream, node).await?;
        let actual = current_version(&tx, &batch.stream).await?;
        if actual != batch.expected {
            return Err(EventStoreError::Concurrency {
                expected: batch.expected,
                actual,
            });
        }

        let now = Utc::now();
        let mut version = actual;
        for event in batch.events {
            version = version.advance(1);
            let (sealed, next) = seal(
                &self.identity,
                head,
                batch.stream.clone(),
                version,
                event,
                now,
            );
            head = next;
            events::Entity::insert(to_row(sealed)?)
                .exec_without_returning(&tx)
                .await
                .map_err(db_error)?;
        }
        chain_heads::Entity::update_many()
            .col_expr(
                chain_heads::Column::Sequence,
                Expr::value(to_i64(head.sequence, "sequence")?),
            )
            .col_expr(chain_heads::Column::Hash, Expr::value(head.hash.0.to_vec()))
            .filter(chain_heads::Column::TenantId.eq(tenant.as_uuid()))
            .filter(chain_heads::Column::NodeId.eq(node.as_bytes().to_vec()))
            .exec(&tx)
            .await
            .map_err(db_error)?;
        for message in batch.outbox {
            outbox::Entity::insert(outbox::ActiveModel {
                tenant_id: Set(tenant.as_uuid()),
                id: Set(message.id),
                topic: Set(message.topic),
                payload: Set(message.payload),
                created_at: Set(now.timestamp_micros()),
                delivered_at: Set(None),
            })
            .exec_without_returning(&tx)
            .await
            .map_err(db_error)?;
        }

        tx.commit().await.map_err(db_error)?;
        Ok(version)
    }
}

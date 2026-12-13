//! Tabela `outbox`: eventos de integração gravados na mesma transação e entregues pela fila.
//!
//! Lido sempre por tenant: nenhum job cruza tenants numa consulta.

use chrono::{DateTime, Utc};
use sea_orm::{
    ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, QuerySelect,
    sea_query::Expr,
};
use shared_kernel::{EventStoreError, OutboxMessage, TenantId};
use uuid::Uuid;

use crate::{entities::outbox, row::db_error};

/// Mensagens do tenant ainda não entregues, as mais antigas primeiro.
///
/// # Errors
///
/// Falha do banco.
pub async fn pending_messages(
    db: &DatabaseConnection,
    tenant: TenantId,
    limit: u64,
) -> Result<Vec<OutboxMessage>, EventStoreError> {
    Ok(outbox::Entity::find()
        .filter(outbox::Column::TenantId.eq(tenant.as_uuid()))
        .filter(outbox::Column::DeliveredAt.is_null())
        .order_by_asc(outbox::Column::CreatedAt)
        .order_by_asc(outbox::Column::Id)
        .limit(limit)
        .all(db)
        .await
        .map_err(db_error)?
        .into_iter()
        .map(|row| OutboxMessage {
            id: row.id,
            tenant,
            topic: row.topic,
            payload: row.payload,
        })
        .collect())
}

/// Marca a mensagem como entregue.
///
/// # Errors
///
/// Falha do banco.
pub async fn mark_delivered(
    db: &DatabaseConnection,
    tenant: TenantId,
    id: Uuid,
    at: DateTime<Utc>,
) -> Result<(), EventStoreError> {
    outbox::Entity::update_many()
        .col_expr(
            outbox::Column::DeliveredAt,
            Expr::value(at.timestamp_micros()),
        )
        .filter(outbox::Column::TenantId.eq(tenant.as_uuid()))
        .filter(outbox::Column::Id.eq(id))
        .exec(db)
        .await
        .map_err(db_error)?;
    Ok(())
}

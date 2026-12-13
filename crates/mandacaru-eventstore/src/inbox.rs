//! Tabela `inbox`: ids já processados, para consumidores idempotentes.

use chrono::{DateTime, Utc};
use sea_orm::{ActiveValue::Set, ConnectionTrait, EntityTrait, sea_query::OnConflict};
use shared_kernel::{EventStoreError, TenantId};
use uuid::Uuid;

use crate::{entities::inbox, row::db_error};

/// Registra que o consumidor processou a mensagem. Devolve `false` se já
/// estava registrada. Chame dentro da transação que aplica o efeito.
///
/// # Errors
///
/// Falha do banco.
pub async fn register_message(
    db: &impl ConnectionTrait,
    tenant: TenantId,
    consumer: &str,
    message: Uuid,
    at: DateTime<Utc>,
) -> Result<bool, EventStoreError> {
    let inserted = inbox::Entity::insert(inbox::ActiveModel {
        tenant_id: Set(tenant.as_uuid()),
        consumer: Set(consumer.to_owned()),
        message_id: Set(message),
        processed_at: Set(at.timestamp_micros()),
    })
    .on_conflict(
        OnConflict::columns([
            inbox::Column::TenantId,
            inbox::Column::Consumer,
            inbox::Column::MessageId,
        ])
        .do_nothing()
        .to_owned(),
    )
    .exec_without_returning(db)
    .await
    .map_err(db_error)?;
    Ok(inserted == 1)
}

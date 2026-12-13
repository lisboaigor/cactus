//! Estado "congelado" de um tenant: recusa escritas durante a troca de posse.

use sea_orm::{
    ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, ExprTrait, QueryFilter,
    TransactionTrait, sea_query::Expr, sea_query::OnConflict,
};
use shared_kernel::{EventStoreError, TenantId};

use crate::{
    entities::{chain_heads, frozen_tenants},
    row::db_error,
};

/// Congela as escritas do tenant. Ao voltar, nenhuma gravação está em curso:
/// a transação espera as que já travaram uma cabeça de cadeia.
///
/// # Errors
///
/// Falha do banco.
pub async fn freeze_tenant(
    db: &DatabaseConnection,
    tenant: TenantId,
) -> Result<(), EventStoreError> {
    let tx = db.begin().await.map_err(db_error)?;
    chain_heads::Entity::update_many()
        .col_expr(
            chain_heads::Column::Sequence,
            Expr::col(chain_heads::Column::Sequence).add(0),
        )
        .filter(chain_heads::Column::TenantId.eq(tenant.as_uuid()))
        .exec(&tx)
        .await
        .map_err(db_error)?;
    frozen_tenants::Entity::insert(frozen_tenants::ActiveModel {
        tenant_id: Set(tenant.as_uuid()),
    })
    .on_conflict(
        OnConflict::column(frozen_tenants::Column::TenantId)
            .do_nothing()
            .to_owned(),
    )
    .exec_without_returning(&tx)
    .await
    .map_err(db_error)?;
    tx.commit().await.map_err(db_error)
}

/// Libera as escritas do tenant.
///
/// # Errors
///
/// Falha do banco.
pub async fn unfreeze_tenant(
    db: &DatabaseConnection,
    tenant: TenantId,
) -> Result<(), EventStoreError> {
    frozen_tenants::Entity::delete_by_id(tenant.as_uuid())
        .exec(db)
        .await
        .map_err(db_error)?;
    Ok(())
}

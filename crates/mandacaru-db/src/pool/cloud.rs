//! Modo nuvem: Postgres compartilhado. Os ganchos after_connect, before_acquire
//! e after_release gravam e limpam `app.tenant_id`, como no finledger.
//!
//! O usuário da URL **não** pode ser superusuário, nem ter `BYPASSRLS`: os
//! dois ignoram as políticas. As migrations rodam com outro usuário, dono das
//! tabelas.

use std::time::Duration;

use mandacaru_tenancy::scope::current_tenant;
use sea_orm::{DatabaseConnection, SqlxPostgresConnector};
use sqlx::{PgConnection, postgres::PgPoolOptions};

use super::PoolError;

/// Grava na conexão o tenant do escopo atual; vazio quando não há escopo, e
/// então nenhuma política casa linha alguma.
async fn apply_tenant(conn: &mut PgConnection) -> Result<(), sqlx::Error> {
    let value = current_tenant()
        .map(|tenant| tenant.to_string())
        .unwrap_or_default();
    sqlx::query("SELECT set_config('app.tenant_id', $1, false)")
        .bind(value)
        .execute(conn)
        .await?;
    Ok(())
}

/// Abre o pool da célula.
///
/// Os dois primeiros ganchos são necessários: o sqlx só chama
/// `before_acquire` para conexão reaproveitada; a recém-criada passa apenas
/// por `after_connect`.
///
/// # Errors
///
/// URL que não é de Postgres, usuário que ignora a RLS ou falha ao conectar.
pub async fn connect_cloud(
    url: &str,
    max_connections: u32,
) -> Result<DatabaseConnection, PoolError> {
    if !(url.starts_with("postgres:") || url.starts_with("postgresql:")) {
        return Err(PoolError::UnsupportedUrl {
            expected: "postgres:",
        });
    }
    let pool = PgPoolOptions::new()
        .max_connections(max_connections)
        .acquire_timeout(Duration::from_secs(30))
        .after_connect(|conn, _| Box::pin(apply_tenant(conn)))
        .before_acquire(|conn, _| {
            Box::pin(async move {
                apply_tenant(conn).await?;
                Ok(true)
            })
        })
        .after_release(|conn, _| {
            Box::pin(async move {
                sqlx::query("SELECT set_config('app.tenant_id', '', false)")
                    .execute(conn)
                    .await?;
                Ok(true)
            })
        })
        .connect(url)
        .await?;
    let privileged: bool = sqlx::query_scalar(
        "SELECT rolsuper OR rolbypassrls FROM pg_roles WHERE rolname = current_user",
    )
    .fetch_one(&pool)
    .await?;
    if privileged {
        return Err(PoolError::PrivilegedRole);
    }
    Ok(SqlxPostgresConnector::from_sqlx_postgres_pool(pool))
}

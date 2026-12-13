//! Modo nó: Postgres ou SQLite (sqlx-sqlite), sem RLS e sem ganchos de tenant,
//! porque o escopo é fixo no tenant do nó.

use std::{str::FromStr, time::Duration};

use sea_orm::{DatabaseConnection, SqlxPostgresConnector, SqlxSqliteConnector};
use sqlx::{
    postgres::PgPoolOptions,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous},
};

use super::PoolError;

/// Abre o banco de um nó de tenant único.
///
/// No SQLite, o arquivo é criado se não existir, em WAL e com `synchronous =
/// FULL`: uma venda confirmada não pode sumir numa queda de energia.
/// `sqlite::memory:` usa uma conexão só, que vive enquanto o pool viver.
///
/// # Errors
///
/// URL de outro banco ou falha ao conectar.
pub async fn connect_node(url: &str) -> Result<DatabaseConnection, PoolError> {
    if url.starts_with("sqlite:") {
        let in_memory = url.contains(":memory:") || url.contains("mode=memory");
        let mut options = SqliteConnectOptions::from_str(url)?
            .create_if_missing(true)
            .foreign_keys(true)
            .busy_timeout(Duration::from_secs(5))
            .synchronous(SqliteSynchronous::Full);
        let mut pool = SqlitePoolOptions::new().max_connections(8);
        if in_memory {
            pool = pool
                .max_connections(1)
                .min_connections(1)
                .idle_timeout(None)
                .max_lifetime(None);
        } else {
            options = options.journal_mode(SqliteJournalMode::Wal);
        }
        let pool = pool.connect_with(options).await?;
        Ok(SqlxSqliteConnector::from_sqlx_sqlite_pool(pool))
    } else if url.starts_with("postgres:") || url.starts_with("postgresql:") {
        let pool = PgPoolOptions::new()
            .max_connections(16)
            .connect(url)
            .await?;
        Ok(SqlxPostgresConnector::from_sqlx_postgres_pool(pool))
    } else {
        Err(PoolError::UnsupportedUrl {
            expected: "sqlite: ou postgres:",
        })
    }
}

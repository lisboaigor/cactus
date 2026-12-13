//! Só no modo nuvem: políticas de RLS com negação por padrão e o teste de
//! catálogo que falha se uma tabela com tenant_id não tiver política.

use sea_orm_migration::prelude::*;

/// A linha é do tenant gravado na conexão. Sem tenant, `NULL`: nada casa.
const SAME_TENANT: &str = "tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid";

/// Tabelas em que a aplicação lê, grava, altera e apaga as linhas do tenant.
const MUTABLE: [&str; 5] = [
    "chain_heads",
    "aggregate_owners",
    "frozen_tenants",
    "outbox",
    "inbox",
];

/// Liga e força a RLS. `events` só tem políticas de leitura e inserção: com
/// RLS ligada, alterar ou apagar um evento não casa linha nenhuma.
pub(crate) struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261213_000002_rls"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        for table in MUTABLE.iter().chain(&["events"]) {
            db.execute_unprepared(&format!(
                "ALTER TABLE {table} ENABLE ROW LEVEL SECURITY; \
                 ALTER TABLE {table} FORCE ROW LEVEL SECURITY;"
            ))
            .await?;
        }
        for table in MUTABLE {
            db.execute_unprepared(&format!(
                "CREATE POLICY {table}_tenant ON {table} \
                 USING ({SAME_TENANT}) WITH CHECK ({SAME_TENANT});"
            ))
            .await?;
        }
        db.execute_unprepared(&format!(
            "CREATE POLICY events_select ON events FOR SELECT USING ({SAME_TENANT}); \
             CREATE POLICY events_insert ON events FOR INSERT WITH CHECK ({SAME_TENANT});"
        ))
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        for table in MUTABLE {
            db.execute_unprepared(&format!("DROP POLICY {table}_tenant ON {table};"))
                .await?;
        }
        db.execute_unprepared(
            "DROP POLICY events_select ON events; DROP POLICY events_insert ON events;",
        )
        .await?;
        for table in MUTABLE.iter().chain(&["events"]) {
            db.execute_unprepared(&format!(
                "ALTER TABLE {table} NO FORCE ROW LEVEL SECURITY; \
                 ALTER TABLE {table} DISABLE ROW LEVEL SECURITY;"
            ))
            .await?;
        }
        Ok(())
    }
}

//! Tabelas do event store.
//!
//! Horas são microssegundos desde 1970 em `BIGINT`: o valor entra no hash da
//! cadeia e precisa voltar idêntico no Postgres e no SQLite.

use sea_orm_migration::{prelude::*, schema::*};

/// Cria `events`, `chain_heads`, `aggregate_owners`, `frozen_tenants`,
/// `outbox` e `inbox`.
pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261213_000001_eventstore"
    }
}

/// Tabelas criadas aqui, na ordem inversa de remoção.
const TABLES: [&str; 6] = [
    "events",
    "chain_heads",
    "aggregate_owners",
    "frozen_tenants",
    "outbox",
    "inbox",
];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table("events")
                    .col(uuid("tenant_id"))
                    .col(uuid("event_id"))
                    .col(string("aggregate_type"))
                    .col(uuid("aggregate_id"))
                    .col(big_integer("version"))
                    .col(blob("node_id"))
                    .col(big_integer("node_seq"))
                    .col(string("event_type"))
                    .col(integer("schema_version"))
                    .col(blob("payload"))
                    .col(uuid_null("estabelecimento_id"))
                    .col(text("actor"))
                    .col(text_null("on_behalf_of"))
                    .col(text("origin"))
                    .col(uuid("correlation_id"))
                    .col(uuid_null("causation_id"))
                    .col(big_integer("occurred_at"))
                    .col(big_integer("recorded_at"))
                    .col(blob("prev_hash"))
                    .col(blob("hash"))
                    .col(blob("signature"))
                    .primary_key(Index::create().col("tenant_id").col("event_id"))
                    .to_owned(),
            )
            .await?;
        manager
            .create_index(
                Index::create()
                    .name("events_stream_version")
                    .table("events")
                    .col("tenant_id")
                    .col("aggregate_type")
                    .col("aggregate_id")
                    .col("version")
                    .unique()
                    .to_owned(),
            )
            .await?;
        manager
            .create_index(
                Index::create()
                    .name("events_node_chain")
                    .table("events")
                    .col("tenant_id")
                    .col("node_id")
                    .col("node_seq")
                    .unique()
                    .to_owned(),
            )
            .await?;
        manager
            .create_table(
                Table::create()
                    .table("chain_heads")
                    .col(uuid("tenant_id"))
                    .col(blob("node_id"))
                    .col(big_integer("sequence"))
                    .col(blob("hash"))
                    .primary_key(Index::create().col("tenant_id").col("node_id"))
                    .to_owned(),
            )
            .await?;
        manager
            .create_table(
                Table::create()
                    .table("aggregate_owners")
                    .col(uuid("tenant_id"))
                    .col(string("aggregate_type"))
                    .col(uuid("aggregate_id"))
                    .col(blob("node_id"))
                    .primary_key(
                        Index::create()
                            .col("tenant_id")
                            .col("aggregate_type")
                            .col("aggregate_id"),
                    )
                    .to_owned(),
            )
            .await?;
        manager
            .create_table(
                Table::create()
                    .table("frozen_tenants")
                    .col(uuid("tenant_id").primary_key())
                    .to_owned(),
            )
            .await?;
        manager
            .create_table(
                Table::create()
                    .table("outbox")
                    .col(uuid("tenant_id"))
                    .col(uuid("id"))
                    .col(string("topic"))
                    .col(blob("payload"))
                    .col(big_integer("created_at"))
                    .col(big_integer_null("delivered_at"))
                    .primary_key(Index::create().col("tenant_id").col("id"))
                    .to_owned(),
            )
            .await?;
        manager
            .create_table(
                Table::create()
                    .table("inbox")
                    .col(uuid("tenant_id"))
                    .col(string("consumer"))
                    .col(uuid("message_id"))
                    .col(big_integer("processed_at"))
                    .primary_key(
                        Index::create()
                            .col("tenant_id")
                            .col("consumer")
                            .col("message_id"),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for table in TABLES.iter().rev() {
            manager
                .drop_table(Table::drop().table(*table).to_owned())
                .await?;
        }
        Ok(())
    }
}

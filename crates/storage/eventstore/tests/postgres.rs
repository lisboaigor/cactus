//! O event store numa célula: Postgres com RLS. Precisa de Docker ou Podman:
//!
//! ```sh
//! DOCKER_HOST=unix://$(podman machine inspect --format '{{.ConnectionInfo.PodmanSocket.Path}}') \
//!   cargo test -p mandacaru-eventstore --test postgres -- --ignored
//! ```

// Os helpers fora de `#[test]` também são só de teste.
#![allow(clippy::unwrap_used)]

mod support;

use mandacaru_db::{PoolError, connect_cloud, connect_node, migrate_cloud};
use mandacaru_eventstore::{ChainHead, verify_chain};
use mandacaru_node::NodeIdentity;
use mandacaru_tenancy::scope::with_tenant;
use sea_orm::{ConnectionTrait, DatabaseConnection};
use shared_kernel::{EventStore, EventStoreError, TenantId, Version};
use support::{batch, store, stream};
use testcontainers_modules::{
    postgres::Postgres,
    testcontainers::{ContainerAsync, ImageExt, runners::AsyncRunner},
};

/// Sobe o banco, migra como dono e devolve o pool da aplicação, sem privilégio.
async fn cell() -> (ContainerAsync<Postgres>, DatabaseConnection) {
    let container = Postgres::default()
        .with_tag("16-alpine")
        .start()
        .await
        .unwrap();
    let port = container.get_host_port_ipv4(5432).await.unwrap();
    let owner = connect_node(&format!(
        "postgres://postgres:postgres@127.0.0.1:{port}/postgres"
    ))
    .await
    .unwrap();
    migrate_cloud(&owner).await.unwrap();
    owner
        .execute_unprepared(
            "CREATE ROLE app LOGIN PASSWORD 'app'; \
             GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO app;",
        )
        .await
        .unwrap();
    // O pool da nuvem recusa quem ignora a RLS.
    let refused = connect_cloud(
        &format!("postgres://postgres:postgres@127.0.0.1:{port}/postgres"),
        1,
    )
    .await;
    assert!(matches!(refused, Err(PoolError::PrivilegedRole)));
    // Duas conexões: os testes passam por conexão nova e por reaproveitada.
    let app = connect_cloud(&format!("postgres://app:app@127.0.0.1:{port}/postgres"), 2)
        .await
        .unwrap();
    (container, app)
}

#[tokio::test]
#[ignore = "precisa de Docker ou Podman"]
async fn rls_isolates_tenants_and_the_log_only_grows() {
    let (_container, db) = cell().await;
    let store = store(&db, 1);
    let node = NodeIdentity::from_seed([1; 32]).node_id();
    let (first, second) = (TenantId::new(), TenantId::new());
    let a = stream(first);

    let version = with_tenant(first, store.append(batch(&a, 0, 2))).await;
    assert_eq!(version.unwrap(), Version(2));

    let log = with_tenant(first, store.node_log(first, node, 0, 100))
        .await
        .unwrap();
    verify_chain(ChainHead::genesis(first, node), &log).unwrap();

    // Outro tenant e sem tenant: a RLS não mostra nada, mesmo pedindo o fluxo.
    assert!(
        with_tenant(second, store.load(&a))
            .await
            .unwrap()
            .is_empty()
    );
    assert!(store.load(&a).await.unwrap().is_empty());

    // E não deixa gravar no fluxo de outro tenant.
    let intruder = with_tenant(second, store.append(batch(&a, 2, 1))).await;
    assert!(matches!(intruder, Err(EventStoreError::Backend(_))));

    // Nem o próprio tenant altera ou apaga um evento.
    for sql in ["UPDATE events SET payload = ''", "DELETE FROM events"] {
        let result = with_tenant(first, db.execute_unprepared(sql))
            .await
            .unwrap();
        assert_eq!(result.rows_affected(), 0, "{sql}");
    }
    assert_eq!(with_tenant(first, store.load(&a)).await.unwrap().len(), 2);
}

#[tokio::test]
#[ignore = "precisa de Docker ou Podman"]
async fn every_table_with_tenant_id_forces_rls() {
    let (_container, db) = cell().await;
    let rows = db
        .query_all_raw(sea_orm::Statement::from_string(
            sea_orm::DbBackend::Postgres,
            "SELECT c.relname FROM pg_class c \
             JOIN pg_namespace n ON n.oid = c.relnamespace \
             JOIN pg_attribute a ON a.attrelid = c.oid AND a.attname = 'tenant_id' \
             WHERE n.nspname = 'public' AND c.relkind = 'r' \
             AND NOT (c.relrowsecurity AND c.relforcerowsecurity)",
        ))
        .await
        .unwrap();
    let without_rls: Vec<String> = rows
        .iter()
        .map(|row| row.try_get("", "relname").unwrap())
        .collect();
    assert!(without_rls.is_empty(), "tabelas sem RLS: {without_rls:?}");
}

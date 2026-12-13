//! O event store num nó SQLite.

// Os helpers fora de `#[test]` também são só de teste.
#![allow(clippy::unwrap_used)]

mod support;

use chrono::Utc;
use mandacaru_db::{DatabaseConnection, connect_node, migrate_node};
use mandacaru_eventstore::{
    ChainHead, freeze_tenant, mark_delivered, pending_messages, register_message, unfreeze_tenant,
    verify_chain,
};
use mandacaru_node::{NodeIdentity, OwnershipLookup};
use shared_kernel::{EventStore, EventStoreError, TenantId, Version};
use support::{batch, store, stream};
use uuid::Uuid;

async fn memory() -> DatabaseConnection {
    let db = connect_node("sqlite::memory:").await.unwrap();
    migrate_node(&db).await.unwrap();
    db
}

#[tokio::test]
async fn appends_loads_and_stored_chain_verifies() {
    let db = memory().await;
    let store = store(&db, 1);
    let node = NodeIdentity::from_seed([1; 32]).node_id();
    let tenant = TenantId::new();
    let (a, b) = (stream(tenant), stream(tenant));

    assert_eq!(store.append(batch(&a, 0, 2)).await.unwrap(), Version(2));
    assert_eq!(store.append(batch(&b, 0, 1)).await.unwrap(), Version(1));
    assert_eq!(store.append(batch(&a, 2, 1)).await.unwrap(), Version(3));

    let events = store.load(&a).await.unwrap();
    assert_eq!(events.len(), 3);
    assert_eq!(events[2].node_sequence, 4);
    assert_eq!(store.owner_of(&a).await.unwrap(), Some(node));

    // Prova que o que volta do banco é byte a byte o que foi assinado.
    let log = store.node_log(tenant, node, 0, 100).await.unwrap();
    let head = verify_chain(ChainHead::genesis(tenant, node), &log).unwrap();
    assert_eq!(head.sequence, 4);
}

#[tokio::test]
async fn each_tenant_has_its_own_chain() {
    let db = memory().await;
    let store = store(&db, 1);
    let node = NodeIdentity::from_seed([1; 32]).node_id();
    let (first, second) = (TenantId::new(), TenantId::new());

    store.append(batch(&stream(first), 0, 1)).await.unwrap();
    store.append(batch(&stream(second), 0, 1)).await.unwrap();
    store.append(batch(&stream(first), 0, 1)).await.unwrap();

    let log = store.node_log(first, node, 0, 100).await.unwrap();
    let head = verify_chain(ChainHead::genesis(first, node), &log).unwrap();
    assert_eq!(head.sequence, 2);
}

#[tokio::test]
async fn version_conflict_writes_nothing() {
    let db = memory().await;
    let store = store(&db, 1);
    let tenant = TenantId::new();
    let a = stream(tenant);
    store.append(batch(&a, 0, 1)).await.unwrap();

    let error = store.append(batch(&a, 0, 1)).await.unwrap_err();
    assert!(matches!(
        error,
        EventStoreError::Concurrency {
            expected: Version(0),
            actual: Version(1)
        }
    ));
    assert_eq!(store.load(&a).await.unwrap().len(), 1);
    assert_eq!(pending_messages(&db, tenant, 10).await.unwrap().len(), 1);
}

#[tokio::test]
async fn another_node_cannot_write_a_foreign_aggregate() {
    let db = memory().await;
    let owner_store = store(&db, 1);
    let other_store = store(&db, 2);
    let a = stream(TenantId::new());
    owner_store.append(batch(&a, 0, 1)).await.unwrap();

    let error = other_store.append(batch(&a, 1, 1)).await.unwrap_err();
    let owner = NodeIdentity::from_seed([1; 32]).node_id();
    assert!(matches!(error, EventStoreError::NotOwner { owner: o } if o == owner));
}

#[tokio::test]
async fn frozen_tenant_rejects_writes() {
    let db = memory().await;
    let store = store(&db, 1);
    let tenant = TenantId::new();
    let a = stream(tenant);

    freeze_tenant(&db, tenant).await.unwrap();
    assert!(matches!(
        store.append(batch(&a, 0, 1)).await,
        Err(EventStoreError::Frozen)
    ));
    unfreeze_tenant(&db, tenant).await.unwrap();
    assert!(store.append(batch(&a, 0, 1)).await.is_ok());
}

#[tokio::test]
async fn delivered_outbox_leaves_queue_and_inbox_ignores_repeats() {
    let db = memory().await;
    let store = store(&db, 1);
    let tenant = TenantId::new();
    store.append(batch(&stream(tenant), 0, 1)).await.unwrap();

    let message = pending_messages(&db, tenant, 10).await.unwrap().remove(0);
    mark_delivered(&db, tenant, message.id, Utc::now())
        .await
        .unwrap();
    assert!(pending_messages(&db, tenant, 10).await.unwrap().is_empty());

    let id = Uuid::now_v7();
    let first = register_message(&db, tenant, "estoque", id, Utc::now()).await;
    let again = register_message(&db, tenant, "estoque", id, Utc::now()).await;
    assert!(first.unwrap());
    assert!(!again.unwrap());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_appends_to_a_file_keep_the_chain() {
    let path = std::env::temp_dir().join(format!("mandacaru-{}.db", Uuid::now_v7()));
    let db = connect_node(&format!("sqlite://{}", path.display()))
        .await
        .unwrap();
    migrate_node(&db).await.unwrap();
    let store = store(&db, 1);
    let tenant = TenantId::new();

    let tasks: Vec<_> = (0..20)
        .map(|_| {
            let store = store.clone();
            let stream = stream(tenant);
            tokio::spawn(async move { store.append(batch(&stream, 0, 1)).await })
        })
        .collect();
    for task in tasks {
        task.await.unwrap().unwrap();
    }

    let node = NodeIdentity::from_seed([1; 32]).node_id();
    let log = store.node_log(tenant, node, 0, 100).await.unwrap();
    let head = verify_chain(ChainHead::genesis(tenant, node), &log).unwrap();
    assert_eq!(head.sequence, 20);

    db.close().await.unwrap();
    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
    }
}

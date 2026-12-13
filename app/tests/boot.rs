//! O boot do nó, sem HTTP e por HTTP.

// Os helpers fora de `#[test]` também são só de teste.
#![allow(clippy::unwrap_used)]

use std::{net::IpAddr, path::PathBuf};

use app::{
    bootstrap::{BootError, boot},
    config::Settings,
};
use laravel::{Application, prelude::Router, testing::MakesHttpRequests};
use mandacaru_node::NodeIdentity;
use shared_kernel::{
    Actor, AppendBatch, CellId, DeploymentMode, EventId, EventMetadata, EventStore, NewEvent,
    Origin, StreamId, TenantId, Version,
};
use uuid::Uuid;

/// Pasta nova por teste.
fn scratch() -> PathBuf {
    std::env::temp_dir().join(format!("mandacaru-boot-{}", Uuid::now_v7()))
}

fn node_settings(dir: &std::path::Path) -> Settings {
    Settings {
        mode: DeploymentMode::Node {
            tenant: TenantId::new(),
        },
        database_url: format!("sqlite://{}/dados/mandacaru.db", dir.display()),
        key_file: dir.join("chave/node.key"),
        max_connections: 4,
    }
}

fn one_event(tenant: TenantId) -> AppendBatch {
    AppendBatch {
        stream: StreamId {
            tenant,
            aggregate_type: "test.Aggregate".into(),
            aggregate_id: Uuid::now_v7(),
        },
        expected: Version::INITIAL,
        events: vec![NewEvent {
            event_id: EventId::new(),
            event_type: "test.Happened".into(),
            schema_version: 1,
            payload: b"{}".to_vec(),
            metadata: EventMetadata {
                tenant,
                estabelecimento: None,
                actor: Actor::System("test".into()),
                on_behalf_of: None,
                origin: Origin::Job,
                correlation_id: Uuid::now_v7(),
                causation_id: None,
                occurred_at: chrono::Utc::now(),
            },
        }],
        outbox: Vec::new(),
    }
}

#[tokio::test]
async fn new_node_generates_the_key_and_reuses_it() {
    let dir = scratch();
    let settings = node_settings(&dir);

    let first = boot(&settings).await.unwrap();
    let id = first.config.node_id;
    first.db.close().await.unwrap();
    let second = boot(&settings).await.unwrap();
    assert_eq!(second.config.node_id, id);

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&settings.key_file)
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
async fn node_with_a_log_does_not_generate_another_key() {
    let dir = scratch();
    let settings = node_settings(&dir);
    let tenant = settings.mode.fixed_tenant().unwrap();

    let node = boot(&settings).await.unwrap();
    node.store.append(one_event(tenant)).await.unwrap();
    node.db.close().await.unwrap();
    std::fs::remove_file(&settings.key_file).unwrap();

    assert!(matches!(
        boot(&settings).await,
        Err(BootError::KeyMissing(_))
    ));
    assert!(!settings.key_file.exists());

    // Restaurada a chave, o nó volta.
    let seed = NodeIdentity::from_seed([3; 32]).to_seed();
    std::fs::write(&settings.key_file, seed).unwrap();
    assert!(boot(&settings).await.is_ok());
    std::fs::remove_dir_all(dir).unwrap();
}

fn node_app() -> Application {
    let dir = scratch();
    let key = dir.join("node.key");
    app::testing::configure()
        .with_envs([
            ("MANDACARU_MODE", "node".to_owned()),
            ("MANDACARU_TENANT", TENANT.to_owned()),
            ("MANDACARU_DATABASE_URL", "sqlite::memory:".to_owned()),
            ("MANDACARU_NODE_KEY_FILE", key.display().to_string()),
        ])
        .create()
}

const TENANT: &str = "01937e2a-0000-7000-8000-000000000001";

#[laravel::test(app = node_app)]
async fn node_answers_inside_its_tenant_scope(app: Application) {
    app.get("/up").await.assert_ok();
    let response = app.get("/v1/node").await;
    response.assert_ok().assert_see(TENANT);
}

#[laravel::test(app = node_app)]
async fn without_authentication_the_node_serves_only_loopback(app: Application) {
    let remote: IpAddr = [192, 168, 0, 10].into();
    app.get("/v1/node")
        .with_ip(remote)
        .await
        .assert_forbidden()
        .assert_header("content-type", "application/problem+json");
}

#[laravel::test(app = node_app)]
async fn framework_errors_are_problem_details(app: Application) {
    app.get("/v1/nao-existe")
        .await
        .assert_not_found()
        .assert_header("content-type", "application/problem+json")
        .assert_header("cache-control", "no-store")
        .assert_see("about:blank");
    app.post("/v1/node")
        .await
        .assert_status(405)
        .assert_header("content-type", "application/problem+json")
        .assert_header_contains("allow", "GET");
}

fn cloud_config_without_database() -> Settings {
    Settings {
        mode: DeploymentMode::Cloud {
            cell: CellId::new(),
        },
        database_url: "sqlite::memory:".into(),
        key_file: scratch().join("node.key"),
        max_connections: 1,
    }
}

#[tokio::test]
async fn cloud_does_not_boot_with_sqlite() {
    let result = boot(&cloud_config_without_database()).await;
    assert!(matches!(result, Err(BootError::Pool(_))));
}

fn panicking_app() -> Application {
    app::testing::configure()
        .with_routing(|routing, _| {
            routing.api(|route: &mut Router| {
                route.get("/panic", explode);
            });
        })
        .with_envs([
            ("MANDACARU_MODE", "node".to_owned()),
            ("MANDACARU_TENANT", TENANT.to_owned()),
            ("MANDACARU_DATABASE_URL", "sqlite::memory:".to_owned()),
            (
                "MANDACARU_NODE_KEY_FILE",
                scratch().join("node.key").display().to_string(),
            ),
        ])
        .create()
}

#[allow(clippy::panic)]
async fn explode() -> &'static str {
    panic!("senha do banco: segredo")
}

#[laravel::test(app = panicking_app)]
async fn panics_are_problem_details_without_the_message(app: Application) {
    app.get("/v1/panic")
        .await
        .assert_status(500)
        .assert_header("content-type", "application/problem+json")
        .assert_dont_see("segredo");
}

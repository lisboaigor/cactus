//! Um agregado de exemplo de ponta a ponta: decider puro, carga e gravação
//! pelas funções do repositório e o event store em memória.

use chrono::Utc;
use mandacaru_testkit::{FixedClock, InMemoryEventStore, assert_decides, assert_rejects};
use serde::{Deserialize, Serialize};
use shared_kernel::{
    Actor, Aggregate, Clock, DomainEvent, ExecutionContext, NodeId, OutboxMessage, RepositoryError,
    TenantId, Version, append, load,
};
use uuid::Uuid;

/// Uma conta simples: aberta, com saldo que não pode ficar negativo.
struct Conta;

#[derive(Debug, Default, PartialEq)]
enum ContaState {
    #[default]
    Inexistente,
    Aberta {
        saldo: i64,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
enum ContaEvent {
    Aberta,
    Depositado { valor: i64 },
    Sacado { valor: i64 },
}

impl DomainEvent for ContaEvent {
    fn event_type(&self) -> &'static str {
        match self {
            Self::Aberta => "test.ContaAberta",
            Self::Depositado { .. } => "test.Depositado",
            Self::Sacado { .. } => "test.Sacado",
        }
    }
}

enum ContaCommand {
    Abrir,
    Depositar(i64),
    Sacar(i64),
}

#[derive(Debug, PartialEq, thiserror::Error)]
enum ContaError {
    #[error("conta já existe")]
    JaExiste,
    #[error("conta não existe")]
    NaoExiste,
    #[error("saldo insuficiente")]
    SaldoInsuficiente,
}

impl Aggregate for Conta {
    const TYPE: &'static str = "test.Conta";
    type State = ContaState;
    type Command = ContaCommand;
    type Event = ContaEvent;
    type Error = ContaError;

    fn decide(state: &ContaState, command: &ContaCommand) -> Result<Vec<ContaEvent>, ContaError> {
        match (state, command) {
            (ContaState::Inexistente, ContaCommand::Abrir) => Ok(vec![ContaEvent::Aberta]),
            (ContaState::Aberta { .. }, ContaCommand::Abrir) => Err(ContaError::JaExiste),
            (ContaState::Inexistente, _) => Err(ContaError::NaoExiste),
            (ContaState::Aberta { .. }, ContaCommand::Depositar(valor)) => {
                Ok(vec![ContaEvent::Depositado { valor: *valor }])
            }
            (ContaState::Aberta { saldo }, ContaCommand::Sacar(valor)) if valor > saldo => {
                Err(ContaError::SaldoInsuficiente)
            }
            (ContaState::Aberta { .. }, ContaCommand::Sacar(valor)) => {
                Ok(vec![ContaEvent::Sacado { valor: *valor }])
            }
        }
    }

    fn evolve(state: ContaState, event: &ContaEvent) -> ContaState {
        match (state, event) {
            (_, ContaEvent::Aberta) => ContaState::Aberta { saldo: 0 },
            (ContaState::Aberta { saldo }, ContaEvent::Depositado { valor }) => {
                ContaState::Aberta {
                    saldo: saldo + valor,
                }
            }
            (ContaState::Aberta { saldo }, ContaEvent::Sacado { valor }) => ContaState::Aberta {
                saldo: saldo - valor,
            },
            (state, _) => state,
        }
    }
}

#[test]
fn decides_and_rejects_without_infrastructure() {
    assert_decides::<Conta>(&[], &ContaCommand::Abrir, &[ContaEvent::Aberta]);
    assert_decides::<Conta>(
        &[ContaEvent::Aberta, ContaEvent::Depositado { valor: 10 }],
        &ContaCommand::Sacar(10),
        &[ContaEvent::Sacado { valor: 10 }],
    );
    assert_rejects::<Conta>(&[ContaEvent::Aberta], &ContaCommand::Sacar(1), |e| {
        *e == ContaError::SaldoInsuficiente
    });
    assert_rejects::<Conta>(&[], &ContaCommand::Depositar(1), |e| {
        *e == ContaError::NaoExiste
    });
}

#[tokio::test]
async fn loads_decides_and_appends() {
    let store = InMemoryEventStore::new(NodeId::from_bytes([1; 32]));
    let clock = FixedClock(Utc::now());
    let ctx = ExecutionContext::new(TenantId::new(), Actor::System("test".into()));
    let id = Uuid::now_v7();

    for command in [
        ContaCommand::Abrir,
        ContaCommand::Depositar(50),
        ContaCommand::Sacar(20),
    ] {
        let current = load::<Conta>(&store, ctx.tenant, id).await.unwrap();
        let events = Conta::decide(&current.state, &command).unwrap();
        append::<Conta>(
            &store,
            &ctx,
            clock.now(),
            id,
            current.version,
            &events,
            vec![],
        )
        .await
        .unwrap();
    }

    let current = load::<Conta>(&store, ctx.tenant, id).await.unwrap();
    assert_eq!(current.state, ContaState::Aberta { saldo: 30 });
    assert_eq!(current.version, Version(3));
}

#[tokio::test]
async fn stale_version_is_a_conflict() {
    let store = InMemoryEventStore::new(NodeId::from_bytes([1; 32]));
    let ctx = ExecutionContext::new(TenantId::new(), Actor::System("test".into()));
    let id = Uuid::now_v7();
    let now = Utc::now();

    append::<Conta>(
        &store,
        &ctx,
        now,
        id,
        Version(0),
        &[ContaEvent::Aberta],
        vec![],
    )
    .await
    .unwrap();
    let error = append::<Conta>(
        &store,
        &ctx,
        now,
        id,
        Version(0),
        &[ContaEvent::Aberta],
        vec![],
    )
    .await
    .unwrap_err();
    assert!(matches!(error, RepositoryError::Concurrency { .. }));
}

#[tokio::test]
async fn outbox_is_appended_and_frozen_tenant_rejects() {
    let store = InMemoryEventStore::new(NodeId::from_bytes([1; 32]));
    let ctx = ExecutionContext::new(TenantId::new(), Actor::System("test".into()));
    let id = Uuid::now_v7();
    let now = Utc::now();
    let message = OutboxMessage {
        id: Uuid::now_v7(),
        tenant: ctx.tenant,
        topic: "test.ContaAberta".into(),
        payload: b"{}".to_vec(),
    };

    append::<Conta>(
        &store,
        &ctx,
        now,
        id,
        Version(0),
        &[ContaEvent::Aberta],
        vec![message.clone()],
    )
    .await
    .unwrap();
    assert_eq!(store.outbox(), vec![message]);

    store.set_frozen(ctx.tenant, true);
    let error = append::<Conta>(
        &store,
        &ctx,
        now,
        id,
        Version(1),
        &[ContaEvent::Depositado { valor: 1 }],
        vec![],
    )
    .await
    .unwrap_err();
    assert!(matches!(error, RepositoryError::Frozen));
}

//! Núcleo compartilhado: tipos e contratos que todo contexto delimitado usa.
//!
//! Não depende de nenhum outro crate do Mandacaru nem de framework. Contém só o
//! que é estável e universal; regra de um módulo fica no módulo.
//!
//! - **Domínio:** [`Aggregate`] (funções puras `decide`/`evolve`), [`DomainEvent`], [`EventEnvelope`], ids
//!   tipados, [`Dinheiro`], [`Cpf`], [`Cnpj`], [`Quantidade`] e [`DomainError`].
//! - **Aplicação:** [`Message`], [`Handler`] e [`dispatch`], [`ExecutionContext`],
//!   validação, paginação, [`ApplicationError`] e as portas genéricas
//!   ([`EventStore`], [`Clock`], [`IdGenerator`]) com [`load`] e [`append`].

pub mod application;
pub mod domain;

/// Reexportações usadas pelas macros deste crate.
#[doc(hidden)]
pub mod __private {
    pub use serde;
    pub use uuid;
}

pub use application::{
    bus::{Handler, Message, Unchecked, dispatch},
    context::{ExecutionContext, IdempotencyKey},
    deployment::DeploymentMode,
    errors::ApplicationError,
    pagination::{MAX_PAGE_SIZE, Page, PageRequest},
    ports::{
        clock::{Clock, SystemClock},
        event_store::{
            AppendBatch, EventStore, EventStoreError, NewEvent, RecordedEvent, StreamId,
        },
        id_generator::{IdGenerator, UuidV7Generator},
        outbox::OutboxMessage,
        repository::{Loaded, RepositoryError, append, load, stream_of},
    },
    validation::{Rules, ValidationFailure, ValidationFailures},
};
pub use domain::{
    aggregate::{Aggregate, Version, evolve_all, fold},
    errors::DomainError,
    event::{Actor, DomainEvent, EventEnvelope, EventId, EventMetadata, OnBehalfOf, Origin},
    ids::{CellId, DeviceId, EstabelecimentoId, NodeId, TenantId, UserId},
    value_objects::{
        dinheiro::{Dinheiro, DinheiroError, Moeda},
        documento::{Cnpj, Cpf, DocumentoError},
        quantidade::{Quantidade, QuantidadeError, Unidade},
    },
};

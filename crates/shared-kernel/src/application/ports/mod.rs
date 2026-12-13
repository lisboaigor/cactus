//! Portas genéricas (Ports and Adapters). Os adaptadores ficam em
//! `mandacaru-eventstore`, `mandacaru-db`, `mandacaru-testkit` e no `infrastructure`
//! de cada módulo.

pub mod clock;
pub mod event_store;
pub mod id_generator;
pub mod outbox;
pub mod repository;

//! Apoio a testes: adaptadores em memória das portas e asserções sobre
//! agregados no formato dado eventos, quando comando, então eventos.

pub mod in_memory;
pub mod scenario;

pub use in_memory::{FixedClock, InMemoryEventStore};
pub use scenario::{assert_decides, assert_rejects};

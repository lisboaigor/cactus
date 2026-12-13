//! Ancoragem do log no Bitcoin via OpenTimestamps.
//!
//! Só o hash sai do nó; nenhum dado de negócio vai para a cadeia, sem token e
//! sem custo para o cliente.

pub mod merkle;
pub mod proof;
pub mod scheduler;
pub mod timestamping;

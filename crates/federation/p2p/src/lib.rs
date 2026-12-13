//! Federação P2P entre nós (iroh). Nós não usam token: autenticam-se pela chave
//! pública, conferida na lista assinada do tenant ou numa delegação válida.
//!
//! Fases: replicação entre nós do mesmo tenant primeiro; malha entre empresas depois.

pub mod discovery;
pub mod relay;
pub mod replication;
pub mod streams;
pub mod transport;

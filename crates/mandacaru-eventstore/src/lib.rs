//! Adaptador das portas de event sourcing do shared-kernel sobre SeaORM 2.
//!
//! Cada nó mantém a sua cadeia: todo evento leva o nó autor, a sequência do nó,
//! o hash do evento anterior dele e a assinatura da sua chave. Interface do
//! pharos-es como referência, sem depender dele.

pub mod anchors;
pub mod chain;
pub mod crypto_shredding;
mod entities;
pub mod export;
pub mod freeze;
pub mod inbox;
pub mod outbox;
pub mod ownership;
pub mod peer_cursors;
pub mod projections;
mod row;
pub mod snapshots;
pub mod store;
pub mod upcasting;
pub mod verification;

pub use chain::{ChainHash, ChainHead, SealedEvent, hash_event, seal};
pub use freeze::{freeze_tenant, unfreeze_tenant};
pub use inbox::register_message;
pub use outbox::{mark_delivered, pending_messages};
pub use store::{SqlEventStore, has_log};
pub use verification::{VerifyError, ensure_owner, verify_chain, verify_next};

//! O nó Mandacaru: quem ele é, por quem fala e de quais agregados é dono.
//!
//! Todo nó é offline primeiro: aceita comandos, grava eventos e emite
//! documentos fiscais sem internet. O PDV é só o menor nó.

pub mod cell;
pub mod identity;
pub mod mode;
pub mod ownership;
pub mod roster;
pub mod routing;

pub use cell::{CellAdmission, CellGuard};
pub use identity::{IdentityError, NodeIdentity, NodeSignature, verify};
pub use mode::{NodeConfig, Services};
pub use ownership::{OwnershipDecision, OwnershipLookup, decide};
pub use roster::{Roster, RosterEntry};
pub use routing::{Route, route};

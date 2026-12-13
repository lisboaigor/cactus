//! Comando que chega ao nó errado: encaminhado ao dono ou recusado.

use shared_kernel::NodeId;

use crate::ownership::OwnershipDecision;

/// Para onde vai um comando.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// Executa aqui.
    Local,
    /// Encaminha ao dono pela federação.
    Forward(NodeId),
    /// Recusa: o dono não está alcançável e o comando não pode esperar.
    Reject(NodeId),
}

/// Decide a rota a partir da posse e de o dono estar alcançável.
#[must_use]
pub fn route(decision: OwnershipDecision, owner_reachable: bool) -> Route {
    match decision {
        OwnershipDecision::Write | OwnershipDecision::Claim => Route::Local,
        OwnershipDecision::Owner(owner) if owner_reachable => Route::Forward(owner),
        OwnershipDecision::Owner(owner) => Route::Reject(owner),
    }
}

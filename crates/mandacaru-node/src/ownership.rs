//! Um nó dono por agregado.
//!
//! Só o dono grava eventos novos de um agregado; os outros nós recebem cópias
//! somente leitura. Assim não há conflito de escrita a resolver. Mudar o dono
//! é o evento auditado `OwnershipTransferred`, gravado pelo `mandacaru-eventstore`.

use std::future::Future;

use shared_kernel::{EventStoreError, NodeId, StreamId};

/// Consulta do dono atual de um agregado (implementada no `mandacaru-eventstore`).
pub trait OwnershipLookup: Send + Sync {
    /// O nó dono, ou `None` se o agregado ainda não existe.
    fn owner_of(
        &self,
        stream: &StreamId,
    ) -> impl Future<Output = Result<Option<NodeId>, EventStoreError>> + Send;
}

/// O que este nó pode fazer com um comando sobre o agregado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OwnershipDecision {
    /// Este nó é o dono: grava.
    Write,
    /// Agregado novo: este nó grava e passa a ser o dono.
    Claim,
    /// Outro nó é o dono.
    Owner(NodeId),
}

/// Decide a partir do dono atual.
#[must_use]
pub fn decide(local: NodeId, owner: Option<NodeId>) -> OwnershipDecision {
    match owner {
        None => OwnershipDecision::Claim,
        Some(owner) if owner == local => OwnershipDecision::Write,
        Some(owner) => OwnershipDecision::Owner(owner),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decides_by_owner() {
        let local = NodeId::from_bytes([1; 32]);
        let other = NodeId::from_bytes([2; 32]);
        assert_eq!(decide(local, None), OwnershipDecision::Claim);
        assert_eq!(decide(local, Some(local)), OwnershipDecision::Write);
        assert_eq!(decide(local, Some(other)), OwnershipDecision::Owner(other));
    }
}

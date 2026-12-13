//! Escopo do tenant num task-local (como CURRENT_TENANT no finledger), aberto
//! pelo middleware HTTP e reaberto por jobs, eventos e workflows a partir do envelope.
//!
//! No modo nó, o escopo é fixo: o tenant do próprio nó.
//!
//! O escopo não atravessa `tokio::spawn`: a task nova começa sem tenant e não
//! enxerga dados até abrir o seu.

use std::future::Future;

use shared_kernel::TenantId;

tokio::task_local! {
    static CURRENT_TENANT: TenantId;
}

/// Executa o futuro dentro do escopo do tenant.
pub async fn with_tenant<F: Future>(tenant: TenantId, future: F) -> F::Output {
    CURRENT_TENANT.scope(tenant, future).await
}

/// O tenant do escopo atual, se houver.
#[must_use]
pub fn current_tenant() -> Option<TenantId> {
    CURRENT_TENANT.try_with(|tenant| *tenant).ok()
}

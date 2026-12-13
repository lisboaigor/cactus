//! Célula como conceito de implantação.
//!
//! No modo nuvem, o nó sabe a que célula pertence e só atende tenants que
//! moram nela, segundo o diretório. No modo nó, só atende o próprio tenant.

use shared_kernel::{CellId, DeploymentMode, TenantId};

/// O que fazer com um pedido de um tenant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellAdmission {
    /// O tenant mora aqui.
    Admit,
    /// O tenant mora em outra célula: o app deve consultar o diretório.
    Redirect(CellId),
    /// Tenant desconhecido aqui (responde 404).
    Reject,
}

/// Confere se um tenant pode ser atendido por este nó.
#[derive(Debug, Clone, Copy)]
pub struct CellGuard {
    mode: DeploymentMode,
}

impl CellGuard {
    /// Guarda para o modo do nó.
    #[must_use]
    pub const fn new(mode: DeploymentMode) -> Self {
        Self { mode }
    }

    /// Decide a partir da célula em que o diretório diz que o tenant mora.
    #[must_use]
    pub fn admit(&self, tenant: TenantId, placement: Option<CellId>) -> CellAdmission {
        match self.mode {
            DeploymentMode::Node { tenant: own } if own == tenant => CellAdmission::Admit,
            DeploymentMode::Node { .. } => CellAdmission::Reject,
            DeploymentMode::Cloud { cell } => match placement {
                Some(home) if home == cell => CellAdmission::Admit,
                Some(home) => CellAdmission::Redirect(home),
                None => CellAdmission::Reject,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cloud_admits_only_cell_tenants() {
        let cell = CellId::new();
        let other = CellId::new();
        let guard = CellGuard::new(DeploymentMode::Cloud { cell });
        let tenant = TenantId::new();
        assert_eq!(guard.admit(tenant, Some(cell)), CellAdmission::Admit);
        assert_eq!(
            guard.admit(tenant, Some(other)),
            CellAdmission::Redirect(other)
        );
        assert_eq!(guard.admit(tenant, None), CellAdmission::Reject);
    }

    #[test]
    fn node_admits_only_its_tenant() {
        let tenant = TenantId::new();
        let guard = CellGuard::new(DeploymentMode::Node { tenant });
        assert_eq!(guard.admit(tenant, None), CellAdmission::Admit);
        assert_eq!(guard.admit(TenantId::new(), None), CellAdmission::Reject);
    }
}

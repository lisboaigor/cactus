//! Modo de implantação do mesmo binário.

use serde::{Deserialize, Serialize};

use crate::domain::ids::{CellId, TenantId};

/// Nuvem multitenant (numa célula) ou nó de tenant único.
///
/// Escolhido por configuração no boot. O domínio é o mesmo nos dois; mudam
/// banco, fila, tenancy e os providers de P2P, âncora e extensões.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum DeploymentMode {
    /// Nuvem: muitos tenants numa célula, isolados por RLS.
    Cloud {
        /// Célula deste nó.
        cell: CellId,
    },
    /// Nó soberano ou gerenciado de um tenant só.
    Node {
        /// O único tenant do nó.
        tenant: TenantId,
    },
}

impl DeploymentMode {
    /// Verdadeiro no modo nuvem.
    #[must_use]
    pub const fn is_cloud(&self) -> bool {
        matches!(self, Self::Cloud { .. })
    }

    /// O tenant fixo, no modo nó.
    #[must_use]
    pub const fn fixed_tenant(&self) -> Option<TenantId> {
        match self {
            Self::Node { tenant } => Some(*tenant),
            Self::Cloud { .. } => None,
        }
    }
}

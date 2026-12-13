//! Lista de nós do tenant.
//!
//! O tenant assina, com o certificado ICP-Brasil do CNPJ, a lista de nós que
//! falam por ele. Qualquer nó verifica se um evento veio de um nó autorizado
//! sem consultar a nuvem. A verificação da assinatura ICP-Brasil ainda não
//! está implementada: a lista é guardada com os bytes da assinatura.

use shared_kernel::{NodeId, TenantId};

/// Um nó na lista.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RosterEntry {
    /// Chave do nó.
    pub node: NodeId,
    /// Nome para as telas, como "Caixa 2 da loja Centro".
    pub label: String,
    /// Revogado (equipamento roubado, desativado).
    pub revoked: bool,
}

/// A lista assinada de nós de um tenant, versionada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Roster {
    /// Tenant.
    pub tenant: TenantId,
    /// Versão; cada mudança gera uma lista nova assinada.
    pub version: u64,
    /// Nós.
    pub entries: Vec<RosterEntry>,
    /// Assinatura do certificado do CNPJ sobre a lista (CMS/PKCS#7).
    pub icp_signature: Vec<u8>,
}

impl Roster {
    /// Verdadeiro se o nó está na lista e não foi revogado.
    #[must_use]
    pub fn authorizes(&self, node: &NodeId) -> bool {
        self.entries.iter().any(|e| &e.node == node && !e.revoked)
    }
}

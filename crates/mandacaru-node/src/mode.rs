//! Configuração do modo e dos serviços que cada nó liga.

use shared_kernel::{DeploymentMode, NodeId};

/// Serviços opcionais do nó.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Services {
    /// Federação P2P (iroh) com outros nós.
    pub p2p: bool,
    /// Ancoragem do log via OpenTimestamps.
    pub anchor: bool,
    /// Host de extensões WASM.
    pub extensions: bool,
}

impl Services {
    /// Padrão de cada modo: tudo ligado. Um PDV pequeno pode desligar
    /// extensões e âncora e deixar essas tarefas para o nó da loja.
    #[must_use]
    pub const fn default_for(_mode: &DeploymentMode) -> Self {
        Self {
            p2p: true,
            anchor: true,
            extensions: true,
        }
    }
}

/// Como este processo do servidor sobe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeConfig {
    /// Nuvem (com a célula) ou nó de tenant único.
    pub mode: DeploymentMode,
    /// Id deste nó.
    pub node_id: NodeId,
    /// Serviços ligados.
    pub services: Services,
}

impl NodeConfig {
    /// Configuração com os serviços padrão do modo.
    #[must_use]
    pub const fn new(mode: DeploymentMode, node_id: NodeId) -> Self {
        Self {
            services: Services::default_for(&mode),
            mode,
            node_id,
        }
    }
}

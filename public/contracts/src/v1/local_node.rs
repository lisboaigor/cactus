//! Descoberta do nó na rede da loja e pareamento do app por código.
//!
//! Por enquanto só a identificação do nó; o pareamento ainda não existe.

use serde::{Deserialize, Serialize};

/// Resposta de `GET /v1/node`: quem é o nó e para qual tenant ele responde.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodeInfo {
    /// `"node"` ou `"cloud"`.
    pub mode: String,
    /// Chave pública do nó, em hexadecimal.
    pub node_id: String,
    /// Tenant do escopo da requisição.
    pub tenant: String,
}

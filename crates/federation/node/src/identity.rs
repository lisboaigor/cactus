//! Chave Ed25519 do nó.
//!
//! A chave privada fica no chaveiro do sistema operacional; este tipo só a
//! carrega a partir da semente de 32 bytes e assina. A chave pública é o
//! [`NodeId`].

use std::fmt;

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use shared_kernel::NodeId;

/// Falhas de identidade e assinatura.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum IdentityError {
    /// O sistema não forneceu aleatoriedade para gerar a chave.
    #[error("sem fonte de aleatoriedade: {0}")]
    Entropy(String),
    /// Os bytes não são uma chave pública Ed25519 válida.
    #[error("chave pública inválida")]
    InvalidPublicKey,
    /// A assinatura não confere com a mensagem e a chave.
    #[error("assinatura inválida")]
    InvalidSignature,
}

/// Assinatura Ed25519 de 64 bytes.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeSignature(pub [u8; 64]);

impl fmt::Debug for NodeSignature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "NodeSignature(")?;
        for byte in &self.0[..8] {
            write!(f, "{byte:02x}")?;
        }
        write!(f, "…)")
    }
}

/// A identidade do nó: o par de chaves que assina os eventos que ele grava.
pub struct NodeIdentity {
    signing: SigningKey,
}

impl NodeIdentity {
    /// Gera uma chave nova a partir da aleatoriedade do sistema.
    ///
    /// # Errors
    ///
    /// Sem fonte de aleatoriedade.
    pub fn generate() -> Result<Self, IdentityError> {
        let mut seed = [0u8; 32];
        getrandom::fill(&mut seed).map_err(|e| IdentityError::Entropy(e.to_string()))?;
        Ok(Self::from_seed(seed))
    }

    /// Carrega a chave a partir da semente guardada no chaveiro.
    #[must_use]
    pub fn from_seed(seed: [u8; 32]) -> Self {
        Self {
            signing: SigningKey::from_bytes(&seed),
        }
    }

    /// A semente, para guardar no chaveiro. Nunca registre em log.
    #[must_use]
    pub fn to_seed(&self) -> [u8; 32] {
        self.signing.to_bytes()
    }

    /// O id do nó (chave pública).
    #[must_use]
    pub fn node_id(&self) -> NodeId {
        NodeId::from_bytes(self.signing.verifying_key().to_bytes())
    }

    /// Assina uma mensagem.
    #[must_use]
    pub fn sign(&self, message: &[u8]) -> NodeSignature {
        NodeSignature(self.signing.sign(message).to_bytes())
    }
}

impl fmt::Debug for NodeIdentity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NodeIdentity")
            .field("node_id", &self.node_id())
            .finish_non_exhaustive()
    }
}

/// Confere a assinatura de um nó sobre uma mensagem.
///
/// Usa a verificação estrita do Ed25519 (recusa chaves fracas e assinaturas
/// maleáveis).
///
/// # Errors
///
/// Chave pública inválida ou assinatura que não confere.
pub fn verify(
    node: &NodeId,
    message: &[u8],
    signature: &NodeSignature,
) -> Result<(), IdentityError> {
    let key =
        VerifyingKey::from_bytes(node.as_bytes()).map_err(|_| IdentityError::InvalidPublicKey)?;
    key.verify_strict(message, &Signature::from_bytes(&signature.0))
        .map_err(|_| IdentityError::InvalidSignature)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signs_and_verifies() {
        let identity = NodeIdentity::generate().unwrap();
        let signature = identity.sign(b"evento");
        assert_eq!(verify(&identity.node_id(), b"evento", &signature), Ok(()));
        assert_eq!(
            verify(&identity.node_id(), b"outro", &signature),
            Err(IdentityError::InvalidSignature)
        );
    }

    #[test]
    fn seed_rebuilds_the_same_key() {
        let identity = NodeIdentity::generate().unwrap();
        let again = NodeIdentity::from_seed(identity.to_seed());
        assert_eq!(identity.node_id(), again.node_id());
    }

    #[test]
    fn other_key_does_not_verify() {
        let a = NodeIdentity::from_seed([1; 32]);
        let b = NodeIdentity::from_seed([2; 32]);
        let signature = a.sign(b"x");
        assert!(verify(&b.node_id(), b"x", &signature).is_err());
    }
}

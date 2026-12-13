//! Domínio de Plataforma.
//!
//! Só regras puras: sem banco, sem HTTP, sem Laravel. Cada agregado tem
//! seus comandos de domínio, eventos (no passado) e invariantes.

pub mod assinatura;
pub mod delegacao;
pub mod elevacao_suporte;
pub mod estabelecimento;
pub mod perfil;
pub mod tenant;
pub mod usuario;
pub mod vinculo;

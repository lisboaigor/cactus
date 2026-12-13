//! Domínio de PDV.
//!
//! Só regras puras: sem banco, sem HTTP, sem Laravel. Cada agregado tem
//! seus comandos de domínio, eventos (no passado) e invariantes.

pub mod caixa;
pub mod sessao_caixa;
pub mod venda_pdv;

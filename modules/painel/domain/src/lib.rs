//! Domínio de Painel (dashboard e alertas).
//!
//! Só regras puras: sem banco, sem HTTP, sem Laravel. Cada agregado tem
//! seus comandos de domínio, eventos (no passado) e invariantes.

pub mod alerta;
pub mod regra_alerta;

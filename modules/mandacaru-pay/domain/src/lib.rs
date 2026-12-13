//! Domínio de Mandacaru Pay.
//!
//! Só regras puras: sem banco, sem HTTP, sem Laravel. Cada agregado tem
//! seus comandos de domínio, eventos (no passado) e invariantes.

pub mod cobranca;
pub mod fonte_cotacao;
pub mod politica_confirmacao;
pub mod transacao_rede;
pub mod value_objects;

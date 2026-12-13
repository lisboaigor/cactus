//! Domínio de Estoque.
//!
//! Só regras puras: sem banco, sem HTTP, sem Laravel. Cada agregado tem
//! seus comandos de domínio, eventos (no passado) e invariantes.

pub mod deposito;
pub mod inventario;
pub mod posicao_estoque;
pub mod transferencia;

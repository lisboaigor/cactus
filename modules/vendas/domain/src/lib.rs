//! Domínio de Vendas e orçamentos.
//!
//! Só regras puras: sem banco, sem HTTP, sem Laravel. Cada agregado tem
//! seus comandos de domínio, eventos (no passado) e invariantes.

pub mod comissao;
pub mod devolucao;
pub mod orcamento;
pub mod pedido_venda;
pub mod venda;

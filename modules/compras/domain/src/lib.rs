//! Domínio de Compras e fornecedores.
//!
//! Só regras puras: sem banco, sem HTTP, sem Laravel. Cada agregado tem
//! seus comandos de domínio, eventos (no passado) e invariantes.

pub mod fornecedor;
pub mod pedido_compra;
pub mod recebimento;
pub mod sugestao_compra;

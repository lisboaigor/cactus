//! Domínio de Catálogo de produtos.
//!
//! Só regras puras: sem banco, sem HTTP, sem Laravel. Cada agregado tem
//! seus comandos de domínio, eventos (no passado) e invariantes.

pub mod categoria;
pub mod produto;
pub mod promocao;
pub mod tabela_preco;
pub mod value_objects;

//! Domínio de Carteiras e soberania.
//!
//! Só regras puras: sem banco, sem HTTP, sem Laravel. Cada agregado tem
//! seus comandos de domínio, eventos (no passado) e invariantes.

pub mod carteira;
pub mod endereco_recebimento;
pub mod movimento_saida;
pub mod permissao_carteira;
pub mod politica_custodia;

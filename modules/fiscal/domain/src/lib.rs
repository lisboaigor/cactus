//! Domínio de Fiscal.
//!
//! Só regras puras: sem banco, sem HTTP, sem Laravel. Cada agregado tem
//! seus comandos de domínio, eventos (no passado) e invariantes.

pub mod apuracao;
pub mod credito_ibs_cbs;
pub mod documento_fiscal;
pub mod pendencia_fiscal;
pub mod perfil_fiscal;
pub mod serie_fiscal;
pub mod tabela_fiscal;

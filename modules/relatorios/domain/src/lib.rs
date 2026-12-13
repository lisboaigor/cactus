//! Domínio de Relatórios e BI prescritivo.
//!
//! Só regras puras: sem banco, sem HTTP, sem Laravel. Cada agregado tem
//! seus comandos de domínio, eventos (no passado) e invariantes.

pub mod agendamento;
pub mod analise_guiada;
pub mod exportacao;
pub mod relatorio_salvo;

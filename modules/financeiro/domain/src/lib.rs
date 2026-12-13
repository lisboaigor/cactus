//! Domínio de Financeiro.
//!
//! Só regras puras: sem banco, sem HTTP, sem Laravel. Cada agregado tem
//! seus comandos de domínio, eventos (no passado) e invariantes.

pub mod centro_custo;
pub mod competencia;
pub mod conciliacao;
pub mod conta_financeira;
pub mod extrato_importado;
pub mod meta_mes;
pub mod plano_contas;
pub mod titulo_pagar;
pub mod titulo_receber;

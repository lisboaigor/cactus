//! Diretório central da nuvem: em qual célula cada tenant mora.
//!
//! Guarda só tenant, célula atual, estado (ativo, migrando, congelado) e versão
//! do apontamento. Nenhum dado de negócio. Nós soberanos ficam fora dele.

pub mod cell;
pub mod lookup;
pub mod placement;

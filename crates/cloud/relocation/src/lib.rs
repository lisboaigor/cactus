//! Mudança de plano: uma operação só para subir, descer ou sair do Mandacaru.
//!
//! Com event sourcing é replay, não migração de esquema. Os nós do próprio
//! cliente (PDV, loja) seguem donos dos seus agregados e só trocam o par de
//! replicação. A mesma operação serve à exportação para um nó soberano.

pub mod catch_up;
pub mod copy;
pub mod cutover;
pub mod plan;
pub mod retire;

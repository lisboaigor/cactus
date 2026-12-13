//! Erros de aplicação.
//!
//! Cada caso de uso pode ter o seu erro, mas a API traduz estes de forma
//! única: validação vira 422, não encontrado vira 404 (inclusive recurso de
//! outro tenant, para não revelar que existe), conflito vira 409.

use crate::{
    application::{ports::repository::RepositoryError, validation::ValidationFailures},
    domain::{errors::DomainError, ids::NodeId},
};

/// Erro de um caso de uso.
#[derive(Debug, thiserror::Error)]
pub enum ApplicationError {
    /// Entrada inválida.
    #[error("entrada inválida: {0}")]
    Validation(#[from] ValidationFailures),
    /// Recurso inexistente ou de outro tenant.
    #[error("{0} não encontrado")]
    NotFound(&'static str),
    /// O usuário não tem a permissão (módulo, ação).
    #[error("sem permissão para {module}.{action}")]
    Forbidden {
        /// Módulo.
        module: &'static str,
        /// Ação.
        action: &'static str,
    },
    /// O módulo não está ativo na assinatura do tenant.
    #[error("módulo {0} desligado")]
    ModuleDisabled(&'static str),
    /// Regra de negócio violada.
    #[error(transparent)]
    Domain(#[from] DomainError),
    /// Outro comando gravou antes; pode ser repetido.
    #[error("conflito de concorrência")]
    Concurrency,
    /// O agregado tem outro nó dono; o comando deve ir para ele.
    #[error("agregado pertence ao nó {owner}")]
    NotOwner {
        /// Nó dono.
        owner: NodeId,
    },
    /// O tenant está congelado (mudança de plano em andamento).
    #[error("tenant congelado para escrita")]
    Frozen,
    /// Falha de infraestrutura.
    #[error("falha de infraestrutura: {0}")]
    Infrastructure(#[source] Box<dyn std::error::Error + Send + Sync>),
}

impl From<RepositoryError> for ApplicationError {
    fn from(error: RepositoryError) -> Self {
        match error {
            RepositoryError::Concurrency { .. } => Self::Concurrency,
            RepositoryError::NotOwner { owner } => Self::NotOwner { owner },
            RepositoryError::Frozen => Self::Frozen,
            other => Self::Infrastructure(Box::new(other)),
        }
    }
}

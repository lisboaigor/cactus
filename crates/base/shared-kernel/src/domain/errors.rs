//! Erros de domínio comuns.
//!
//! Cada módulo define o seu próprio erro e pode envolver estes. Mensagens em
//! português, porque chegam ao usuário depois de traduzidas pela API.

use std::borrow::Cow;

/// Uma regra de domínio foi violada.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DomainError {
    /// Um valor não atende ao formato ou às regras do seu tipo.
    #[error("{field}: {reason}")]
    InvalidValue {
        /// Campo ou objeto de valor.
        field: Cow<'static, str>,
        /// Por que o valor é inválido.
        reason: Cow<'static, str>,
    },
    /// Uma invariante do agregado não se mantém.
    #[error("regra violada: {0}")]
    InvariantViolated(Cow<'static, str>),
    /// O agregado não aceita o comando no estado atual.
    #[error("transição inválida de {from} para {to}")]
    InvalidTransition {
        /// Estado atual.
        from: Cow<'static, str>,
        /// Estado pedido.
        to: Cow<'static, str>,
    },
}

impl DomainError {
    /// Atalho para [`DomainError::InvariantViolated`].
    pub fn invariant(message: impl Into<Cow<'static, str>>) -> Self {
        Self::InvariantViolated(message.into())
    }

    /// Atalho para [`DomainError::InvalidValue`].
    pub fn invalid_value(
        field: impl Into<Cow<'static, str>>,
        reason: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self::InvalidValue {
            field: field.into(),
            reason: reason.into(),
        }
    }

    /// Atalho para [`DomainError::InvalidTransition`].
    pub fn invalid_transition(
        from: impl Into<Cow<'static, str>>,
        to: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self::InvalidTransition {
            from: from.into(),
            to: to.into(),
        }
    }
}

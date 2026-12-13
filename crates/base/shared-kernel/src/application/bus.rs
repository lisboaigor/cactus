//! Comandos, consultas e seus handlers.
//!
//! Uma [`Message`] é validada uma vez; o [`Handler`] recebe a forma já
//! validada. [`dispatch`] liga as duas pontas.

use std::future::Future;

use crate::application::{context::ExecutionContext, validation::ValidationFailures};

/// Um comando ou consulta, como chega de fora.
pub trait Message: Send + 'static {
    /// A forma validada, que o handler recebe.
    type Valid: Send;

    /// Valida a entrada bruta.
    ///
    /// # Errors
    ///
    /// Todas as regras quebradas.
    fn validate(self) -> Result<Self::Valid, ValidationFailures>;
}

/// Mensagem sem nada a validar: o handler a recebe como está.
pub trait Unchecked: Send + 'static {}

impl<T: Unchecked> Message for T {
    type Valid = T;

    fn validate(self) -> Result<T, ValidationFailures> {
        Ok(self)
    }
}

/// Trata um tipo de [`Message`].
///
/// Implemente `handle` como `async fn`. O futuro precisa ser `Send`, porque
/// roda no runtime da casca HTTP e da fila.
pub trait Handler<M: Message>: Send + Sync {
    /// Resultado.
    type Output: Send;
    /// Erro; precisa aceitar falhas de validação.
    type Error: From<ValidationFailures> + Send;

    /// Executa o caso de uso.
    fn handle(
        &self,
        ctx: &ExecutionContext,
        input: M::Valid,
    ) -> impl Future<Output = Result<Self::Output, Self::Error>> + Send;
}

/// Valida a mensagem e, se passar, entrega ao handler.
///
/// # Errors
///
/// Falhas de validação ou o erro do handler.
pub async fn dispatch<M, H>(
    handler: &H,
    ctx: &ExecutionContext,
    message: M,
) -> Result<H::Output, H::Error>
where
    M: Message,
    H: Handler<M>,
{
    let valid = message.validate()?;
    handler.handle(ctx, valid).await
}

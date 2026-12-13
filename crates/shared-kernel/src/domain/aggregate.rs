//! Agregado com event sourcing, no padrão *decider*.
//!
//! Um agregado é só um conjunto de funções puras sobre dados:
//!
//! - [`Aggregate::decide`]: dado o estado e um comando, quais eventos acontecem
//!   (ou por que o comando é recusado);
//! - [`Aggregate::evolve`]: dado o estado e um evento, qual o estado seguinte.
//!
//! O estado é um valor (de preferência um `enum` com uma variante por fase do
//! ciclo de vida), sem identidade nem métodos que o mudem por dentro. Quem
//! carrega, decide e grava é a aplicação, com as funções de
//! `application::ports::repository`.

use std::fmt;

use serde::{Deserialize, Serialize};

use super::event::DomainEvent;

/// Versão de um agregado: quantos eventos ele tem.
///
/// Usada para concorrência otimista ao gravar.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct Version(pub u64);

impl Version {
    /// Agregado que ainda não existe.
    pub const INITIAL: Self = Self(0);

    /// A versão depois de mais `n` eventos.
    #[must_use]
    pub const fn advance(self, n: usize) -> Self {
        Self(self.0 + n as u64)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// As funções puras de um agregado.
///
/// O tipo que implementa a trait é só um marcador (`struct Caixa;`); o state
/// mora em [`Aggregate::State`].
///
/// # Exemplos
///
/// ```
/// use serde::{Deserialize, Serialize};
/// use shared_kernel::{Aggregate, DomainError, DomainEvent, fold};
///
/// struct Contador;
///
/// #[derive(Clone, Serialize, Deserialize)]
/// struct Incrementado;
///
/// impl DomainEvent for Incrementado {
///     fn event_type(&self) -> &'static str {
///         "exemplo.Incrementado"
///     }
/// }
///
/// impl Aggregate for Contador {
///     const TYPE: &'static str = "exemplo.Contador";
///     type State = u32;
///     type Command = ();
///     type Event = Incrementado;
///     type Error = DomainError;
///
///     fn decide(state: &u32, _: &()) -> Result<Vec<Incrementado>, DomainError> {
///         if *state == 3 {
///             return Err(DomainError::invariant("no máximo 3"));
///         }
///         Ok(vec![Incrementado])
///     }
///
///     fn evolve(state: u32, _: &Incrementado) -> u32 {
///         state + 1
///     }
/// }
///
/// let state = fold::<Contador>(&[Incrementado, Incrementado]);
/// assert_eq!(state, 2);
/// assert!(Contador::decide(&3, &()).is_err());
/// ```
pub trait Aggregate: 'static {
    /// Nome estável do tipo do agregado, como `"pdv.Caixa"`.
    const TYPE: &'static str;
    /// Estado; `Default` é o state antes do primeiro evento.
    type State: Default + Send + Sync;
    /// Comandos de domínio.
    type Command;
    /// Eventos.
    type Event: DomainEvent;
    /// Recusa por regra de negócio.
    type Error: std::error::Error + Send + Sync + 'static;

    /// Decide os eventos a partir do estado e do comando.
    ///
    /// # Errors
    ///
    /// A regra que impede o comando.
    fn decide(
        state: &Self::State,
        command: &Self::Command,
    ) -> Result<Vec<Self::Event>, Self::Error>;

    /// O estado depois do evento. Nunca falha: o evento já aconteceu.
    fn evolve(state: Self::State, event: &Self::Event) -> Self::State;
}

/// O estado a partir do histórico.
pub fn fold<'a, A: Aggregate>(events: impl IntoIterator<Item = &'a A::Event>) -> A::State {
    events.into_iter().fold(A::State::default(), A::evolve)
}

/// O estado depois de aplicar os eventos decididos a um estado conhecido.
pub fn evolve_all<'a, A: Aggregate>(
    state: A::State,
    events: impl IntoIterator<Item = &'a A::Event>,
) -> A::State {
    events.into_iter().fold(state, A::evolve)
}

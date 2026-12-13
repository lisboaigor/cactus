//! Testes de agregado: dado o histórico, quando o comando, então os eventos.
//!
//! Funções puras sobre o decider: nenhum banco, nenhum runtime.

use std::fmt::Debug;

use shared_kernel::{Aggregate, fold};

/// Confere que, depois de `given`, o comando `when` produz exatamente `then`.
///
/// # Panics
///
/// Se o comando for recusado ou os eventos forem outros.
#[track_caller]
pub fn assert_decides<A>(given: &[A::Event], when: &A::Command, then: &[A::Event])
where
    A: Aggregate,
    A::Event: PartialEq + Debug,
{
    let state = fold::<A>(given);
    match A::decide(&state, when) {
        Ok(events) => assert_eq!(events, then, "eventos diferentes do esperado"),
        Err(error) => panic!("comando recusado: {error}"),
    }
}

/// Confere que, depois de `given`, o comando `when` é recusado com o erro
/// que `check` aceita.
///
/// # Panics
///
/// Se o comando for aceito ou o erro não passar em `check`.
#[track_caller]
pub fn assert_rejects<A>(
    given: &[A::Event],
    when: &A::Command,
    check: impl FnOnce(&A::Error) -> bool,
) where
    A: Aggregate,
    A::Event: Debug,
{
    let state = fold::<A>(given);
    match A::decide(&state, when) {
        Ok(events) => panic!("comando aceito, esperava recusa; eventos: {events:?}"),
        Err(error) => assert!(check(&error), "erro inesperado: {error}"),
    }
}

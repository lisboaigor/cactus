//! Validação de entrada, com todas as falhas por campo de uma vez.
//!
//! As falhas viram o 422 da API, no formato único de erro.

use std::fmt;

use serde::Serialize;

/// Uma regra quebrada num campo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ValidationFailure {
    /// Caminho do campo, como `"itens.0.quantidade"`.
    pub field: String,
    /// Mensagem para o usuário.
    pub message: String,
}

/// Todas as regras quebradas numa entrada.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct ValidationFailures(pub Vec<ValidationFailure>);

impl ValidationFailures {
    /// Uma única falha.
    pub fn single(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self(vec![ValidationFailure {
            field: field.into(),
            message: message.into(),
        }])
    }

    /// Verdadeiro se não há falhas.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl fmt::Display for ValidationFailures {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, failure) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str("; ")?;
            }
            write!(f, "{}: {}", failure.field, failure.message)?;
        }
        Ok(())
    }
}

impl std::error::Error for ValidationFailures {}

/// Coleta falhas campo a campo e só no fim decide.
///
/// # Exemplos
///
/// ```
/// use shared_kernel::{Cpf, Dinheiro, Rules};
///
/// let mut rules = Rules::default();
/// let cpf = rules.rule_for("cpf", Cpf::parse("529.982.247-25"));
/// let total = rules.rule_for("total", Dinheiro::brl("1.234"));
///
/// assert!(cpf.is_some());
/// assert!(total.is_none());
/// assert_eq!(rules.finish().unwrap_err().0[0].field, "total");
/// ```
#[derive(Debug, Default)]
pub struct Rules {
    failures: Vec<ValidationFailure>,
}

impl Rules {
    /// Registra o resultado de um campo. Devolve o valor se deu certo.
    pub fn rule_for<T, E: fmt::Display>(
        &mut self,
        field: impl Into<String>,
        result: Result<T, E>,
    ) -> Option<T> {
        match result {
            Ok(value) => Some(value),
            Err(error) => {
                self.failures.push(ValidationFailure {
                    field: field.into(),
                    message: error.to_string(),
                });
                None
            }
        }
    }

    /// Registra uma falha diretamente.
    pub fn fail(&mut self, field: impl Into<String>, message: impl Into<String>) {
        self.failures.push(ValidationFailure {
            field: field.into(),
            message: message.into(),
        });
    }

    /// Termina a validação.
    ///
    /// # Errors
    ///
    /// Todas as falhas registradas, se houver alguma.
    pub fn finish(self) -> Result<(), ValidationFailures> {
        if self.failures.is_empty() {
            Ok(())
        } else {
            Err(ValidationFailures(self.failures))
        }
    }

    /// Devolve o valor montado se não houve falhas.
    ///
    /// Útil com `Option`s vindas de [`Rules::rule_for`]: `build` só é chamada
    /// quando todas as regras passaram.
    ///
    /// # Errors
    ///
    /// Todas as falhas registradas, se houver alguma.
    pub fn into_result<T>(
        self,
        build: impl FnOnce() -> Option<T>,
    ) -> Result<T, ValidationFailures> {
        self.finish()?;
        build().ok_or_else(|| ValidationFailures::single("", "entrada inválida"))
    }
}

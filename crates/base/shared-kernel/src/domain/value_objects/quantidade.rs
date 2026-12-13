//! Quantidade com unidade de medida.

use std::fmt;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Erros de quantidade e unidade.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum QuantidadeError {
    /// Código de unidade fora do formato (1 a 6 letras ou dígitos maiúsculos).
    #[error("unidade inválida: {0}")]
    InvalidUnit(String),
    /// Mais casas decimais do que a unidade admite.
    #[error("quantidade com mais de {0} casas decimais")]
    TooManyDecimals(u32),
    /// Unidades diferentes numa operação.
    #[error("unidades diferentes: {0} e {1}")]
    UnitMismatch(String, String),
}

/// Unidade de medida comercial, como `UN`, `KG`, `CX12`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Unidade {
    codigo: String,
    casas: u32,
}

impl Unidade {
    /// Unidade com o número de casas decimais que ela admite
    /// (0 para `UN`, 3 para `KG`).
    ///
    /// # Errors
    ///
    /// Código fora do formato.
    pub fn new(codigo: &str, casas: u32) -> Result<Self, QuantidadeError> {
        let codigo = codigo.trim().to_ascii_uppercase();
        let valid = (1..=6).contains(&codigo.len())
            && codigo
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit());
        if !valid {
            return Err(QuantidadeError::InvalidUnit(codigo));
        }
        Ok(Self {
            codigo,
            casas: casas.min(6),
        })
    }

    /// Código da unidade.
    #[must_use]
    pub fn codigo(&self) -> &str {
        &self.codigo
    }

    /// Casas decimais admitidas.
    #[must_use]
    pub const fn casas(&self) -> u32 {
        self.casas
    }
}

impl TryFrom<String> for Unidade {
    type Error = QuantidadeError;

    /// Lê `"KG:3"` (código e casas) ou só o código, com 0 casas.
    fn try_from(s: String) -> Result<Self, Self::Error> {
        match s.split_once(':') {
            Some((codigo, casas)) => {
                let casas = casas
                    .parse()
                    .map_err(|_| QuantidadeError::InvalidUnit(s.clone()))?;
                Self::new(codigo, casas)
            }
            None => Self::new(&s, 0),
        }
    }
}

impl From<Unidade> for String {
    fn from(u: Unidade) -> Self {
        format!("{}:{}", u.codigo, u.casas)
    }
}

/// Uma quantidade numa unidade.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Quantidade {
    valor: Decimal,
    unidade: Unidade,
}

impl Quantidade {
    /// Monta uma quantidade respeitando as casas da unidade.
    ///
    /// # Errors
    ///
    /// Casas demais para a unidade.
    pub fn new(valor: Decimal, unidade: Unidade) -> Result<Self, QuantidadeError> {
        let valor = valor.normalize();
        if valor.scale() > unidade.casas {
            return Err(QuantidadeError::TooManyDecimals(unidade.casas));
        }
        Ok(Self { valor, unidade })
    }

    /// O valor.
    #[must_use]
    pub const fn valor(&self) -> Decimal {
        self.valor
    }

    /// A unidade.
    #[must_use]
    pub const fn unidade(&self) -> &Unidade {
        &self.unidade
    }

    /// Soma duas quantidades na mesma unidade.
    ///
    /// # Errors
    ///
    /// Unidades diferentes.
    pub fn checked_add(&self, other: &Self) -> Result<Self, QuantidadeError> {
        if self.unidade.codigo != other.unidade.codigo {
            return Err(QuantidadeError::UnitMismatch(
                self.unidade.codigo.clone(),
                other.unidade.codigo.clone(),
            ));
        }
        Ok(Self {
            valor: (self.valor + other.valor).normalize(),
            unidade: self.unidade.clone(),
        })
    }
}

impl fmt::Display for Quantidade {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.valor, self.unidade.codigo)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn respects_unit_decimal_places() {
        let kg = Unidade::new("kg", 3).unwrap();
        let un = Unidade::new("UN", 0).unwrap();
        assert!(Quantidade::new(Decimal::new(1_250, 3), kg.clone()).is_ok());
        assert_eq!(
            Quantidade::new(Decimal::new(15, 1), un),
            Err(QuantidadeError::TooManyDecimals(0))
        );
        assert!(Unidade::new("CAIXA12", 0).is_err());
    }

    #[test]
    fn adds_only_within_same_unit() {
        let kg = Unidade::new("KG", 3).unwrap();
        let un = Unidade::new("UN", 0).unwrap();
        let a = Quantidade::new(Decimal::new(1_500, 3), kg.clone()).unwrap();
        let b = Quantidade::new(Decimal::new(500, 3), kg).unwrap();
        assert_eq!(a.checked_add(&b).unwrap().to_string(), "2 KG");
        let c = Quantidade::new(Decimal::ONE, un).unwrap();
        assert!(a.checked_add(&c).is_err());
    }
}

//! Dinheiro: decimal com moeda, nunca float.
//!
//! Valores cripto não usam este tipo: ficam em `mandacaru-pay` e `carteiras`,
//! como inteiro na menor unidade do ativo e sempre com a rede.

use std::{fmt, ops::Neg, str::FromStr};

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Moeda fiduciária.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Moeda {
    /// Real brasileiro.
    Brl,
}

impl Moeda {
    /// Casas decimais da moeda.
    #[must_use]
    pub const fn casas(self) -> u32 {
        match self {
            Self::Brl => 2,
        }
    }

    /// Código ISO 4217.
    #[must_use]
    pub const fn codigo(self) -> &'static str {
        match self {
            Self::Brl => "BRL",
        }
    }
}

/// Erros ao montar ou operar valores em dinheiro.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DinheiroError {
    /// Mais casas decimais do que a moeda admite.
    #[error("valor com mais de {casas} casas decimais: {valor}")]
    TooManyDecimals {
        /// Valor recebido.
        valor: Decimal,
        /// Casas admitidas.
        casas: u32,
    },
    /// Operação entre moedas diferentes.
    #[error("moedas diferentes: {0} e {1}")]
    CurrencyMismatch(&'static str, &'static str),
    /// Texto que não é um decimal.
    #[error("valor inválido: {0}")]
    InvalidFormat(String),
    /// Resultado fora do intervalo representável.
    #[error("valor fora do intervalo")]
    Overflow,
}

/// Uma quantia numa moeda, com as casas decimais da moeda.
///
/// Trafega como `{"valor": "149.90", "moeda": "BRL"}`.
///
/// # Exemplos
///
/// ```
/// use shared_kernel::{Dinheiro, Moeda};
///
/// let preco = Dinheiro::brl("149.90").unwrap();
/// let frete = Dinheiro::brl("10").unwrap();
/// assert_eq!(preco.checked_add(frete).unwrap().to_string(), "BRL 159.90");
/// assert!(Dinheiro::brl("0.001").is_err());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Dinheiro {
    valor: Decimal,
    moeda: Moeda,
}

impl Dinheiro {
    /// Monta um valor, recusando casas decimais além das da moeda.
    ///
    /// # Errors
    ///
    /// [`DinheiroError::TooManyDecimals`] quando o valor tem casas demais.
    pub fn new(valor: Decimal, moeda: Moeda) -> Result<Self, DinheiroError> {
        let normalized = valor.normalize();
        if normalized.scale() > moeda.casas() {
            return Err(DinheiroError::TooManyDecimals {
                valor,
                casas: moeda.casas(),
            });
        }
        let mut valor = normalized;
        valor.rescale(moeda.casas());
        Ok(Self { valor, moeda })
    }

    /// Monta um valor em reais a partir de text decimal (`"149.90"`).
    ///
    /// # Errors
    ///
    /// Texto inválido ou com casas demais.
    pub fn brl(text: &str) -> Result<Self, DinheiroError> {
        let valor =
            Decimal::from_str(text).map_err(|_| DinheiroError::InvalidFormat(text.to_owned()))?;
        Self::new(valor, Moeda::Brl)
    }

    /// Zero na moeda.
    #[must_use]
    pub fn zero(moeda: Moeda) -> Self {
        let mut valor = Decimal::ZERO;
        valor.rescale(moeda.casas());
        Self { valor, moeda }
    }

    /// O valor decimal.
    #[must_use]
    pub const fn valor(&self) -> Decimal {
        self.valor
    }

    /// A moeda.
    #[must_use]
    pub const fn moeda(&self) -> Moeda {
        self.moeda
    }

    /// Verdadeiro se o valor é menor que zero.
    #[must_use]
    pub fn is_negative(&self) -> bool {
        self.valor.is_sign_negative() && !self.valor.is_zero()
    }

    /// Verdadeiro se o valor é zero.
    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.valor.is_zero()
    }

    /// Soma dois valores da mesma moeda.
    ///
    /// # Errors
    ///
    /// Moedas diferentes ou estouro.
    pub fn checked_add(self, other: Self) -> Result<Self, DinheiroError> {
        self.ensure_same_currency(other)?;
        let valor = self
            .valor
            .checked_add(other.valor)
            .ok_or(DinheiroError::Overflow)?;
        Ok(Self {
            valor,
            moeda: self.moeda,
        })
    }

    /// Subtrai um valor da mesma moeda.
    ///
    /// # Errors
    ///
    /// Moedas diferentes ou estouro.
    pub fn checked_sub(self, other: Self) -> Result<Self, DinheiroError> {
        self.ensure_same_currency(other)?;
        let valor = self
            .valor
            .checked_sub(other.valor)
            .ok_or(DinheiroError::Overflow)?;
        Ok(Self {
            valor,
            moeda: self.moeda,
        })
    }

    fn ensure_same_currency(self, other: Self) -> Result<(), DinheiroError> {
        if self.moeda == other.moeda {
            Ok(())
        } else {
            Err(DinheiroError::CurrencyMismatch(
                self.moeda.codigo(),
                other.moeda.codigo(),
            ))
        }
    }
}

impl Neg for Dinheiro {
    type Output = Self;

    fn neg(self) -> Self {
        Self {
            valor: -self.valor,
            moeda: self.moeda,
        }
    }
}

impl fmt::Display for Dinheiro {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.moeda.codigo(), self.valor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_to_currency_decimal_places() {
        let valor = Dinheiro::brl("10.5").unwrap();
        assert_eq!(valor.to_string(), "BRL 10.50");
        assert_eq!(Dinheiro::brl("10.500").unwrap(), valor);
    }

    #[test]
    fn rejects_extra_decimals_and_invalid_text() {
        assert!(matches!(
            Dinheiro::brl("1.234"),
            Err(DinheiroError::TooManyDecimals { .. })
        ));
        assert!(matches!(
            Dinheiro::brl("abc"),
            Err(DinheiroError::InvalidFormat(_))
        ));
    }

    #[test]
    fn adds_subtracts_and_keeps_sign() {
        let a = Dinheiro::brl("100").unwrap();
        let b = Dinheiro::brl("149.90").unwrap();
        let c = a.checked_sub(b).unwrap();
        assert!(c.is_negative());
        assert_eq!(c.to_string(), "BRL -49.90");
        assert_eq!(
            (-c).checked_add(Dinheiro::zero(Moeda::Brl))
                .unwrap()
                .to_string(),
            "BRL 49.90"
        );
    }

    #[test]
    fn serializes_as_text() {
        let json = serde_json::to_string(&Dinheiro::brl("149.9").unwrap()).unwrap();
        assert_eq!(json, r#"{"valor":"149.90","moeda":"BRL"}"#);
    }
}

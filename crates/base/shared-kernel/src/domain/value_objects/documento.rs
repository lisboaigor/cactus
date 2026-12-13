//! CPF e CNPJ validados pelo dígito verificador.
//!
//! O CNPJ aceita o formato alfanumérico que a Receita Federal adota a partir
//! de julho de 2026: as 12 primeiras posições podem ter letras maiúsculas, e
//! cada caractere vale o seu código ASCII menos 48 no cálculo do dígito.

use std::{fmt, str::FromStr};

use serde::{Deserialize, Serialize};

/// Documento inválido.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DocumentoError {
    /// Tamanho ou caracteres fora do formato.
    #[error("{0} com formato inválido")]
    InvalidFormat(&'static str),
    /// Dígito verificador não confere.
    #[error("{0} com dígito verificador inválido")]
    CheckDigit(&'static str),
}

/// Remove pontuação comum (`.`, `-`, `/` e espaços) e põe em maiúsculas.
fn normalize(text: &str) -> String {
    text.chars()
        .filter(|c| !matches!(c, '.' | '-' | '/' | ' '))
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

/// Dígito pelo módulo 11 com os pesos dados.
fn mod11_check_digit(values: &[u32], weights: &[u32]) -> u32 {
    let soma: u32 = values.iter().zip(weights).map(|(v, p)| v * p).sum();
    match soma % 11 {
        0 | 1 => 0,
        resto => 11 - resto,
    }
}

/// CPF com 11 dígitos e dígito verificador válido.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Cpf(String);

impl Cpf {
    /// Valida e normaliza um CPF (com ou sem pontuação).
    ///
    /// # Errors
    ///
    /// Formato inválido, todos os dígitos iguais ou dígito verificador errado.
    pub fn parse(text: &str) -> Result<Self, DocumentoError> {
        let normalized = normalize(text);
        let values: Vec<u32> = normalized.chars().filter_map(|c| c.to_digit(10)).collect();
        if normalized.len() != 11 || values.len() != 11 {
            return Err(DocumentoError::InvalidFormat("CPF"));
        }
        if values.iter().all(|&d| d == values[0]) {
            return Err(DocumentoError::CheckDigit("CPF"));
        }
        let d1 = mod11_check_digit(&values[..9], &[10, 9, 8, 7, 6, 5, 4, 3, 2]);
        let d2 = mod11_check_digit(&values[..10], &[11, 10, 9, 8, 7, 6, 5, 4, 3, 2]);
        if values[9] != d1 || values[10] != d2 {
            return Err(DocumentoError::CheckDigit("CPF"));
        }
        Ok(Self(normalized))
    }

    /// Só os 11 dígitos.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Cpf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = &self.0;
        write!(f, "{}.{}.{}-{}", &s[0..3], &s[3..6], &s[6..9], &s[9..11])
    }
}

impl FromStr for Cpf {
    type Err = DocumentoError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl TryFrom<String> for Cpf {
    type Error = DocumentoError;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        Self::parse(&s)
    }
}

impl From<Cpf> for String {
    fn from(cpf: Cpf) -> Self {
        cpf.0
    }
}

/// CNPJ numérico ou alfanumérico, com dígito verificador válido.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Cnpj(String);

impl Cnpj {
    /// Valida e normaliza um CNPJ (com ou sem pontuação).
    ///
    /// # Errors
    ///
    /// Formato inválido ou dígito verificador errado.
    pub fn parse(text: &str) -> Result<Self, DocumentoError> {
        let normalized = normalize(text);
        let bytes = normalized.as_bytes();
        if bytes.len() != 14
            || !bytes[..12]
                .iter()
                .all(|b| b.is_ascii_digit() || b.is_ascii_uppercase())
            || !bytes[12..].iter().all(u8::is_ascii_digit)
        {
            return Err(DocumentoError::InvalidFormat("CNPJ"));
        }
        let values: Vec<u32> = bytes.iter().map(|&b| u32::from(b) - 48).collect();
        if values.iter().all(|&v| v == values[0]) {
            return Err(DocumentoError::CheckDigit("CNPJ"));
        }
        let d1 = mod11_check_digit(&values[..12], &[5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2]);
        let d2 = mod11_check_digit(&values[..13], &[6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2]);
        if values[12] != d1 || values[13] != d2 {
            return Err(DocumentoError::CheckDigit("CNPJ"));
        }
        Ok(Self(normalized))
    }

    /// Os 14 caracteres, sem pontuação.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Raiz do CNPJ (8 primeiros caracteres), que identifica a empresa.
    #[must_use]
    pub fn raiz(&self) -> &str {
        &self.0[..8]
    }
}

impl fmt::Display for Cnpj {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = &self.0;
        write!(
            f,
            "{}.{}.{}/{}-{}",
            &s[0..2],
            &s[2..5],
            &s[5..8],
            &s[8..12],
            &s[12..14]
        )
    }
}

impl FromStr for Cnpj {
    type Err = DocumentoError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl TryFrom<String> for Cnpj {
    type Error = DocumentoError;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        Self::parse(&s)
    }
}

impl From<Cnpj> for String {
    fn from(cnpj: Cnpj) -> Self {
        cnpj.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_cpf_with_and_without_punctuation() {
        let cpf = Cpf::parse("529.982.247-25").unwrap();
        assert_eq!(cpf.as_str(), "52998224725");
        assert_eq!(cpf.to_string(), "529.982.247-25");
        assert_eq!(Cpf::parse("52998224725").unwrap(), cpf);
    }

    #[test]
    fn rejects_invalid_cpf() {
        assert_eq!(
            Cpf::parse("529.982.247-26"),
            Err(DocumentoError::CheckDigit("CPF"))
        );
        assert_eq!(
            Cpf::parse("111.111.111-11"),
            Err(DocumentoError::CheckDigit("CPF"))
        );
        assert_eq!(Cpf::parse("123"), Err(DocumentoError::InvalidFormat("CPF")));
    }

    #[test]
    fn accepts_numeric_cnpj() {
        let cnpj = Cnpj::parse("11.222.333/0001-81").unwrap();
        assert_eq!(cnpj.to_string(), "11.222.333/0001-81");
        assert_eq!(cnpj.raiz(), "11222333");
        assert_eq!(
            Cnpj::parse("11.222.333/0001-82"),
            Err(DocumentoError::CheckDigit("CNPJ"))
        );
    }

    #[test]
    fn accepts_alphanumeric_cnpj() {
        // Exemplo publicado pela Receita Federal.
        let cnpj = Cnpj::parse("12.ABC.345/01DE-35").unwrap();
        assert_eq!(cnpj.as_str(), "12ABC34501DE35");
        assert_eq!(Cnpj::parse("12abc34501de35").unwrap(), cnpj);
        assert_eq!(
            Cnpj::parse("12.ABC.345/01DE-3A"),
            Err(DocumentoError::InvalidFormat("CNPJ"))
        );
    }

    #[test]
    fn serde_validates_on_read() {
        assert!(serde_json::from_str::<Cpf>(r#""52998224725""#).is_ok());
        assert!(serde_json::from_str::<Cpf>(r#""52998224726""#).is_err());
    }
}

//! Formato único de erro: _Problem Details_ (RFC 9457).
//!
//! Toda resposta 4xx e 5xx da API tem o tipo de mídia [`MEDIA_TYPE`] e um
//! [`ProblemDetails`] no corpo. Ver a ADR 0009.

use serde::{Deserialize, Serialize};

/// Tipo de mídia das respostas de erro.
pub const MEDIA_TYPE: &str = "application/problem+json";

/// Tipo sem significado além do status HTTP (RFC 9457, seção 4.2.1).
pub const ABOUT_BLANK: &str = "about:blank";

/// Valores de `type` próprios do Mandacaru.
///
/// São parte do contrato: o cliente decide o que fazer por eles, nunca pelo
/// texto de `title` ou `detail`, e um valor publicado não muda.
pub mod problem_type {
    /// Entrada inválida; os campos vêm em `errors`.
    pub const VALIDATION_FAILED: &str = "/problems/validation-failed";
    /// Uma regra de negócio recusou o comando.
    pub const RULE_VIOLATION: &str = "/problems/rule-violation";
    /// O módulo não está ativo na assinatura do tenant.
    pub const MODULE_DISABLED: &str = "/problems/module-disabled";
    /// Outro comando gravou antes; pode ser repetido.
    pub const CONCURRENCY_CONFLICT: &str = "/problems/concurrency-conflict";
    /// O agregado tem outro nó dono, informado em `owner`.
    pub const NOT_OWNER: &str = "/problems/not-owner";
    /// O tenant está congelado para escrita.
    pub const TENANT_FROZEN: &str = "/problems/tenant-frozen";
}

/// Corpo de uma resposta de erro.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProblemDetails {
    /// URI que identifica o tipo do problema.
    #[serde(rename = "type")]
    pub kind: String,
    /// Resumo do tipo; não muda de uma ocorrência para outra.
    pub title: String,
    /// O mesmo status da resposta HTTP.
    pub status: u16,
    /// Explicação desta ocorrência, para a pessoa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// URI desta ocorrência (`urn:uuid:…`), que também vai para o log.
    pub instance: String,
    /// Extensão: cada campo recusado.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub errors: Vec<FieldError>,
    /// Extensão: nó dono do agregado, para onde o comando deve ir.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
}

/// Um campo recusado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldError {
    /// Mensagem para a pessoa.
    pub detail: String,
    /// JSON Pointer (RFC 6901) do campo, em forma de fragmento: `#/itens/0`.
    pub pointer: String,
}

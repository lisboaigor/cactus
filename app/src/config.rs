//! Configuração lida do ambiente: modo (nuvem, com o id da célula, ou nó), banco
//! (Postgres ou SQLite) e chave do nó.
//!
//! Nada tem padrão relativo à pasta atual: um nó iniciado de outro lugar não
//! pode criar, sem avisar, um banco vazio e uma identidade nova.

use std::path::PathBuf;

use laravel::config::Section;
use shared_kernel::{CellId, DeploymentMode, TenantId};

/// As variáveis de ambiente do Mandacaru, como texto.
#[derive(Clone, Section)]
pub struct MandacaruConfig {
    /// `node` ou `cloud`.
    #[env("MANDACARU_MODE")]
    pub mode: Option<String>,
    /// Tenant do nó (modo `no`).
    #[env("MANDACARU_TENANT")]
    pub tenant: Option<String>,
    /// Célula (modo `nuvem`).
    #[env("MANDACARU_CELL")]
    pub cell: Option<String>,
    /// Banco da aplicação. Na nuvem, o usuário não pode ignorar a RLS.
    #[env("MANDACARU_DATABASE_URL")]
    pub database_url: Option<String>,
    /// Banco com o usuário dono das tabelas, só para `mandacaru:migrate` na nuvem.
    #[env("MANDACARU_DATABASE_ADMIN_URL")]
    pub database_admin_url: Option<String>,
    /// Arquivo com a semente de 32 bytes da chave do nó.
    #[env("MANDACARU_NODE_KEY_FILE")]
    pub node_key_file: Option<String>,
    /// Conexões do pool na nuvem.
    #[env("MANDACARU_DATABASE_MAX_CONNECTIONS", default = 16)]
    pub database_max_connections: u32,
}

/// Configuração inválida.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ConfigError {
    /// Variável obrigatória ausente.
    #[error("defina a variável de ambiente {0}")]
    Missing(&'static str),
    /// `MANDACARU_MODE` com outro valor.
    #[error("MANDACARU_MODE deve ser `node` ou `cloud`")]
    Mode,
    /// Id que não é um UUID.
    #[error("{0} não é um UUID")]
    Id(&'static str),
}

/// A configuração já validada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// Nuvem ou nó.
    pub mode: DeploymentMode,
    /// Banco da aplicação.
    pub database_url: String,
    /// Arquivo da chave do nó.
    pub key_file: PathBuf,
    /// Conexões do pool na nuvem.
    pub max_connections: u32,
}

fn required<'a>(value: &'a Option<String>, name: &'static str) -> Result<&'a str, ConfigError> {
    value
        .as_deref()
        .filter(|value| !value.is_empty())
        .ok_or(ConfigError::Missing(name))
}

impl MandacaruConfig {
    /// Valida as variáveis para o modo pedido.
    ///
    /// # Errors
    ///
    /// Variável ausente ou ilegível.
    pub fn settings(&self) -> Result<Settings, ConfigError> {
        let mode = match required(&self.mode, "MANDACARU_MODE")? {
            "node" => DeploymentMode::Node {
                tenant: required(&self.tenant, "MANDACARU_TENANT")?
                    .parse::<TenantId>()
                    .map_err(|_| ConfigError::Id("MANDACARU_TENANT"))?,
            },
            "cloud" => DeploymentMode::Cloud {
                cell: required(&self.cell, "MANDACARU_CELL")?
                    .parse::<CellId>()
                    .map_err(|_| ConfigError::Id("MANDACARU_CELL"))?,
            },
            _ => return Err(ConfigError::Mode),
        };
        Ok(Settings {
            mode,
            database_url: required(&self.database_url, "MANDACARU_DATABASE_URL")?.to_owned(),
            key_file: required(&self.node_key_file, "MANDACARU_NODE_KEY_FILE")?.into(),
            max_connections: self.database_max_connections,
        })
    }
}

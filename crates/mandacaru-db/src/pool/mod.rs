//! Pool por modo de implantação.

pub mod cloud;
pub mod node;

/// Falhas ao abrir o pool.
#[derive(Debug, thiserror::Error)]
pub enum PoolError {
    /// URL que não é de um banco aceito no modo.
    #[error("URL de banco não suportada neste modo: use {expected}")]
    UnsupportedUrl {
        /// Prefixos aceitos.
        expected: &'static str,
    },
    /// Usuário de banco que ignoraria a RLS.
    #[error("o usuário do banco é superusuário ou tem BYPASSRLS; use um sem privilégio")]
    PrivilegedRole,
    /// Falha do driver ao conectar.
    #[error("falha ao conectar no banco: {0}")]
    Connect(#[from] sqlx::Error),
}

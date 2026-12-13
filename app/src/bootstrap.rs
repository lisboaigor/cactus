//! Monta o nó: banco do modo, migrations, chave e event store.
//!
//! Sem Laravel aqui, para a casca Tauri poder embarcar o mesmo nó.

use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::Arc,
};

use mandacaru_db::{DatabaseConnection, PoolError, connect_cloud, connect_node, migrate_node};
use mandacaru_eventstore::{SqlEventStore, has_log};
use mandacaru_node::{IdentityError, NodeConfig, NodeIdentity};
use shared_kernel::{DeploymentMode, EventStoreError};

use crate::config::Settings;

/// O nó montado, compartilhado por requisições, jobs e comandos.
pub struct Node {
    /// Modo, id e serviços.
    pub config: NodeConfig,
    /// Pool do modo.
    pub db: DatabaseConnection,
    /// Event store que sela com a chave deste nó.
    pub store: SqlEventStore,
}

/// Por que o nó não subiu.
#[derive(Debug, thiserror::Error)]
pub enum BootError {
    /// Falha ao abrir o banco.
    #[error(transparent)]
    Pool(#[from] PoolError),
    /// Falha ao migrar.
    #[error("falha nas migrations: {0}")]
    Migration(#[from] mandacaru_db::DbErr),
    /// Falha ao consultar o log.
    #[error(transparent)]
    Store(#[from] EventStoreError),
    /// Falha ao gerar a chave.
    #[error(transparent)]
    Identity(#[from] IdentityError),
    /// Falha ao ler ou gravar o arquivo da chave.
    #[error("arquivo da chave {path}: {source}")]
    KeyIo {
        /// Caminho.
        path: PathBuf,
        /// Erro do sistema.
        source: io::Error,
    },
    /// Arquivo que não tem 32 bytes.
    #[error("o arquivo {0} não é uma chave de nó (32 bytes)")]
    KeyFormat(PathBuf),
    /// Falha ao criar a pasta do banco.
    #[error("pasta do banco {path}: {source}")]
    DatabaseDir {
        /// Caminho.
        path: PathBuf,
        /// Erro do sistema.
        source: io::Error,
    },
    /// Chave ausente onde não pode ser gerada.
    #[error(
        "chave do nó não encontrada em {0}. Na nuvem ela é provisionada para a célula; \
         num nó com log, restaure o arquivo: outra chave não grava nos agregados existentes"
    )]
    KeyMissing(PathBuf),
}

/// Abre o banco, migra (no modo nó) e carrega a chave.
///
/// A chave só é gerada num nó sem log. Na nuvem, as instâncias da célula
/// compartilham uma chave provisionada: gerar uma por instância quebraria a
/// posse dos agregados. As migrations da nuvem rodam à parte, com o usuário
/// dono das tabelas (`mandacaru:migrate`).
///
/// # Errors
///
/// Banco inacessível, usuário privilegiado na nuvem ou chave ausente.
pub async fn boot(settings: &Settings) -> Result<Node, BootError> {
    let (db, may_create_key) = match settings.mode {
        DeploymentMode::Node { .. } => {
            create_parent_of_sqlite(&settings.database_url)?;
            let db = connect_node(&settings.database_url).await?;
            migrate_node(&db).await?;
            let empty = !has_log(&db).await?;
            (db, empty)
        }
        DeploymentMode::Cloud { .. } => {
            let db = connect_cloud(&settings.database_url, settings.max_connections).await?;
            (db, false)
        }
    };
    let identity = load_identity(&settings.key_file, may_create_key)?;
    let config = NodeConfig::new(settings.mode, identity.node_id());
    let store = SqlEventStore::new(db.clone(), Arc::new(identity));
    Ok(Node { config, db, store })
}

fn key_io(path: &Path) -> impl FnOnce(io::Error) -> BootError {
    let path = path.to_owned();
    move |source| BootError::KeyIo { path, source }
}

/// Lê a chave; se não existir e `may_create`, gera e grava.
///
/// O arquivo é provisório: a arquitetura pede o chaveiro do sistema.
fn load_identity(path: &Path, may_create: bool) -> Result<NodeIdentity, BootError> {
    match fs::read(path) {
        Ok(bytes) => {
            let seed: [u8; 32] = bytes
                .try_into()
                .map_err(|_| BootError::KeyFormat(path.to_owned()))?;
            Ok(NodeIdentity::from_seed(seed))
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            if !may_create {
                return Err(BootError::KeyMissing(path.to_owned()));
            }
            let identity = NodeIdentity::generate()?;
            write_new_key(path, &identity.to_seed()).map_err(key_io(path))?;
            Ok(identity)
        }
        Err(error) => Err(key_io(path)(error)),
    }
}

/// Grava a chave sem sobrescrever e, no Unix, legível só pelo dono.
fn write_new_key(path: &Path, seed: &[u8; 32]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    file.write_all(seed)?;
    file.sync_all()
}

/// O SQLite cria o arquivo, mas não a pasta.
fn create_parent_of_sqlite(url: &str) -> Result<(), BootError> {
    let Some(rest) = url.strip_prefix("sqlite:") else {
        return Ok(());
    };
    let path = rest.trim_start_matches("//");
    let path = Path::new(path.split('?').next().unwrap_or(path));
    if path.as_os_str() == ":memory:" {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| BootError::DatabaseDir {
            path: parent.to_owned(),
            source,
        })?;
    }
    Ok(())
}

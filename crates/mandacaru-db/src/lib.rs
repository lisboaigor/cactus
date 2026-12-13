//! Acesso ao banco: o único crate que importa sqlx diretamente.
//!
//! O pool é montado conforme o modo de implantação e envolvido numa
//! `DatabaseConnection` do SeaORM; o resto do código só enxerga essa conexão.

pub mod migrator;
pub mod pool;
pub mod rls;
pub mod transaction;

pub use migrator::{migrate_cloud, migrate_node};
pub use pool::{PoolError, cloud::connect_cloud, node::connect_node};
pub use sea_orm::{DatabaseConnection, DbErr};

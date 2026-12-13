//! Migrator do sea-orm-migration que junta as migrations da plataforma e de cada módulo.
//!
//! O esquema do domínio é portável (Postgres e SQLite). O que é só da nuvem
//! (RLS, funções SECURITY DEFINER) fica em migrations marcadas para esse modo.
//!
//! Regras de esquema para um tenant poder mudar de célula: nenhuma chave com
//! SERIAL ou sequência (ids UUIDv7; numeração fiscal é estado de agregado);
//! `tenant_id` em toda tabela e em todo índice único.

mod m20261213_000001_eventstore;

use sea_orm::{DatabaseConnection, DbErr};
use sea_orm_migration::{MigrationTrait, MigratorTrait};

use crate::rls;

/// Migrations de um nó de tenant único: só o esquema portável.
struct NodeMigrator;

impl MigratorTrait for NodeMigrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![Box::new(m20261213_000001_eventstore::Migration)]
    }
}

/// Migrations da nuvem: o esquema portável e, depois, a RLS.
struct CloudMigrator;

impl MigratorTrait for CloudMigrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        let mut migrations = NodeMigrator::migrations();
        migrations.push(Box::new(rls::Migration));
        migrations
    }
}

/// Aplica as migrations pendentes num nó.
///
/// # Errors
///
/// Falha do banco.
pub async fn migrate_node(db: &DatabaseConnection) -> Result<(), DbErr> {
    NodeMigrator::up(db, None).await
}

/// Aplica as migrations pendentes numa célula. A conexão é a do dono das
/// tabelas, não a da aplicação.
///
/// # Errors
///
/// Falha do banco.
pub async fn migrate_cloud(db: &DatabaseConnection) -> Result<(), DbErr> {
    CloudMigrator::up(db, None).await
}

//! Comandos de console do Mandacaru.

use laravel::{
    config::Section,
    console::{Console, command},
};
use mandacaru_db::{connect_node, migrate_cloud};
use shared_kernel::DeploymentMode;

use crate::config::{ConfigError, MandacaruConfig};

/// Aplica as migrations da célula, com o usuário dono das tabelas.
#[command("mandacaru:migrate")]
pub async fn migrate(
    config: Section<MandacaruConfig>,
    console: &mut Console,
) -> laravel::Result<()> {
    if let DeploymentMode::Node { .. } = config.settings()?.mode {
        console.info("No modo nó as migrations já rodam no boot.");
        return Ok(());
    }
    let url = config
        .database_admin_url
        .as_deref()
        .ok_or(ConfigError::Missing("MANDACARU_DATABASE_ADMIN_URL"))?;
    let db = connect_node(url).await?;
    migrate_cloud(&db).await?;
    console.success("Migrations da célula aplicadas.");
    Ok(())
}

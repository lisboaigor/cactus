//! Montagem da aplicação: configuração, serviços, rotas e o que roda no boot.

use laravel::{Application, foundation::ApplicationBuilder};

use crate::{
    bootstrap::{self, Node},
    config::MandacaruConfig,
    http, routes,
};

/// A aplicação, ainda por subir.
///
/// O nó (banco, chave, event store) é montado no boot: configuração errada
/// impede a subida em vez de falhar na primeira requisição.
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_errors(|errors, _| http::errors::register(errors))
        .with_services(|app| {
            app.singleton(async |app| {
                let config: &MandacaruConfig = app.config().section::<MandacaruConfig>();
                let settings = config.settings()?;
                Ok::<Node, laravel::Error>(bootstrap::boot(&settings).await?)
            });
        })
        .with_routing(|routing, _| {
            routing
                .api(routes::api::routes)
                .api_prefix("/v1")
                .health("/up");
        })
        .booted(async |app| {
            app.resolve::<Node>().await?;
            Ok(())
        })
}

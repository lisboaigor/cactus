//! Rotas `/v1`: por enquanto só a identificação do nó. Entram depois
//! `/v1/me/capabilities` e as rotas de cada módulo, vindas dos providers.

use laravel::prelude::*;

use crate::http::{handlers::node, middleware::tenant::tenant_scope};

/// Rotas sob `/v1`. Toda rota de dado fica dentro do escopo do tenant.
pub fn routes(route: &mut Router) {
    route.middleware(tenant_scope).group(|route| {
        route.get("/node", node::show);
    });
}

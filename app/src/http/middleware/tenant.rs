//! Abre o escopo do tenant da requisição.
//!
//! No modo nó, o tenant é o do próprio nó. Na nuvem, ele vem do token e a
//! autenticação ainda não existe: tudo é recusado. Nunca de cabeçalho, corpo ou
//! subdomínio.
//!
//! **Enquanto não há autenticação**, o nó só atende a própria máquina: um
//! pedido de outro endereço é recusado, mesmo com o servidor escutando na rede.
//! Atrás de um proxy local, o proxy responde por quem chama.

use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::Inject;
use mandacaru_tenancy::scope::with_tenant;

use crate::bootstrap::Node;

/// Roda o resto da requisição dentro do escopo do tenant, ou responde 403
/// (nuvem sem autenticação, ou nó chamado de outra máquina). Não é 401: a RFC
/// 9110 exige um desafio `WWW-Authenticate`, e ainda não há esquema a oferecer.
#[middleware]
pub async fn tenant_scope(
    node: Inject<Node>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if !request.ip().is_loopback() {
        laravel::abort!(403);
    }
    let Some(tenant) = node.config.mode.fixed_tenant() else {
        laravel::abort!(403);
    };
    Ok(with_tenant(tenant, next.run(request)).await)
}

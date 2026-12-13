//! `GET /v1/node`: identificação do nó.

use laravel::{OrAbort, prelude::*};
use mandacaru_contracts::v1::local_node::NodeInfo;
use mandacaru_tenancy::scope::current_tenant;

use crate::bootstrap::Node;

/// Quem é o nó e para qual tenant esta requisição vale.
pub async fn show(node: Inject<Node>) -> laravel::Result<Json<NodeInfo>> {
    let tenant = current_tenant().or_abort(403)?;
    let mode = if node.config.mode.is_cloud() {
        "cloud"
    } else {
        "node"
    };
    Ok(Json(NodeInfo {
        mode: mode.to_owned(),
        node_id: node.config.node_id.to_string(),
        tenant: tenant.to_string(),
    }))
}

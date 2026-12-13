//! Multitenancy: de onde vem o tenant, como ele viaja e quem pode cruzar a fronteira.
//!
//! Na nuvem, o tenant vem do token, nunca do subdomínio nem do corpo da
//! requisição; no nó de tenant único, o escopo é fixo. Uma task iniciada sem
//! escopo não enxerga dados. Entre nós, quem recebe o quê é decidido por
//! delegações assinadas e assinaturas de fluxo.

pub mod delegation;
pub mod elevation;
pub mod hierarchy;
pub mod scope;
pub mod stream_permissions;

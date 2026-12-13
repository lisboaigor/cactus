//! Host das extensões de terceiros: componentes WASM no Component Model,
//! executados pelo wasmtime, com a interface de `public/wit/mandacaru-host`.
//!
//! A extensão nunca toca o banco, o sistema de arquivos, as chaves das
//! carteiras nem o certificado fiscal: tudo passa pelas portas do host, sob o
//! escopo do tenant.

pub mod contributions;
pub mod host;
pub mod limits;
pub mod permissions;
pub mod registry;
pub mod runtime;

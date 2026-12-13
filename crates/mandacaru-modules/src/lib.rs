//! Módulos contratáveis: identidade, manifesto, permissões e capacidades.
//!
//! Dois tipos de módulo com o mesmo manifesto: os do Mandacaru, compilados no
//! binário e ligados por tenant (como o `Module` do geofencer), e as extensões
//! de terceiros, componentes WASM carregados por `mandacaru-extensions`.

pub mod capabilities;
pub mod contributions;
pub mod manifest;
pub mod module_id;
pub mod origin;
pub mod package_signature;
pub mod permission;

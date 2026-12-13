//! Casos de uso de Compras e fornecedores.
//!
//! Orquestra o domínio pelas portas; não conhece banco, HTTP nem fila.

pub mod commands;
pub mod manifest;
pub mod policies;
pub mod ports;
pub mod queries;

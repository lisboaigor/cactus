//! Casos de uso de Vendas e orçamentos.
//!
//! Orquestra o domínio pelas portas; não conhece banco, HTTP nem fila.

pub mod commands;
pub mod manifest;
pub mod policies;
pub mod ports;
pub mod queries;

//! Composition root do Mandacaru, sobre Laravel Rust.
//!
//! Único lugar que conhece todos os módulos: liga adaptadores às portas,
//! registra os providers e monta as rotas. Sem regra de negócio aqui.
//! O Laravel importa a biblioteca da aplicação como `app`, como no stable.
//!
//! É o mesmo binário nos dois modos (nuvem ou nó) e também a biblioteca que a
//! casca Tauri pode embarcar para rodar um nó dentro do app desktop.

mod application;
pub mod bootstrap;
pub mod broadcasting;
pub mod config;
pub mod console;
pub mod http;
pub mod jobs;
pub mod providers;
pub mod routes;
pub mod testing;
pub mod workflows;

pub use application::configure;

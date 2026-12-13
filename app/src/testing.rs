//! A aplicação como os testes HTTP a rodam.

use laravel::foundation::ApplicationBuilder;

/// A configuração de teste; quem testa acrescenta as variáveis `MANDACARU_*`.
pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "false"),
            ("CACHE_STORE", "memory"),
            ("SESSION_DRIVER", "memory"),
            ("QUEUE_CONNECTION", "sync"),
        ])
}

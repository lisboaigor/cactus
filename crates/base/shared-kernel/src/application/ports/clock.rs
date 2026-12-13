//! Relógio injetável, para regras de prazo e vigência testáveis.

use chrono::{DateTime, Utc};

/// Fonte da hora atual.
pub trait Clock: Send + Sync {
    /// Agora, em UTC.
    fn now(&self) -> DateTime<Utc>;
}

/// Relógio do sistema.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}

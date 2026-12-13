//! Gerador de ids injetável.

use uuid::Uuid;

/// Fonte de UUIDs novos.
pub trait IdGenerator: Send + Sync {
    /// Um UUID novo.
    fn next_uuid(&self) -> Uuid;
}

/// UUID v7 (ordenável pelo tempo), o padrão de todo id do Mandacaru.
#[derive(Debug, Clone, Copy, Default)]
pub struct UuidV7Generator;

impl IdGenerator for UuidV7Generator {
    fn next_uuid(&self) -> Uuid {
        Uuid::now_v7()
    }
}

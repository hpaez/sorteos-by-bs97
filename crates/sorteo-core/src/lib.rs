//! Motor del sorteo de Sorteos by BS97.
//!
//! Esta biblioteca no sabe nada de Twitch ni de la ventana: recibe mensajes del chat
//! y órdenes del streamer, y decide quién participa y quién gana. Así se prueba sola
//! con `cargo test`.

pub mod ajustes;
pub mod azar;
pub mod modelos;

pub use ajustes::{DistMode, EntryMode, Settings};
pub use azar::{Azar, AzarSeguro};
pub use modelos::{
    ChatMessage, ChatUser, DrawResult, HistoryEntry, HistoryItem, ManualUser, Millis,
};

/// Versión de la app, tomada de `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_es_la_3() {
        assert!(VERSION.starts_with("3."));
    }
}

//! Giveaway engine for Sorteos by BS97.
//!
//! This crate knows nothing about Twitch or the window: it takes chat messages and the
//! streamer's commands, and decides who takes part and who wins. That keeps it testable
//! on its own with `cargo test`.

pub mod announce;
pub mod chat;
pub mod chests;
pub mod clock;
pub mod credentials;
pub mod giveaway;
pub mod models;
pub mod modes;
pub mod random;
pub mod reroll;
pub mod rules;
pub mod settings;
pub mod storage;
pub mod tickets;
pub mod update;
pub mod winners;

pub use clock::{Clock, SystemClock};
pub use giveaway::{CommandError, Giveaway, RoundState};
pub use models::{
    ChatMessage, ChatUser, DrawResult, HistoryEntry, HistoryItem, ManualUser, Millis,
};
pub use settings::{DistMode, EntryMode, Language, Settings};

/// App version, taken from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_3() {
        assert!(VERSION.starts_with("3."));
    }
}

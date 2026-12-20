//! Twitch adapters.
//!
//! - [`irc`]: reading Twitch chat lines (`IRCv3` with tags) into domain values.
//! - [`chat`]: the live anonymous chat connection, with reconnection.
//! - [`backoff`]: how long to wait between reconnection attempts.

pub mod backoff;
pub mod chat;
pub mod irc;

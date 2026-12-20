//! Twitch adapters.
//!
//! - [`irc`]: reading Twitch chat lines (`IRCv3` with tags) into domain values.
//! - [`backoff`]: how long to wait between reconnection attempts.

pub mod backoff;
pub mod irc;

//! Twitch adapters.
//!
//! - [`auth`]: signing in with a code typed at twitch.tv/activate.
//! - [`irc`]: reading Twitch chat lines (`IRCv3` with tags) into domain values.
//! - [`chat`]: the live anonymous chat connection, with reconnection.
//! - [`session`]: a valid access token on demand, renewed once even when many ask (bug 6).
//! - [`eventsub`]: reading `EventSub` WebSocket messages (signed-in chat).
//! - [`eventsub_chat`]: the live signed-in chat connection through `EventSub`.
//! - [`helix`]: Twitch API calls (users, viewer list), retried once after a 401.
//! - [`bot`]: the app's bot server: announcements as `Sorteos_by_BS97`.
//! - [`backoff`]: how long to wait between reconnection attempts.

pub mod auth;
pub mod backoff;
pub mod bot;
pub mod chat;
pub mod eventsub;
pub mod eventsub_chat;
pub mod helix;
pub mod irc;
pub mod session;

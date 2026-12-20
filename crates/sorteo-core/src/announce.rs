//! Port: posting the app's messages in the channel's chat as the `Sorteos_by_BS97` bot.
//!
//! Announcements are a courtesy: when one fails, the giveaway carries on and the window shows
//! the reason (translated by `sorteo-i18n`).

use std::future::Future;

/// Why an announcement wasn't posted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnnounceError {
    /// Nobody is signed in with Twitch, or the sign-in ended.
    SignedOut,
    /// The signed-in account doesn't run the channel, or the streamer didn't let the bot in.
    NotAllowed,
    /// Twitch held the message (`AutoMod`, chat settings); its reason, for the log.
    Dropped(String),
    /// Too many announcements in a short time.
    RateLimited,
    /// The bot server or Twitch couldn't be reached, or failed.
    Unavailable,
}

/// Posts a ready-made sentence in the channel's chat.
pub trait Announcer: Send + Sync {
    fn announce(&self, text: &str) -> impl Future<Output = Result<(), AnnounceError>> + Send;
}

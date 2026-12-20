//! Port for keeping the streamer's Twitch sign-in between sessions.
//!
//! Tokens are secrets: they live in the operating system's credential store (an adapter),
//! never in the JSON files, and [`Credentials`] never prints them.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::models::Millis;

/// A signed-in Twitch user and their tokens.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Credentials {
    pub user_id: String,
    pub login: String,
    pub access_token: String,
    pub refresh_token: String,
    /// When the access token stops working (Unix ms).
    pub expires_at: Millis,
    /// Scopes Twitch granted.
    pub scopes: Vec<String>,
}

impl Credentials {
    /// Whether the access token is past (or within `margin` of) its expiry at `now`.
    #[must_use]
    pub fn is_expired(&self, now: Millis, margin: Millis) -> bool {
        now + margin >= self.expires_at
    }
}

impl fmt::Debug for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Credentials")
            .field("user_id", &self.user_id)
            .field("login", &self.login)
            .field("access_token", &"<redacted>")
            .field("refresh_token", &"<redacted>")
            .field("expires_at", &self.expires_at)
            .field("scopes", &self.scopes)
            .finish()
    }
}

/// Why the vault couldn't do its job.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VaultError {
    /// The credential store refused or isn't available.
    Unavailable,
    /// What was stored isn't valid; it was removed, so the streamer signs in again.
    Corrupt,
}

/// Why signing in with Twitch didn't finish.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignInError {
    /// Twitch or the bot server couldn't be reached.
    Network,
    /// The code expired, or the streamer declined, before approving.
    Expired,
    /// Twitch refused or answered something unexpected.
    Failed,
}

/// Port: secure storage for one set of [`Credentials`].
pub trait CredentialVault {
    /// The saved sign-in, if any.
    ///
    /// # Errors
    ///
    /// See [`VaultError`].
    fn load(&self) -> Result<Option<Credentials>, VaultError>;

    /// Replaces the saved sign-in.
    ///
    /// # Errors
    ///
    /// [`VaultError::Unavailable`] if the store refused.
    fn save(&self, credentials: &Credentials) -> Result<(), VaultError>;

    /// Signs out: removes the saved sign-in. Clearing an empty vault is fine.
    ///
    /// # Errors
    ///
    /// [`VaultError::Unavailable`] if the store refused.
    fn clear(&self) -> Result<(), VaultError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Credentials {
        Credentials {
            user_id: "1".into(),
            login: "bassote97".into(),
            access_token: "secret-access".into(),
            refresh_token: "secret-refresh".into(),
            expires_at: 10_000,
            scopes: vec!["user:read:chat".into()],
        }
    }

    #[test]
    fn debug_output_hides_tokens() {
        let text = format!("{:?}", sample());
        assert!(text.contains("bassote97"));
        assert!(!text.contains("secret"), "{text}");
    }

    #[test]
    fn expiry_includes_the_margin() {
        let c = sample();
        assert!(!c.is_expired(9_000, 500));
        assert!(c.is_expired(9_500, 500));
        assert!(c.is_expired(10_001, 0));
    }
}

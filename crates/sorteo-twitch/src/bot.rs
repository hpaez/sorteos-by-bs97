//! The app's bot server (the Cloudflare Worker in `server/`). It keeps the client secret, so
//! token requests go through it ([`crate::auth::DeviceLogin::via_server`]), and it posts in chat
//! as `Sorteos_by_BS97` once it has checked that the caller runs the channel.

use std::future::Future;
use std::sync::Arc;

use reqwest::StatusCode;
use serde::Deserialize;
use serde_json::json;
use sorteo_core::announce::{AnnounceError, Announcer};

use crate::helix::TokenSource;
use crate::session::SessionError;

/// Posts announcements in one channel through the bot server, with the streamer's own token.
pub struct BotAnnouncer<T> {
    http: reqwest::Client,
    url: String,
    tokens: Arc<T>,
    broadcaster_id: String,
}

#[derive(Deserialize)]
struct ServerError {
    #[serde(default)]
    message: String,
}

impl<T: TokenSource> BotAnnouncer<T> {
    /// For the channel `broadcaster_id`, via the server at `server` (its base URL).
    #[must_use]
    pub fn new(server: &str, tokens: Arc<T>, broadcaster_id: &str) -> Self {
        Self {
            http: reqwest::Client::new(),
            url: format!("{}/announce", server.trim_end_matches('/')),
            tokens,
            broadcaster_id: broadcaster_id.to_owned(),
        }
    }

    async fn post(&self, token: &str, text: &str) -> Result<reqwest::Response, AnnounceError> {
        self.http
            .post(&self.url)
            .bearer_auth(token)
            .json(&json!({ "broadcaster_id": self.broadcaster_id, "message": text }))
            .send()
            .await
            .map_err(|_| AnnounceError::Unavailable)
    }

    async fn send(&self, text: &str) -> Result<(), AnnounceError> {
        let token = self.tokens.access_token().await?;
        let mut response = self.post(&token, text).await?;
        if response.status() == StatusCode::UNAUTHORIZED {
            let token = self.tokens.token_rejected(&token).await?;
            response = self.post(&token, text).await?;
        }
        match response.status() {
            status if status.is_success() => Ok(()),
            StatusCode::UNAUTHORIZED => Err(AnnounceError::SignedOut),
            StatusCode::FORBIDDEN => Err(AnnounceError::NotAllowed),
            StatusCode::TOO_MANY_REQUESTS => Err(AnnounceError::RateLimited),
            StatusCode::UNPROCESSABLE_ENTITY => {
                let reason = response
                    .json::<ServerError>()
                    .await
                    .map(|e| e.message)
                    .unwrap_or_default();
                Err(AnnounceError::Dropped(reason))
            }
            _ => Err(AnnounceError::Unavailable),
        }
    }
}

impl<T: TokenSource> Announcer for BotAnnouncer<T> {
    fn announce(&self, text: &str) -> impl Future<Output = Result<(), AnnounceError>> + Send {
        self.send(text)
    }
}

impl From<SessionError> for AnnounceError {
    fn from(error: SessionError) -> Self {
        match error {
            SessionError::SignedOut => AnnounceError::SignedOut,
            SessionError::Unavailable(_) => AnnounceError::Unavailable,
        }
    }
}

#[cfg(test)]
#[path = "bot_tests.rs"]
mod tests;

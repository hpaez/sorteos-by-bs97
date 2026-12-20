//! Signing in with Twitch's Device Code Grant Flow: the app shows a code, the streamer types
//! it at twitch.tv/activate, and the app receives tokens. No browser redirect, no local server.
//!
//! Reference: <https://dev.twitch.tv/docs/authentication/getting-tokens-oauth/#device-code-grant-flow>

use std::time::Duration;

use serde::Deserialize;
use sorteo_core::credentials::{Credentials, SignInError};
use sorteo_core::models::Millis;

/// Twitch's OAuth server.
pub const ID_BASE: &str = "https://id.twitch.tv/oauth2";

/// What the streamer grants on first run: read chat as themselves, list viewers, and let the
/// `Sorteos_by_BS97` bot post in their chat.
pub const STREAMER_SCOPES: [&str; 3] = ["user:read:chat", "moderator:read:chatters", "channel:bot"];

const DEVICE_GRANT: &str = "urn:ietf:params:oauth:grant-type:device_code";

/// Why signing in didn't work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthError {
    /// Twitch couldn't be reached.
    Network,
    /// The code expired or was refused before the streamer approved it.
    Expired,
    /// Twitch rejected the request; `message` is Twitch's own text, for the log.
    Rejected { status: u16, message: String },
    /// Twitch answered with something unexpected.
    Malformed,
}

impl From<AuthError> for SignInError {
    fn from(error: AuthError) -> Self {
        match error {
            AuthError::Network => Self::Network,
            AuthError::Expired => Self::Expired,
            AuthError::Rejected { .. } | AuthError::Malformed => Self::Failed,
        }
    }
}

/// The code to show the streamer.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DeviceCode {
    pub device_code: String,
    /// What the streamer types, e.g. `ABCD-EFGH`.
    pub user_code: String,
    /// Where they type it.
    pub verification_uri: String,
    /// Seconds until the code expires.
    pub expires_in: u64,
    /// Seconds between checks.
    pub interval: u64,
}

/// Tokens as Twitch returns them.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub refresh_token: String,
    /// Seconds until the access token expires.
    pub expires_in: u64,
    #[serde(default)]
    pub scope: Vec<String>,
}

/// Who a token belongs to (`GET /oauth2/validate`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct TokenOwner {
    pub login: String,
    pub user_id: String,
}

#[derive(Deserialize)]
struct TwitchError {
    #[serde(default)]
    message: String,
}

/// Talks to Twitch's OAuth server for one registered app.
#[derive(Debug, Clone)]
pub struct DeviceLogin {
    http: reqwest::Client,
    base: String,
    /// Where tokens are requested: Twitch, or the bot server for a confidential app.
    token_base: String,
    client_id: String,
}

impl DeviceLogin {
    /// For the app with this (public) Client ID.
    #[must_use]
    pub fn new(client_id: &str) -> Self {
        Self::with_base(client_id, ID_BASE)
    }

    /// Same, against another server (tests).
    #[must_use]
    pub fn with_base(client_id: &str, base: &str) -> Self {
        let base = base.trim_end_matches('/').to_owned();
        Self {
            http: reqwest::Client::new(),
            token_base: base.clone(),
            base,
            client_id: client_id.to_owned(),
        }
    }

    /// Sends token requests (approval checks and renewals) through the app's bot server, which
    /// adds the client secret a confidential app needs. Codes and validation still go to Twitch.
    #[must_use]
    pub fn via_server(mut self, server: &str) -> Self {
        self.token_base = format!("{}/oauth2", server.trim_end_matches('/'));
        self
    }

    /// Step 1: asks Twitch for a code to show.
    ///
    /// # Errors
    ///
    /// See [`AuthError`].
    pub async fn start(&self, scopes: &[&str]) -> Result<DeviceCode, AuthError> {
        let form = [
            ("client_id", self.client_id.as_str()),
            ("scopes", &scopes.join(" ")),
        ];
        let response = self
            .http
            .post(format!("{}/device", self.base))
            .form(&form)
            .send()
            .await;
        read(response).await
    }

    /// Step 2: checks every `interval` seconds until the streamer approves, the code expires,
    /// or Twitch refuses.
    ///
    /// # Errors
    ///
    /// [`AuthError::Expired`] when the code runs out; otherwise see [`AuthError`].
    pub async fn wait_for_approval(
        &self,
        code: &DeviceCode,
        scopes: &[&str],
    ) -> Result<TokenResponse, AuthError> {
        let interval = Duration::from_secs(code.interval.max(1));
        let deadline = tokio::time::Instant::now() + Duration::from_secs(code.expires_in);
        loop {
            tokio::time::sleep(interval).await;
            if tokio::time::Instant::now() >= deadline {
                return Err(AuthError::Expired);
            }
            match self.poll(code, scopes).await {
                Err(AuthError::Rejected { message, .. })
                    if message == "authorization_pending" || message == "slow_down" => {}
                Err(AuthError::Rejected { status: 400, .. }) => return Err(AuthError::Expired),
                other => return other,
            }
        }
    }

    async fn poll(&self, code: &DeviceCode, scopes: &[&str]) -> Result<TokenResponse, AuthError> {
        let form = [
            ("client_id", self.client_id.as_str()),
            ("scopes", &scopes.join(" ")),
            ("device_code", code.device_code.as_str()),
            ("grant_type", DEVICE_GRANT),
        ];
        let response = self
            .http
            .post(format!("{}/token", self.token_base))
            .form(&form)
            .send()
            .await;
        read(response).await
    }

    /// Step 3: asks Twitch whose token it is.
    ///
    /// # Errors
    ///
    /// See [`AuthError`].
    pub async fn owner(&self, access_token: &str) -> Result<TokenOwner, AuthError> {
        let response = self
            .http
            .get(format!("{}/validate", self.base))
            .header("Authorization", format!("OAuth {access_token}"))
            .send()
            .await;
        read(response).await
    }

    /// Trades a refresh token for new tokens. A confidential app needs [`Self::via_server`].
    ///
    /// # Errors
    ///
    /// [`AuthError::Rejected`] with status 400 when the refresh token is no longer valid.
    pub async fn refresh(&self, refresh_token: &str) -> Result<TokenResponse, AuthError> {
        let form = [
            ("client_id", self.client_id.as_str()),
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
        ];
        let response = self
            .http
            .post(format!("{}/token", self.token_base))
            .form(&form)
            .send()
            .await;
        read(response).await
    }

    /// The whole sign-in after the code is shown: waits for approval and identifies the user.
    /// `now` is this PC's clock when called, to date the token's expiry.
    ///
    /// # Errors
    ///
    /// See [`AuthError`].
    pub async fn complete(
        &self,
        code: &DeviceCode,
        scopes: &[&str],
        now: impl Fn() -> Millis,
    ) -> Result<Credentials, AuthError> {
        let tokens = self.wait_for_approval(code, scopes).await?;
        let owner = self.owner(&tokens.access_token).await?;
        Ok(credentials(tokens, owner, now()))
    }
}

/// Combines Twitch's answers into what the vault keeps.
#[must_use]
pub fn credentials(tokens: TokenResponse, owner: TokenOwner, now: Millis) -> Credentials {
    Credentials {
        user_id: owner.user_id,
        login: owner.login,
        access_token: tokens.access_token,
        refresh_token: tokens.refresh_token,
        expires_at: expiry(now, tokens.expires_in),
        scopes: tokens.scope,
    }
}

/// When a token that lives `expires_in` seconds, received at `now`, expires.
pub(crate) fn expiry(now: Millis, expires_in: u64) -> Millis {
    let lifetime = Millis::try_from(expires_in).unwrap_or(Millis::MAX / 2_000);
    now.saturating_add(lifetime.saturating_mul(1_000))
}

/// Reads a JSON answer, turning Twitch's error bodies into [`AuthError::Rejected`].
async fn read<T: serde::de::DeserializeOwned>(
    response: reqwest::Result<reqwest::Response>,
) -> Result<T, AuthError> {
    let response = response.map_err(|_| AuthError::Network)?;
    let status = response.status();
    let body = response.bytes().await.map_err(|_| AuthError::Network)?;
    if status.is_success() {
        return serde_json::from_slice(&body).map_err(|_| AuthError::Malformed);
    }
    let message = serde_json::from_slice::<TwitchError>(&body)
        .map(|e| e.message)
        .unwrap_or_default();
    Err(AuthError::Rejected {
        status: status.as_u16(),
        message,
    })
}

#[cfg(test)]
#[path = "auth_tests.rs"]
mod tests;

//! Signing in with Twitch from the window: the code flow (token requests go through the bot
//! server, which holds the client secret) and the session kept in the credential vault.

use std::sync::Arc;

use serde::Serialize;
use sorteo_core::clock::{Clock, SystemClock};
use sorteo_core::credentials::{CredentialVault, SignInError};
use sorteo_twitch::auth::{DeviceCode, DeviceLogin, STREAMER_SCOPES};
use sorteo_twitch::session::Session;
use tokio::sync::Mutex;

/// The app registered in Twitch's developer console (public by design).
pub const CLIENT_ID: &str = "urscm89yb4w8gmq9fcbynpi4x5lh45";
/// The bot server (`server/`): renews tokens with the secret and posts as the bot.
pub const BOT_SERVER: &str = "https://sorteos-bot.hugo-paez.workers.dev";

/// The streamer's Twitch session, shared by everything that calls Twitch.
pub type AppSession<V> = Session<DeviceLogin, V, SystemClock>;

/// What the window shows while waiting: "type this code at this address".
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SignInCode {
    pub user_code: String,
    pub verification_uri: String,
    /// Seconds until the code stops working.
    pub expires_in: u64,
}

/// One sign-in at a time; a new start replaces a code that wasn't used.
pub struct SignIn<V> {
    login: DeviceLogin,
    session: Arc<AppSession<V>>,
    pending: Mutex<Option<DeviceCode>>,
}

impl<V: CredentialVault + Send + Sync> SignIn<V> {
    /// Restores the saved session from `vault`, if any.
    pub fn new(login: DeviceLogin, vault: V) -> Self {
        let session = Session::restore(login.clone(), vault, SystemClock);
        Self {
            login,
            session: Arc::new(session),
            pending: Mutex::new(None),
        }
    }

    /// The production setup: Twitch for codes, the bot server for tokens.
    pub fn for_app(vault: V) -> Self {
        Self::new(DeviceLogin::new(CLIENT_ID).via_server(BOT_SERVER), vault)
    }

    /// Asks Twitch for a code to show.
    ///
    /// # Errors
    ///
    /// See [`SignInError`].
    pub async fn start(&self) -> Result<SignInCode, SignInError> {
        let code = self.login.start(&STREAMER_SCOPES).await?;
        let shown = SignInCode {
            user_code: code.user_code.clone(),
            verification_uri: code.verification_uri.clone(),
            expires_in: code.expires_in,
        };
        *self.pending.lock().await = Some(code);
        Ok(shown)
    }

    /// Waits until the streamer approves the code from [`Self::start`], then keeps the session.
    /// Returns the streamer's login.
    ///
    /// # Errors
    ///
    /// [`SignInError::Expired`] without a code to wait for; otherwise see [`SignInError`].
    pub async fn finish(&self) -> Result<String, SignInError> {
        let code = self
            .pending
            .lock()
            .await
            .take()
            .ok_or(SignInError::Expired)?;
        let credentials = self
            .login
            .complete(&code, &STREAMER_SCOPES, || SystemClock.now())
            .await?;
        let login = credentials.login.clone();
        self.session.signed_in(credentials).await;
        Ok(login)
    }

    /// The signed-in streamer's login, if any.
    pub async fn user(&self) -> Option<String> {
        self.session.user().await.map(|(_, login)| login)
    }

    pub async fn sign_out(&self) {
        self.session.sign_out().await;
    }
}

#[cfg(test)]
#[path = "sign_in_tests.rs"]
mod tests;

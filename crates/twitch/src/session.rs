//! The signed-in session: hands out a valid access token, renewing it when needed.
//!
//! Fixes bug 6. In the C# app two renewals could run at once; Twitch refresh tokens are
//! single-use, so the second one failed and logged the streamer out. Here the credentials
//! sit behind one async lock that is held during a renewal, so concurrent callers wait for
//! that renewal and reuse its result. Only a refused refresh token signs the streamer out;
//! a network problem keeps the session for the next attempt.

use std::future::Future;

use sorteo_core::clock::Clock;
use sorteo_core::credentials::{CredentialVault, Credentials};
use sorteo_core::models::Millis;
use tokio::sync::Mutex;

use crate::auth::{AuthError, DeviceLogin, TokenResponse, expiry};

/// Renew this long before the access token expires.
pub const REFRESH_MARGIN: Millis = 5 * 60_000;

/// Port: something that can renew tokens (Twitch directly, or the bot server).
pub trait Refresher: Send + Sync {
    /// # Errors
    ///
    /// [`AuthError::Rejected`] with status 400 when the refresh token is no longer valid.
    fn refresh(
        &self,
        refresh_token: &str,
    ) -> impl Future<Output = Result<TokenResponse, AuthError>> + Send;
}

impl Refresher for DeviceLogin {
    fn refresh(
        &self,
        refresh_token: &str,
    ) -> impl Future<Output = Result<TokenResponse, AuthError>> + Send {
        DeviceLogin::refresh(self, refresh_token)
    }
}

/// Why no token can be handed out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionError {
    /// Nobody is signed in, or Twitch refused the refresh token: sign in again.
    SignedOut,
    /// The renewal failed for another reason; the session is kept and can be retried.
    Unavailable(AuthError),
}

/// The streamer's session. Share it (e.g. in an `Arc`) between all tasks that call Twitch.
pub struct Session<R, V, C> {
    credentials: Mutex<Option<Credentials>>,
    refresher: R,
    vault: V,
    clock: C,
}

impl<R: Refresher, V: CredentialVault, C: Clock> Session<R, V, C> {
    /// Starts from whatever the vault holds (a vault error counts as signed out).
    pub fn restore(refresher: R, vault: V, clock: C) -> Self {
        let saved = vault.load().ok().flatten();
        Self {
            credentials: Mutex::new(saved),
            refresher,
            vault,
            clock,
        }
    }

    /// After a successful sign-in: keeps and saves the new credentials.
    pub async fn signed_in(&self, credentials: Credentials) {
        // The vault changes only under the lock: a renewal in progress saves its tokens when it
        // ends, and would otherwise put back the ones of the previous session.
        let mut guard = self.credentials.lock().await;
        // A vault failure only means signing in again next time.
        let _ = self.vault.save(&credentials);
        *guard = Some(credentials);
    }

    /// Forgets the session here and in the vault, after any renewal in progress.
    pub async fn sign_out(&self) {
        let mut guard = self.credentials.lock().await;
        let _ = self.vault.clear();
        *guard = None;
    }

    /// Who is signed in, if anyone.
    pub async fn user(&self) -> Option<(String, String)> {
        let guard = self.credentials.lock().await;
        guard.as_ref().map(|c| (c.user_id.clone(), c.login.clone()))
    }

    /// A token that is valid for at least [`REFRESH_MARGIN`], renewing it first if needed.
    ///
    /// # Errors
    ///
    /// See [`SessionError`].
    pub async fn access_token(&self) -> Result<String, SessionError> {
        let mut guard = self.credentials.lock().await;
        let current = guard.as_ref().ok_or(SessionError::SignedOut)?;
        if !current.is_expired(self.clock.now(), REFRESH_MARGIN) {
            return Ok(current.access_token.clone());
        }
        self.renew(&mut guard).await
    }

    /// Twitch answered 401 to `rejected`: renew, unless another task already did.
    ///
    /// # Errors
    ///
    /// See [`SessionError`].
    pub async fn token_rejected(&self, rejected: &str) -> Result<String, SessionError> {
        let mut guard = self.credentials.lock().await;
        let current = guard.as_ref().ok_or(SessionError::SignedOut)?;
        if current.access_token != rejected {
            return Ok(current.access_token.clone());
        }
        self.renew(&mut guard).await
    }

    /// Runs one renewal while holding the lock, so nobody else can start another.
    async fn renew(&self, slot: &mut Option<Credentials>) -> Result<String, SessionError> {
        let Some(current) = slot.as_ref() else {
            return Err(SessionError::SignedOut);
        };
        match self.refresher.refresh(&current.refresh_token).await {
            Ok(tokens) => {
                let renewed = renewed(current, tokens, self.clock.now());
                let _ = self.vault.save(&renewed);
                let token = renewed.access_token.clone();
                *slot = Some(renewed);
                Ok(token)
            }
            Err(AuthError::Rejected {
                status: 400 | 401, ..
            }) => {
                let _ = self.vault.clear();
                *slot = None;
                Err(SessionError::SignedOut)
            }
            Err(other) => Err(SessionError::Unavailable(other)),
        }
    }
}

/// The same user with fresh tokens.
fn renewed(old: &Credentials, tokens: TokenResponse, now: Millis) -> Credentials {
    Credentials {
        access_token: tokens.access_token,
        refresh_token: tokens.refresh_token,
        expires_at: expiry(now, tokens.expires_in),
        scopes: if tokens.scope.is_empty() {
            old.scopes.clone()
        } else {
            tokens.scope
        },
        ..old.clone()
    }
}

#[cfg(test)]
#[path = "session_tests.rs"]
mod tests;

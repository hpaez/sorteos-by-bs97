//! Twitch's Helix API: the calls the app needs, with one retry after a 401.
//!
//! Reference: <https://dev.twitch.tv/docs/api/reference/>

use std::future::Future;

use serde::Deserialize;
use sorteo_core::clock::Clock;
use sorteo_core::credentials::CredentialVault;

use crate::session::{Refresher, Session, SessionError};

/// Twitch's API server.
pub const HELIX_BASE: &str = "https://api.twitch.tv/helix";
/// Safety stop for pagination (100 pages × 1000 = 100k people).
const MAX_PAGES: usize = 100;

/// Port: hands out access tokens (implemented by [`Session`]).
pub trait TokenSource: Send + Sync {
    /// A valid token.
    fn access_token(&self) -> impl Future<Output = Result<String, SessionError>> + Send;
    /// Twitch refused `token`: a replacement.
    fn token_rejected(
        &self,
        token: &str,
    ) -> impl Future<Output = Result<String, SessionError>> + Send;
}

impl<R, V, C> TokenSource for Session<R, V, C>
where
    R: Refresher,
    V: CredentialVault + Send + Sync,
    C: Clock + Send + Sync,
{
    fn access_token(&self) -> impl Future<Output = Result<String, SessionError>> + Send {
        Session::access_token(self)
    }
    fn token_rejected(
        &self,
        token: &str,
    ) -> impl Future<Output = Result<String, SessionError>> + Send {
        Session::token_rejected(self, token)
    }
}

/// Why a Helix call failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HelixError {
    Session(SessionError),
    Network,
    /// 403 on the viewer list: the signed-in account is neither the streamer nor a moderator.
    NotModerator,
    /// Any other refusal; `message` is Twitch's text, for the log.
    Rejected {
        status: u16,
        message: String,
    },
    Malformed,
}

/// Someone in a channel's chat.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Chatter {
    pub user_login: String,
    pub user_name: String,
}

/// A Twitch account.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct User {
    pub id: String,
    pub login: String,
    pub display_name: String,
}

#[derive(Deserialize)]
struct Page<T> {
    data: Vec<T>,
    #[serde(default)]
    pagination: Pagination,
}

#[derive(Default, Deserialize)]
struct Pagination {
    cursor: Option<String>,
}

#[derive(Deserialize)]
struct TwitchError {
    #[serde(default)]
    message: String,
}

/// Helix client for one app and one session.
pub struct Helix<T> {
    http: reqwest::Client,
    base: String,
    client_id: String,
    tokens: T,
}

impl<T: TokenSource> Helix<T> {
    #[must_use]
    pub fn new(client_id: &str, tokens: T) -> Self {
        Self::with_base(client_id, tokens, HELIX_BASE)
    }

    /// Same, against another server (tests).
    #[must_use]
    pub fn with_base(client_id: &str, tokens: T, base: &str) -> Self {
        Self {
            http: reqwest::Client::new(),
            base: base.trim_end_matches('/').to_owned(),
            client_id: client_id.to_owned(),
            tokens,
        }
    }

    /// The account with this login, if it exists.
    ///
    /// # Errors
    ///
    /// See [`HelixError`].
    pub async fn user(&self, login: &str) -> Result<Option<User>, HelixError> {
        let page: Page<User> = self.get("/users", &[("login", login)]).await?;
        Ok(page.data.into_iter().next())
    }

    /// Everyone connected to `broadcaster_id`'s chat, including those who never write.
    /// `moderator_id` is the signed-in user (the streamer or one of their moderators).
    ///
    /// # Errors
    ///
    /// [`HelixError::NotModerator`] if Twitch refuses the list; otherwise see [`HelixError`].
    pub async fn chatters(
        &self,
        broadcaster_id: &str,
        moderator_id: &str,
    ) -> Result<Vec<Chatter>, HelixError> {
        let mut all = Vec::new();
        let mut cursor: Option<String> = None;
        for _ in 0..MAX_PAGES {
            let mut query = vec![
                ("broadcaster_id", broadcaster_id),
                ("moderator_id", moderator_id),
                ("first", "1000"),
            ];
            if let Some(after) = cursor.as_deref() {
                query.push(("after", after));
            }
            let page: Page<Chatter> = match self.get("/chat/chatters", &query).await {
                Err(HelixError::Rejected { status: 403, .. }) => {
                    return Err(HelixError::NotModerator);
                }
                other => other?,
            };
            all.extend(page.data);
            cursor = page.pagination.cursor.filter(|c| !c.is_empty());
            if cursor.is_none() {
                break;
            }
        }
        Ok(all)
    }

    /// Creates an `EventSub` subscription (`POST /eventsub/subscriptions`).
    ///
    /// # Errors
    ///
    /// See [`HelixError`].
    pub async fn subscribe(&self, body: &serde_json::Value) -> Result<(), HelixError> {
        let _: serde_json::Value = self
            .send(
                reqwest::Method::POST,
                "/eventsub/subscriptions",
                &[],
                Some(body),
            )
            .await?;
        Ok(())
    }

    async fn get<R: serde::de::DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
    ) -> Result<R, HelixError> {
        self.send(reqwest::Method::GET, path, query, None).await
    }

    /// Sends with the app's headers; on 401, gets a new token and tries once more.
    async fn send<R: serde::de::DeserializeOwned>(
        &self,
        method: reqwest::Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<&serde_json::Value>,
    ) -> Result<R, HelixError> {
        let mut token = self
            .tokens
            .access_token()
            .await
            .map_err(HelixError::Session)?;
        for attempt in 0..2 {
            let mut request = self
                .http
                .request(method.clone(), format!("{}{path}", self.base))
                .query(query)
                .header("Client-Id", &self.client_id)
                .bearer_auth(&token);
            if let Some(body) = body {
                request = request.json(body);
            }
            let response = request.send().await.map_err(|_| HelixError::Network)?;
            let status = response.status();
            let body = response.bytes().await.map_err(|_| HelixError::Network)?;
            if status.is_success() {
                return serde_json::from_slice(&body).map_err(|_| HelixError::Malformed);
            }
            if status.as_u16() == 401 && attempt == 0 {
                token = self
                    .tokens
                    .token_rejected(&token)
                    .await
                    .map_err(HelixError::Session)?;
                continue;
            }
            let message = serde_json::from_slice::<TwitchError>(&body)
                .map(|e| e.message)
                .unwrap_or_default();
            return Err(HelixError::Rejected {
                status: status.as_u16(),
                message,
            });
        }
        Err(HelixError::Session(SessionError::SignedOut))
    }
}

#[cfg(test)]
#[path = "helix_tests.rs"]
mod tests;

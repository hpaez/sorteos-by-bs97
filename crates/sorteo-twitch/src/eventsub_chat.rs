//! Live chat through `EventSub` while signed in.
//!
//! [`EventSubChat::connect`] starts a Tokio task that connects, subscribes to
//! `channel.chat.message` within Twitch's 10 s window, and reports [`ChatUpdate`]s like the
//! anonymous chat. When Twitch moves the session (`session_reconnect`) the new connection is
//! opened before the old one is dropped, so nothing is lost and no new subscription is needed.
//! A lost connection is retried with [`Backoff`] and subscribes again.

use std::future::Future;
use std::time::Duration;

use futures_util::StreamExt;
use sorteo_core::chat::ChatStatus;
use sorteo_core::clock::Clock;
use tokio::net::TcpStream;
use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

use crate::backoff::Backoff;
use crate::chat::ChatUpdate;
use crate::eventsub::{self, EventSubMessage};
use crate::helix::{Helix, HelixError, TokenSource};

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// Extra silence allowed beyond Twitch's keepalive before the connection counts as dead.
const KEEPALIVE_GRACE: Duration = Duration::from_secs(5);

/// Port: subscribes a fresh `EventSub` session to the channel's chat.
pub trait ChatSubscriber: Send + Sync + 'static {
    fn subscribe(&self, session_id: &str) -> impl Future<Output = Result<(), HelixError>> + Send;
}

/// [`ChatSubscriber`] through Helix, for `broadcaster_id`'s chat read as `user_id`.
pub struct HelixSubscriber<T> {
    pub helix: std::sync::Arc<Helix<T>>,
    pub broadcaster_id: String,
    pub user_id: String,
}

impl<T: TokenSource + 'static> ChatSubscriber for HelixSubscriber<T> {
    fn subscribe(&self, session_id: &str) -> impl Future<Output = Result<(), HelixError>> + Send {
        let body = eventsub::chat_subscription(&self.broadcaster_id, &self.user_id, session_id);
        async move { self.helix.subscribe(&body).await }
    }
}

/// A running signed-in chat connection. Dropping it stops the task.
pub struct EventSubChat {
    stop: Option<oneshot::Sender<()>>,
    task: JoinHandle<()>,
}

impl EventSubChat {
    /// Connects to `endpoint` (normally [`eventsub::ENDPOINT`]) and starts reading.
    ///
    /// # Panics
    ///
    /// If called outside a Tokio runtime.
    pub fn connect<S, C>(
        endpoint: &str,
        subscriber: S,
        clock: C,
    ) -> (Self, mpsc::UnboundedReceiver<ChatUpdate>)
    where
        S: ChatSubscriber,
        C: Clock + Send + Sync + 'static,
    {
        let (tx, rx) = mpsc::unbounded_channel();
        let (stop, stopped) = oneshot::channel();
        let runner = Runner {
            endpoint: endpoint.to_owned(),
            subscriber,
            clock,
            tx,
        };
        let task = tokio::spawn(runner.run(stopped));
        let chat = Self {
            stop: Some(stop),
            task,
        };
        (chat, rx)
    }

    /// Leaves and waits for the task; the last update is `Status(Off)`.
    pub async fn disconnect(mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        let _ = (&mut self.task).await;
    }
}

impl Drop for EventSubChat {
    fn drop(&mut self) {
        self.task.abort();
    }
}

enum End {
    Dropped,
    Refused,
    Stopped,
}

struct Runner<S, C> {
    endpoint: String,
    subscriber: S,
    clock: C,
    tx: mpsc::UnboundedSender<ChatUpdate>,
}

impl<S: ChatSubscriber, C: Clock> Runner<S, C> {
    async fn run(self, mut stopped: oneshot::Receiver<()>) {
        let mut backoff = Backoff::default();
        let mut status = ChatStatus::Connecting;
        let last = loop {
            self.send(ChatUpdate::Status(status));
            status = ChatStatus::Reconnecting;
            match self.session(&mut stopped, &mut backoff).await {
                End::Stopped => break ChatStatus::Off,
                End::Refused => break ChatStatus::Refused,
                End::Dropped => tokio::select! {
                    () = tokio::time::sleep(backoff.next_delay()) => {}
                    _ = &mut stopped => break ChatStatus::Off,
                },
            }
        };
        self.send(ChatUpdate::Status(last));
    }

    async fn session(&self, stopped: &mut oneshot::Receiver<()>, backoff: &mut Backoff) -> End {
        let Some((mut ws, mut keepalive)) = self.open(&self.endpoint).await else {
            return End::Dropped;
        };
        let Some(session_id) = keepalive.session_id.take() else {
            return End::Dropped;
        };
        match self.subscriber.subscribe(&session_id).await {
            Ok(()) => {}
            Err(HelixError::Network | HelixError::Malformed) => return End::Dropped,
            Err(_) => return End::Refused,
        }
        backoff.reset();
        self.send(ChatUpdate::Status(ChatStatus::Live));
        loop {
            let frame = tokio::select! {
                frame = tokio::time::timeout(keepalive.limit, ws.next()) => match frame {
                    Ok(Some(Ok(frame))) => frame,
                    Ok(Some(Err(_)) | None) | Err(_) => return End::Dropped,
                },
                _ = &mut *stopped => {
                    let _ = ws.close(None).await;
                    return End::Stopped;
                }
            };
            let Message::Text(text) = frame else {
                if matches!(frame, Message::Close(_)) {
                    return End::Dropped;
                }
                continue;
            };
            match eventsub::interpret(&text, self.clock.now()) {
                Ok(EventSubMessage::Chat(m)) => {
                    if !self.send(ChatUpdate::Message(m)) {
                        return End::Stopped;
                    }
                }
                Ok(EventSubMessage::Reconnect { url }) => {
                    // Open the new connection first; subscriptions move with the session.
                    let Some((new_ws, new_keepalive)) = self.open(&url).await else {
                        return End::Dropped;
                    };
                    let _ = ws.close(None).await;
                    ws = new_ws;
                    keepalive = new_keepalive;
                }
                Ok(EventSubMessage::Revoked { .. }) => return End::Refused,
                Ok(_) | Err(_) => {}
            }
        }
    }

    /// Connects and waits for the welcome message.
    async fn open(&self, url: &str) -> Option<(Socket, Welcome)> {
        let (mut ws, _) = tokio_tungstenite::connect_async(url).await.ok()?;
        let first = tokio::time::timeout(Duration::from_secs(15), ws.next()).await;
        let Ok(Some(Ok(Message::Text(text)))) = first else {
            return None;
        };
        match eventsub::interpret(&text, self.clock.now()) {
            Ok(EventSubMessage::Welcome {
                session_id,
                keepalive_secs,
            }) => Some((
                ws,
                Welcome {
                    session_id: Some(session_id),
                    limit: Duration::from_secs(keepalive_secs) + KEEPALIVE_GRACE,
                },
            )),
            _ => None,
        }
    }

    fn send(&self, update: ChatUpdate) -> bool {
        self.tx.send(update).is_ok()
    }
}

struct Welcome {
    session_id: Option<String>,
    limit: Duration,
}

#[cfg(test)]
#[path = "eventsub_chat_tests.rs"]
mod tests;

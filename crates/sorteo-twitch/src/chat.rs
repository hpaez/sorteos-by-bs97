//! Live, read-only connection to a channel's chat, anonymous (no account needed).
//!
//! [`AnonymousChat::connect`] starts a background task on the current Tokio runtime and
//! returns the updates as a channel. The task reconnects by itself: right away when Twitch
//! sends `RECONNECT`, otherwise with [`Backoff`]. Messages are stamped with the given
//! [`Clock`], this PC's clock.

use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use sorteo_core::chat::ChatStatus;
use sorteo_core::clock::Clock;
use sorteo_core::models::ChatMessage;
use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;
use tokio_tungstenite::tungstenite::Message;

use crate::backoff::Backoff;
use crate::irc::{self, ChatEvent};

/// Twitch's chat endpoint for WebSocket clients.
pub const ENDPOINT: &str = "wss://irc-ws.chat.twitch.tv:443";

/// Something the app needs to know.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatUpdate {
    Status(ChatStatus),
    Message(ChatMessage),
    /// Permanent ban of this login.
    Banned(String),
}

/// Connection settings; the defaults are Twitch's.
#[derive(Debug, Clone)]
pub struct ChatOptions {
    pub endpoint: String,
    /// How long to wait for Twitch to confirm the channel before reporting it as not found.
    pub join_timeout: Duration,
    /// Picks the `justinfan` nick.
    pub nick_number: u32,
}

impl Default for ChatOptions {
    fn default() -> Self {
        Self {
            endpoint: ENDPOINT.to_owned(),
            join_timeout: Duration::from_secs(8),
            nick_number: 41_597,
        }
    }
}

/// A running chat connection. Dropping it stops the task.
pub struct AnonymousChat {
    stop: Option<oneshot::Sender<()>>,
    task: JoinHandle<()>,
}

impl AnonymousChat {
    /// Joins `channel` (a valid login) and starts reading.
    ///
    /// # Panics
    ///
    /// If called outside a Tokio runtime.
    pub fn connect<C>(
        channel: &str,
        options: ChatOptions,
        clock: C,
    ) -> (Self, mpsc::UnboundedReceiver<ChatUpdate>)
    where
        C: Clock + Send + Sync + 'static,
    {
        let (tx, rx) = mpsc::unbounded_channel();
        let (stop, stopped) = oneshot::channel();
        let runner = Runner {
            channel: channel.to_owned(),
            options,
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

    /// Leaves the chat and waits for the task to finish; the last update is `Status(Off)`.
    pub async fn disconnect(mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        let _ = (&mut self.task).await;
    }
}

impl Drop for AnonymousChat {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// How a session ended.
enum End {
    /// Twitch asked us to reconnect: do it now.
    Reconnect,
    /// The connection failed or dropped: wait, then retry.
    Dropped,
    /// Stopped on purpose, or nobody listens anymore.
    Stopped,
}

struct Runner<C> {
    channel: String,
    options: ChatOptions,
    clock: C,
    tx: mpsc::UnboundedSender<ChatUpdate>,
}

impl<C: Clock> Runner<C> {
    async fn run(self, mut stopped: oneshot::Receiver<()>) {
        let mut backoff = Backoff::default();
        let mut status = ChatStatus::Connecting;
        loop {
            self.send(ChatUpdate::Status(status));
            status = ChatStatus::Reconnecting;
            match self.session(&mut stopped, &mut backoff).await {
                End::Stopped => break,
                End::Reconnect => {}
                End::Dropped => {
                    tokio::select! {
                        () = tokio::time::sleep(backoff.next_delay()) => {}
                        _ = &mut stopped => break,
                    }
                }
            }
        }
        self.send(ChatUpdate::Status(ChatStatus::Off));
    }

    async fn session(&self, stopped: &mut oneshot::Receiver<()>, backoff: &mut Backoff) -> End {
        let connect = tokio_tungstenite::connect_async(self.options.endpoint.as_str());
        let mut ws = tokio::select! {
            result = connect => match result {
                Ok((ws, _)) => ws,
                Err(_) => return End::Dropped,
            },
            _ = &mut *stopped => return End::Stopped,
        };
        for line in irc::anonymous_login(&self.channel, self.options.nick_number) {
            if ws.send(Message::text(line)).await.is_err() {
                return End::Dropped;
            }
        }
        let join_deadline = tokio::time::sleep(self.options.join_timeout);
        tokio::pin!(join_deadline);
        let mut joined = false;
        let mut warned = false;
        loop {
            let frame = tokio::select! {
                frame = ws.next() => frame,
                () = &mut join_deadline, if !joined && !warned => {
                    warned = true;
                    self.send(ChatUpdate::Status(ChatStatus::ChannelNotFound));
                    continue;
                }
                _ = &mut *stopped => {
                    let _ = ws.close(None).await;
                    return End::Stopped;
                }
            };
            let text = match frame {
                Some(Ok(Message::Text(text))) => text,
                Some(Ok(Message::Close(_)) | Err(_)) | None => return End::Dropped,
                Some(Ok(_)) => continue,
            };
            for line in text.split("\r\n").filter(|l| !l.is_empty()) {
                let update = match irc::interpret(line, self.clock.now()) {
                    Some(ChatEvent::Message(m)) => ChatUpdate::Message(m),
                    Some(ChatEvent::Banned(login)) => ChatUpdate::Banned(login),
                    Some(ChatEvent::Joined) if !joined => {
                        joined = true;
                        backoff.reset();
                        ChatUpdate::Status(ChatStatus::Live)
                    }
                    None | Some(ChatEvent::Joined) => continue,
                    Some(ChatEvent::Ping(token)) => {
                        if ws
                            .send(Message::text(format!("PONG :{token}")))
                            .await
                            .is_err()
                        {
                            return End::Dropped;
                        }
                        continue;
                    }
                    Some(ChatEvent::Reconnect) => return End::Reconnect,
                };
                if !self.send(update) {
                    return End::Stopped;
                }
            }
        }
    }

    /// False once the app stopped listening.
    fn send(&self, update: ChatUpdate) -> bool {
        self.tx.send(update).is_ok()
    }
}

#[cfg(test)]
#[path = "chat_tests.rs"]
mod tests;

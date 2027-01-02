//! Reads the channel's chat into the engine and tells the window what changed.
//!
//! The anonymous connection needs no sign-in and also reports bans; Twitch's own chat
//! timestamps are never used (bug 2).

use std::sync::Arc;

use serde::Serialize;
use sorteo_core::chat::ChatStatus;
use sorteo_core::clock::SystemClock;
use sorteo_core::storage::Store;
use sorteo_twitch::chat::{AnonymousChat, ChatOptions, ChatUpdate};
use tokio::sync::Mutex;

use crate::events::Events;
use crate::state::AppState;

/// [`ChatStatus`] as the window receives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    Connecting,
    Live,
    Reconnecting,
    ChannelNotFound,
    Refused,
    Off,
}

impl From<ChatStatus> for Status {
    fn from(status: ChatStatus) -> Self {
        match status {
            ChatStatus::Connecting => Self::Connecting,
            ChatStatus::Live => Self::Live,
            ChatStatus::Reconnecting => Self::Reconnecting,
            ChatStatus::ChannelNotFound => Self::ChannelNotFound,
            ChatStatus::Refused => Self::Refused,
            ChatStatus::Off => Self::Off,
        }
    }
}

/// At most one connection at a time.
#[derive(Default)]
pub struct ChatRunner {
    current: Mutex<Option<AnonymousChat>>,
}

impl ChatRunner {
    /// Leaves any previous channel and starts reading `channel`. Must run inside the Tokio
    /// runtime.
    pub async fn connect<S: Store + Send + Sync + 'static>(
        &self,
        state: Arc<AppState<S>>,
        events: Arc<dyn Events>,
        channel: &str,
    ) {
        self.disconnect().await;
        let (chat, mut updates) =
            AnonymousChat::connect(channel, ChatOptions::default(), SystemClock);
        *self.current.lock().await = Some(chat);
        tokio::spawn(async move {
            while let Some(update) = updates.recv().await {
                apply(&state, events.as_ref(), update);
            }
        });
    }

    pub async fn disconnect(&self) {
        if let Some(chat) = self.current.lock().await.take() {
            chat.disconnect().await;
        }
    }
}

fn apply<S: Store>(state: &AppState<S>, events: &dyn Events, update: ChatUpdate) {
    match update {
        ChatUpdate::Status(status) => {
            if matches!(status, ChatStatus::ChannelNotFound | ChatStatus::Refused) {
                let text = state.translator();
                let channel = state.channel();
                state.report(text.chat_failed(&channel, status == ChatStatus::ChannelNotFound));
            }
            events.chat_status(status.into());
        }
        ChatUpdate::Message(message) => {
            state.with_giveaway(|g| g.on_chat(&message));
            events.participants_changed();
        }
        ChatUpdate::Banned(login) => {
            state.with_giveaway(|g| g.ban(&login));
            events.participants_changed();
        }
    }
}

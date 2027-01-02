//! Reads the channel's chat into the engine and tells the window what changed.
//!
//! The anonymous connection needs no sign-in and also reports bans; Twitch's own chat
//! timestamps are never used (bug 2).

use serde::Serialize;
use sorteo_core::chat::ChatStatus;
use sorteo_core::clock::SystemClock;
use sorteo_storage::JsonStore;
use sorteo_twitch::chat::{AnonymousChat, ChatOptions, ChatUpdate};
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::Mutex;

use sorteo_session::state::AppState;

/// Event: the connection changed state; payload is [`Status`].
pub const CHAT_STATUS: &str = "chat-status";
/// Event: someone chatted or was banned; the window reloads the participant list.
pub const PARTICIPANTS_CHANGED: &str = "participants-changed";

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
    /// Leaves any previous channel and starts reading `channel`. Must run inside the async
    /// runtime (any async command does).
    pub async fn connect(&self, app: AppHandle, channel: &str) {
        self.disconnect().await;
        let (chat, mut updates) =
            AnonymousChat::connect(channel, ChatOptions::default(), SystemClock);
        *self.current.lock().await = Some(chat);
        tauri::async_runtime::spawn(async move {
            while let Some(update) = updates.recv().await {
                apply(&app, update);
            }
        });
    }

    pub async fn disconnect(&self) {
        if let Some(chat) = self.current.lock().await.take() {
            chat.disconnect().await;
        }
    }
}

fn apply(app: &AppHandle, update: ChatUpdate) {
    let state = app.state::<AppState<JsonStore>>();
    // Emitting only fails when no window listens, which is harmless.
    match update {
        ChatUpdate::Status(status) => {
            if matches!(status, ChatStatus::ChannelNotFound | ChatStatus::Refused) {
                let text = state.translator();
                let channel = state.channel();
                state.report(text.chat_failed(&channel, status == ChatStatus::ChannelNotFound));
            }
            let _ = app.emit(CHAT_STATUS, Status::from(status));
        }
        ChatUpdate::Message(message) => {
            state.with_giveaway(|g| g.on_chat(&message));
            let _ = app.emit(PARTICIPANTS_CHANGED, ());
        }
        ChatUpdate::Banned(login) => {
            state.with_giveaway(|g| g.ban(&login));
            let _ = app.emit(PARTICIPANTS_CHANGED, ());
        }
    }
}

//! Passes the news from the background tasks on to the window.

use sorteo_session::chat::Status;
use sorteo_session::events::Events;
use tauri::{AppHandle, Emitter};

/// Event: the connection changed state; payload is [`Status`].
const CHAT_STATUS: &str = "chat-status";
/// Event: someone chatted or was banned; the window reloads the participant list.
const PARTICIPANTS_CHANGED: &str = "participants-changed";

pub struct WindowEvents(pub AppHandle);

impl Events for WindowEvents {
    // Emitting only fails when no window listens, which is harmless.
    fn participants_changed(&self) {
        let _ = self.0.emit(PARTICIPANTS_CHANGED, ());
    }

    fn chat_status(&self, status: Status) {
        let _ = self.0.emit(CHAT_STATUS, status);
    }
}

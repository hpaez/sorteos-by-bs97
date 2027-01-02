//! What the runners tell the window. Each window implements this with its own way of redrawing.

use crate::chat::Status;

/// Called from background tasks, so implementations only pass the news on.
pub trait Events: Send + Sync + 'static {
    /// Someone chatted or was banned: the participant list is out of date.
    fn participants_changed(&self);
    /// The chat connection changed state.
    fn chat_status(&self, status: Status);
}

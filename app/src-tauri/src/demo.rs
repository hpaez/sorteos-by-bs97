//! Demo mode: made-up viewers chat for a while so the streamer can try the whole giveaway
//! without going live. The messages go through the same engine as real chat.

use std::collections::HashSet;
use std::time::Duration;

use sorteo_core::clock::{Clock, SystemClock};
use sorteo_core::models::{ChatMessage, Millis};
use sorteo_storage::JsonStore;
use tauri::async_runtime::JoinHandle;
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::Mutex;

use crate::chat::PARTICIPANTS_CHANGED;
use sorteo_session::state::AppState;

/// Made-up viewers: name, colour and badge.
const VIEWERS: [(&str, &str, &str); 16] = [
    ("LunaGamer", "#ff69b4", "subscriber"),
    ("ElTioPepe", "#1e90ff", ""),
    ("PixelNinja", "#00ff7f", "vip"),
    ("CafeConLeche", "#d2691e", "subscriber"),
    ("ModeradorZ", "#ff4500", "moderator"),
    ("SrPatata", "#daa520", ""),
    ("GatitoFeliz", "#9acd32", ""),
    ("NightOwl_77", "#8a2be2", "subscriber"),
    ("Chispita", "#ff7f50", ""),
    ("ElBicho", "#2e8b57", ""),
    ("MissPixel", "#b22222", "subscriber"),
    ("Tortuguita", "#5f9ea0", ""),
    ("ProPlayer99", "#0000ff", ""),
    ("LaAbuelaGamer", "#c71585", "vip"),
    ("Kaiser", "", ""),
    ("RandomDude", "#008000", ""),
];

const CHATTER: [&str; 6] = [
    "hola!",
    "jajaja",
    "GG",
    "vamos!!",
    "suerte a todos",
    "qué buen stream",
];

/// Messages a demo sends before it stops on its own.
pub const DEMO_MESSAGES: usize = 60;
const EVERY: Duration = Duration::from_millis(400);

/// The `i`-th demo message. Every third one carries the keyword, so keyword giveaways work too.
#[must_use]
pub fn message(i: usize, keyword: &str, at: Millis) -> ChatMessage {
    let (display, color, badge) = VIEWERS[(i * 7) % VIEWERS.len()];
    let text = if i.is_multiple_of(3) && !keyword.is_empty() {
        keyword.to_owned()
    } else {
        CHATTER[i % CHATTER.len()].to_owned()
    };
    let badges: HashSet<String> = std::iter::once(badge)
        .filter(|b| !b.is_empty())
        .map(str::to_owned)
        .collect();
    ChatMessage {
        login: display.to_lowercase(),
        display: display.to_owned(),
        color: color.to_owned(),
        sub_tag: badge == "subscriber",
        mod_tag: badge == "moderator",
        badges,
        text,
        received_at: at,
        sent_at: 0,
    }
}

/// At most one demo at a time.
#[derive(Default)]
pub struct DemoRunner {
    current: Mutex<Option<JoinHandle<()>>>,
}

impl DemoRunner {
    /// Forgets real chat activity and starts made-up chat.
    pub async fn start(&self, app: AppHandle) {
        self.stop().await;
        app.state::<AppState<JsonStore>>()
            .with_giveaway(sorteo_core::giveaway::Giveaway::clear_chat_users);
        let task = tauri::async_runtime::spawn(async move {
            for i in 0..DEMO_MESSAGES {
                let state = app.state::<AppState<JsonStore>>();
                state.with_giveaway(|g| {
                    let m = message(i, &g.settings.keyword, SystemClock.now());
                    g.on_chat(&m);
                });
                // Only fails when no window listens, which is harmless.
                let _ = app.emit(PARTICIPANTS_CHANGED, ());
                tokio::time::sleep(EVERY).await;
            }
        });
        *self.current.lock().await = Some(task);
    }

    pub async fn stop(&self) {
        if let Some(task) = self.current.lock().await.take() {
            task.abort();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_viewers_chat_and_some_type_the_keyword() {
        let messages: Vec<_> = (0..DEMO_MESSAGES).map(|i| message(i, "!rifa", 5)).collect();
        let people: HashSet<_> = messages.iter().map(|m| m.login.as_str()).collect();
        assert_eq!(people.len(), VIEWERS.len());
        assert!(messages.iter().filter(|m| m.text == "!rifa").count() >= DEMO_MESSAGES / 3);
        let moderator = messages.iter().find(|m| m.login == "moderadorz").unwrap();
        assert!(moderator.mod_tag && moderator.has_badge("moderator"));
        assert!(messages.iter().all(|m| m.received_at == 5));
    }
}

//! Twitch `EventSub` over WebSocket: reading its messages into domain values.
//!
//! Signed in, the app reads chat this way (`channel.chat.message`), as Twitch recommends for
//! chat bots. Pure functions only; the connection lives elsewhere. Reference:
//! <https://dev.twitch.tv/docs/eventsub/handling-websocket-events/>

use serde::Deserialize;
use serde_json::{Value, json};
use sorteo_core::models::{ChatMessage, Millis};

/// Twitch's `EventSub` WebSocket server.
pub const ENDPOINT: &str = "wss://eventsub.wss.twitch.tv/ws";
/// Subscription type for chat messages.
pub const CHAT_MESSAGE: &str = "channel.chat.message";

/// What a WebSocket message means for the app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventSubMessage {
    /// Connected: subscribe within 10 s using `session_id`. Silence longer than
    /// `keepalive_secs` means the connection is dead.
    Welcome {
        session_id: String,
        keepalive_secs: u64,
    },
    /// Still alive.
    Keepalive,
    /// Someone wrote in chat.
    Chat(ChatMessage),
    /// Twitch is moving us: connect to `url` (subscriptions carry over).
    Reconnect { url: String },
    /// A subscription ended; `reason` is Twitch's status, e.g. `authorization_revoked`.
    Revoked { reason: String },
    /// Anything else (other subscription types, future message types).
    Ignored,
}

/// The message couldn't be read as `EventSub`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Malformed;

#[derive(Deserialize)]
struct Envelope {
    metadata: Metadata,
    #[serde(default)]
    payload: Value,
}

#[derive(Deserialize)]
struct Metadata {
    message_type: String,
    #[serde(default)]
    subscription_type: Option<String>,
}

#[derive(Deserialize)]
struct Session {
    id: String,
    #[serde(default)]
    keepalive_timeout_seconds: Option<u64>,
    #[serde(default)]
    reconnect_url: Option<String>,
}

#[derive(Deserialize)]
struct ChatEvent {
    chatter_user_login: String,
    chatter_user_name: String,
    #[serde(default)]
    color: String,
    #[serde(default)]
    badges: Vec<Badge>,
    message: MessageBody,
}

#[derive(Deserialize)]
struct Badge {
    set_id: String,
}

#[derive(Deserialize)]
struct MessageBody {
    text: String,
}

/// Reads one WebSocket text message; `received_at` is this PC's clock when it arrived.
///
/// # Errors
///
/// [`Malformed`] when it isn't a valid `EventSub` message.
pub fn interpret(text: &str, received_at: Millis) -> Result<EventSubMessage, Malformed> {
    let envelope: Envelope = serde_json::from_str(text).map_err(|_| Malformed)?;
    let field = |name: &str| envelope.payload.get(name).cloned().unwrap_or(Value::Null);
    let message = match envelope.metadata.message_type.as_str() {
        "session_welcome" => {
            let session: Session =
                serde_json::from_value(field("session")).map_err(|_| Malformed)?;
            EventSubMessage::Welcome {
                session_id: session.id,
                keepalive_secs: session.keepalive_timeout_seconds.unwrap_or(10),
            }
        }
        "session_keepalive" => EventSubMessage::Keepalive,
        "session_reconnect" => {
            let session: Session =
                serde_json::from_value(field("session")).map_err(|_| Malformed)?;
            EventSubMessage::Reconnect {
                url: session.reconnect_url.ok_or(Malformed)?,
            }
        }
        "revocation" => EventSubMessage::Revoked {
            reason: field("subscription")
                .get("status")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
        },
        "notification" if envelope.metadata.subscription_type.as_deref() == Some(CHAT_MESSAGE) => {
            let event: ChatEvent = serde_json::from_value(field("event")).map_err(|_| Malformed)?;
            EventSubMessage::Chat(to_chat(event, received_at))
        }
        _ => EventSubMessage::Ignored,
    };
    Ok(message)
}

fn to_chat(event: ChatEvent, received_at: Millis) -> ChatMessage {
    let badges = event
        .badges
        .into_iter()
        .map(|b| b.set_id)
        .collect::<std::collections::HashSet<_>>();
    ChatMessage {
        login: event.chatter_user_login.to_lowercase(),
        display: event.chatter_user_name.trim().to_owned(),
        color: event.color,
        sub_tag: badges.contains("subscriber") || badges.contains("founder"),
        mod_tag: badges.contains("moderator"),
        badges,
        text: event.message.text,
        received_at,
        // EventSub has no per-message send time apart from the envelope's; it isn't needed.
        sent_at: 0,
    }
}

/// Body of `POST /eventsub/subscriptions` to receive `broadcaster_id`'s chat on this
/// WebSocket session, read as `user_id` (the signed-in user).
#[must_use]
pub fn chat_subscription(broadcaster_id: &str, user_id: &str, session_id: &str) -> Value {
    json!({
        "type": CHAT_MESSAGE,
        "version": "1",
        "condition": { "broadcaster_user_id": broadcaster_id, "user_id": user_id },
        "transport": { "method": "websocket", "session_id": session_id },
    })
}

#[cfg(test)]
#[path = "eventsub_tests.rs"]
mod tests;

use serde_json::json;

use super::*;

fn envelope(message_type: &str, subscription_type: Option<&str>, payload: &Value) -> String {
    let mut metadata = json!({
        "message_id": "m1", "message_type": message_type,
        "message_timestamp": "2026-12-20T06:00:00.000Z"
    });
    if let Some(t) = subscription_type {
        metadata["subscription_type"] = json!(t);
        metadata["subscription_version"] = json!("1");
    }
    json!({"metadata": metadata, "payload": payload}).to_string()
}

#[test]
fn welcome_and_keepalive() {
    let welcome = envelope(
        "session_welcome",
        None,
        &json!({"session": {"id": "s1", "status": "connected", "keepalive_timeout_seconds": 10,
            "reconnect_url": null, "connected_at": "2026-12-20T06:00:00Z"}}),
    );
    assert_eq!(
        interpret(&welcome, 0),
        Ok(EventSubMessage::Welcome {
            session_id: "s1".into(),
            keepalive_secs: 10
        })
    );
    let keepalive = envelope("session_keepalive", None, &json!({}));
    assert_eq!(interpret(&keepalive, 0), Ok(EventSubMessage::Keepalive));
}

#[test]
fn a_chat_notification_becomes_a_chat_message_on_this_pcs_clock() {
    let event = json!({
        "broadcaster_user_id": "10", "broadcaster_user_login": "bassote97",
        "chatter_user_id": "7", "chatter_user_login": "Ana", "chatter_user_name": "Ana ",
        "message_id": "x", "message": {"text": "!sorteo", "fragments": []},
        "color": "#FF0000", "message_type": "text",
        "badges": [{"set_id": "subscriber", "id": "12", "info": "12"},
                   {"set_id": "moderator", "id": "1", "info": ""}]
    });
    let text = envelope(
        "notification",
        Some(CHAT_MESSAGE),
        &json!({"subscription": {"id": "sub", "type": CHAT_MESSAGE}, "event": event}),
    );
    let Ok(EventSubMessage::Chat(m)) = interpret(&text, 99) else {
        panic!("expected chat");
    };
    assert_eq!((m.login.as_str(), m.display.as_str()), ("ana", "Ana"));
    assert_eq!((m.text.as_str(), m.color.as_str()), ("!sorteo", "#FF0000"));
    assert!(m.sub_tag && m.mod_tag && m.has_badge("subscriber"));
    assert_eq!(m.received_at, 99);
}

#[test]
fn reconnect_revocation_and_others() {
    let reconnect = envelope(
        "session_reconnect",
        None,
        &json!({"session": {"id": "s1", "status": "reconnecting", "keepalive_timeout_seconds": null,
            "reconnect_url": "wss://eventsub.wss.twitch.tv/ws?id=abc"}}),
    );
    assert_eq!(
        interpret(&reconnect, 0),
        Ok(EventSubMessage::Reconnect {
            url: "wss://eventsub.wss.twitch.tv/ws?id=abc".into()
        })
    );
    let revoked = envelope(
        "revocation",
        Some(CHAT_MESSAGE),
        &json!({"subscription": {"id": "sub", "status": "authorization_revoked"}}),
    );
    assert_eq!(
        interpret(&revoked, 0),
        Ok(EventSubMessage::Revoked {
            reason: "authorization_revoked".into()
        })
    );
    let follow = envelope(
        "notification",
        Some("channel.follow"),
        &json!({"event": {}}),
    );
    assert_eq!(interpret(&follow, 0), Ok(EventSubMessage::Ignored));
    assert_eq!(interpret("not json", 0), Err(Malformed));
    let broken = envelope("notification", Some(CHAT_MESSAGE), &json!({"event": {}}));
    assert_eq!(interpret(&broken, 0), Err(Malformed));
}

#[test]
fn subscription_body_matches_twitchs_format() {
    let body = chat_subscription("10", "42", "s1");
    assert_eq!(body["type"], "channel.chat.message");
    assert_eq!(body["version"], "1");
    assert_eq!(body["condition"]["broadcaster_user_id"], "10");
    assert_eq!(body["condition"]["user_id"], "42");
    assert_eq!(body["transport"]["method"], "websocket");
    assert_eq!(body["transport"]["session_id"], "s1");
}

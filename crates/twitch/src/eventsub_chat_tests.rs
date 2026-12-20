use std::sync::{Arc, Mutex};

use futures_util::SinkExt;
use serde_json::json;
use sorteo_core::models::Millis;
use tokio::net::TcpListener;

use super::*;

struct FixedClock;

impl Clock for FixedClock {
    fn now(&self) -> Millis {
        5
    }
}

#[derive(Clone, Default)]
struct FakeSubscriber {
    sessions: Arc<Mutex<Vec<String>>>,
    refuse: bool,
}

impl ChatSubscriber for FakeSubscriber {
    fn subscribe(&self, session_id: &str) -> impl Future<Output = Result<(), HelixError>> + Send {
        self.sessions.lock().unwrap().push(session_id.to_owned());
        let result = if self.refuse {
            Err(HelixError::Rejected {
                status: 403,
                message: "forbidden".into(),
            })
        } else {
            Ok(())
        };
        std::future::ready(result)
    }
}

type Server = WebSocketStream<TcpStream>;

async fn listener() -> (TcpListener, String) {
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("ws://{}", l.local_addr().unwrap());
    (l, url)
}

async fn accept_with_welcome(l: &TcpListener, session: &str) -> Server {
    let (tcp, _) = l.accept().await.unwrap();
    let mut ws = tokio_tungstenite::accept_async(tcp).await.unwrap();
    let welcome = json!({
        "metadata": {"message_id": "1", "message_type": "session_welcome", "message_timestamp": "t"},
        "payload": {"session": {"id": session, "status": "connected", "keepalive_timeout_seconds": 10,
            "reconnect_url": null, "connected_at": "t"}}
    });
    ws.send(Message::text(welcome.to_string())).await.unwrap();
    ws
}

async fn say(ws: &mut Server, message_type: &str, payload: serde_json::Value) {
    let mut metadata =
        json!({"message_id": "2", "message_type": message_type, "message_timestamp": "t"});
    if message_type == "notification" {
        metadata["subscription_type"] = json!("channel.chat.message");
    }
    let text = json!({"metadata": metadata, "payload": payload}).to_string();
    ws.send(Message::text(text)).await.unwrap();
}

fn chat(login: &str, text: &str) -> serde_json::Value {
    json!({"subscription": {}, "event": {
        "chatter_user_login": login, "chatter_user_name": login,
        "message": {"text": text}, "badges": [], "color": ""
    }})
}

async fn next(rx: &mut mpsc::UnboundedReceiver<ChatUpdate>) -> ChatUpdate {
    tokio::time::timeout(Duration::from_secs(5), rx.recv())
        .await
        .expect("an update in time")
        .expect("the channel is open")
}

async fn next_message(rx: &mut mpsc::UnboundedReceiver<ChatUpdate>) -> (String, String) {
    match next(rx).await {
        ChatUpdate::Message(m) => (m.login, m.text),
        other => panic!("expected a message, got {other:?}"),
    }
}

#[tokio::test]
async fn subscribes_once_and_follows_twitchs_reconnect_without_a_gap() {
    let (first, url) = listener().await;
    let (second, second_url) = listener().await;
    let subscriber = FakeSubscriber::default();
    let (chat_conn, mut rx) = EventSubChat::connect(&url, subscriber.clone(), FixedClock);
    assert_eq!(
        next(&mut rx).await,
        ChatUpdate::Status(ChatStatus::Connecting)
    );

    let mut ws = accept_with_welcome(&first, "s1").await;
    assert_eq!(next(&mut rx).await, ChatUpdate::Status(ChatStatus::Live));
    say(&mut ws, "notification", chat("ana", "!sorteo")).await;
    assert_eq!(
        next_message(&mut rx).await,
        ("ana".into(), "!sorteo".into())
    );

    say(
        &mut ws,
        "session_reconnect",
        json!({"session": {"id": "s1", "status": "reconnecting", "reconnect_url": second_url}}),
    )
    .await;
    let mut ws2 = accept_with_welcome(&second, "s1").await;
    say(&mut ws2, "notification", chat("beto", "hola")).await;
    assert_eq!(next_message(&mut rx).await, ("beto".into(), "hola".into()));
    assert_eq!(*subscriber.sessions.lock().unwrap(), ["s1"]);

    chat_conn.disconnect().await;
    assert_eq!(next(&mut rx).await, ChatUpdate::Status(ChatStatus::Off));
}

#[tokio::test]
async fn a_lost_connection_subscribes_again() {
    let (l, url) = listener().await;
    let subscriber = FakeSubscriber::default();
    let (chat_conn, mut rx) = EventSubChat::connect(&url, subscriber.clone(), FixedClock);
    next(&mut rx).await;
    let ws = accept_with_welcome(&l, "s1").await;
    assert_eq!(next(&mut rx).await, ChatUpdate::Status(ChatStatus::Live));
    drop(ws);
    assert_eq!(
        next(&mut rx).await,
        ChatUpdate::Status(ChatStatus::Reconnecting)
    );
    let _ws = accept_with_welcome(&l, "s2").await;
    assert_eq!(next(&mut rx).await, ChatUpdate::Status(ChatStatus::Live));
    assert_eq!(*subscriber.sessions.lock().unwrap(), ["s1", "s2"]);
    chat_conn.disconnect().await;
}

#[tokio::test]
async fn a_refused_subscription_or_revocation_ends_with_refused() {
    let (l, url) = listener().await;
    let refusing = FakeSubscriber {
        refuse: true,
        ..FakeSubscriber::default()
    };
    let (_conn, mut rx) = EventSubChat::connect(&url, refusing, FixedClock);
    next(&mut rx).await;
    let _ws = accept_with_welcome(&l, "s1").await;
    assert_eq!(next(&mut rx).await, ChatUpdate::Status(ChatStatus::Refused));

    let (l2, url2) = listener().await;
    let (_conn2, mut rx2) = EventSubChat::connect(&url2, FakeSubscriber::default(), FixedClock);
    next(&mut rx2).await;
    let mut ws = accept_with_welcome(&l2, "s1").await;
    assert_eq!(next(&mut rx2).await, ChatUpdate::Status(ChatStatus::Live));
    say(
        &mut ws,
        "revocation",
        json!({"subscription": {"status": "authorization_revoked"}}),
    )
    .await;
    assert_eq!(
        next(&mut rx2).await,
        ChatUpdate::Status(ChatStatus::Refused)
    );
}

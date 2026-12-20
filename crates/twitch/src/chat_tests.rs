use futures_util::{SinkExt, StreamExt};
use sorteo_core::models::Millis;
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::Message;

use super::*;

struct FixedClock;

impl Clock for FixedClock {
    fn now(&self) -> Millis {
        7
    }
}

type Server = WebSocketStream<TcpStream>;

async fn listen() -> (TcpListener, ChatOptions) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let options = ChatOptions {
        endpoint: format!("ws://{}", listener.local_addr().unwrap()),
        join_timeout: Duration::from_millis(100),
        nick_number: 1,
    };
    (listener, options)
}

/// Accepts one client and reads its four login lines.
async fn accept(listener: &TcpListener) -> (Server, Vec<String>) {
    let (tcp, _) = listener.accept().await.unwrap();
    let mut ws = tokio_tungstenite::accept_async(tcp).await.unwrap();
    let mut lines = Vec::new();
    while lines.len() < 4 {
        if let Some(Ok(Message::Text(t))) = ws.next().await {
            lines.push(t.to_string());
        }
    }
    (ws, lines)
}

async fn say(ws: &mut Server, text: &str) {
    ws.send(Message::text(text)).await.unwrap();
}

async fn next(rx: &mut mpsc::UnboundedReceiver<ChatUpdate>) -> ChatUpdate {
    tokio::time::timeout(Duration::from_secs(5), rx.recv())
        .await
        .expect("an update in time")
        .expect("the channel is open")
}

#[tokio::test]
async fn reads_chat_answers_pings_and_reconnects_when_asked() {
    let (listener, options) = listen().await;
    let (chat, mut rx) = AnonymousChat::connect("bassote97", options, FixedClock);
    assert_eq!(
        next(&mut rx).await,
        ChatUpdate::Status(ChatStatus::Connecting)
    );

    let (mut ws, login) = accept(&listener).await;
    assert_eq!(login[2], "NICK justinfan1");
    assert_eq!(login[3], "JOIN #bassote97");
    say(
        &mut ws,
        ":tmi.twitch.tv ROOMSTATE #bassote97\r\n:ana!ana@ana.tmi.twitch.tv PRIVMSG #bassote97 :hola\r\n",
    )
    .await;
    assert_eq!(next(&mut rx).await, ChatUpdate::Status(ChatStatus::Live));
    let ChatUpdate::Message(m) = next(&mut rx).await else {
        panic!("expected a message");
    };
    assert_eq!(
        (m.login.as_str(), m.text.as_str(), m.received_at),
        ("ana", "hola", 7)
    );

    say(&mut ws, "PING :tmi.twitch.tv").await;
    let Some(Ok(Message::Text(pong))) = ws.next().await else {
        panic!("expected a PONG");
    };
    assert_eq!(pong.as_str(), "PONG :tmi.twitch.tv");

    say(
        &mut ws,
        ":tmi.twitch.tv CLEARCHAT #bassote97 :troll\r\n:tmi.twitch.tv RECONNECT",
    )
    .await;
    assert_eq!(next(&mut rx).await, ChatUpdate::Banned("troll".into()));
    assert_eq!(
        next(&mut rx).await,
        ChatUpdate::Status(ChatStatus::Reconnecting)
    );
    let (mut ws2, _) = accept(&listener).await;
    say(&mut ws2, ":tmi.twitch.tv ROOMSTATE #bassote97").await;
    assert_eq!(next(&mut rx).await, ChatUpdate::Status(ChatStatus::Live));

    chat.disconnect().await;
    assert_eq!(next(&mut rx).await, ChatUpdate::Status(ChatStatus::Off));
}

#[tokio::test]
async fn reports_an_unknown_channel_and_retries_after_a_drop() {
    let (listener, options) = listen().await;
    let (chat, mut rx) = AnonymousChat::connect("nadie", options, FixedClock);
    assert_eq!(
        next(&mut rx).await,
        ChatUpdate::Status(ChatStatus::Connecting)
    );
    let (ws, _) = accept(&listener).await;
    assert_eq!(
        next(&mut rx).await,
        ChatUpdate::Status(ChatStatus::ChannelNotFound)
    );
    drop(ws);
    assert_eq!(
        next(&mut rx).await,
        ChatUpdate::Status(ChatStatus::Reconnecting)
    );
    let _again = accept(&listener).await;
    chat.disconnect().await;
    assert_eq!(next(&mut rx).await, ChatUpdate::Status(ChatStatus::Off));
}

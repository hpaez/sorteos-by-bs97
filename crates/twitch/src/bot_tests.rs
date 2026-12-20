use std::sync::Mutex;

use serde_json::json;
use wiremock::matchers::{body_json, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::*;
use crate::auth::AuthError;

/// Hands out "old" first and "new" after a rejection; `signed_out` makes every call fail.
#[derive(Default)]
struct Tokens {
    rejected: Mutex<Vec<String>>,
    failure: Option<SessionError>,
}

impl TokenSource for Tokens {
    fn access_token(&self) -> impl Future<Output = Result<String, SessionError>> + Send {
        std::future::ready(self.failure.clone().map_or(Ok("old".into()), Err))
    }
    fn token_rejected(
        &self,
        token: &str,
    ) -> impl Future<Output = Result<String, SessionError>> + Send {
        self.rejected.lock().unwrap().push(token.to_owned());
        std::future::ready(Ok("new".into()))
    }
}

async fn server_answering(status: u16, body: serde_json::Value) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/announce"))
        .respond_with(ResponseTemplate::new(status).set_body_json(body))
        .mount(&server)
        .await;
    server
}

fn announcer(server: &MockServer, tokens: Tokens) -> BotAnnouncer<Tokens> {
    BotAnnouncer::new(&server.uri(), Arc::new(tokens), "42")
}

#[tokio::test]
async fn posts_the_text_for_the_channel_with_the_streamers_token() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/announce"))
        .and(header("Authorization", "Bearer old"))
        .and(body_json(
            json!({"broadcaster_id": "42", "message": "¡Sorteo abierto!"}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"sent": true})))
        .expect(1)
        .mount(&server)
        .await;
    let bot = BotAnnouncer::new(
        &format!("{}/", server.uri()),
        Arc::new(Tokens::default()),
        "42",
    );
    assert_eq!(bot.announce("¡Sorteo abierto!").await, Ok(()));
}

#[tokio::test]
async fn a_401_gets_a_new_token_and_one_retry() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(header("Authorization", "Bearer old"))
        .respond_with(ResponseTemplate::new(401).set_body_json(json!({"message": "invalid token"})))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(header("Authorization", "Bearer new"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"sent": true})))
        .mount(&server)
        .await;
    let tokens = Arc::new(Tokens::default());
    let bot = BotAnnouncer::new(&server.uri(), Arc::clone(&tokens), "42");
    assert_eq!(bot.announce("hi").await, Ok(()));
    assert_eq!(*tokens.rejected.lock().unwrap(), ["old"]);
}

#[tokio::test]
async fn server_refusals_become_reasons() {
    let cases = [
        (
            401,
            json!({"message": "invalid token"}),
            AnnounceError::SignedOut,
        ),
        (
            403,
            json!({"message": "not a moderator"}),
            AnnounceError::NotAllowed,
        ),
        (
            429,
            json!({"message": "slow down"}),
            AnnounceError::RateLimited,
        ),
        (
            422,
            json!({"status": 422, "message": "AutoMod held it"}),
            AnnounceError::Dropped("AutoMod held it".into()),
        ),
        (
            502,
            json!({"message": "app token unavailable"}),
            AnnounceError::Unavailable,
        ),
    ];
    for (status, body, expected) in cases {
        let server = server_answering(status, body).await;
        let bot = announcer(&server, Tokens::default());
        assert_eq!(bot.announce("hi").await, Err(expected), "status {status}");
    }
}

#[tokio::test]
async fn no_session_means_no_request() {
    let server = server_answering(200, json!({"sent": true})).await;
    let signed_out = Tokens {
        failure: Some(SessionError::SignedOut),
        ..Tokens::default()
    };
    assert_eq!(
        announcer(&server, signed_out).announce("hi").await,
        Err(AnnounceError::SignedOut)
    );
    let failing = Tokens {
        failure: Some(SessionError::Unavailable(AuthError::Network)),
        ..Tokens::default()
    };
    assert_eq!(
        announcer(&server, failing).announce("hi").await,
        Err(AnnounceError::Unavailable)
    );
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn an_unreachable_server_is_unavailable() {
    let bot = BotAnnouncer::new("http://127.0.0.1:9", Arc::new(Tokens::default()), "42");
    assert_eq!(bot.announce("hi").await, Err(AnnounceError::Unavailable));
}

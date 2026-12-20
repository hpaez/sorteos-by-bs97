use serde_json::json;
use wiremock::matchers::{body_string_contains, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::*;

fn code(expires_in: u64) -> DeviceCode {
    DeviceCode {
        device_code: "dev123".into(),
        user_code: "ABCD-EFGH".into(),
        verification_uri: "https://www.twitch.tv/activate?device-code=ABCD-EFGH".into(),
        expires_in,
        interval: 1,
    }
}

fn error(message: &str) -> ResponseTemplate {
    ResponseTemplate::new(400).set_body_json(json!({"status": 400, "message": message}))
}

async fn server_with_owner() -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/validate"))
        .and(header("Authorization", "OAuth acc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "client_id": "cid", "login": "bassote97", "user_id": "42",
            "scopes": ["user:read:chat"], "expires_in": 14000
        })))
        .mount(&server)
        .await;
    server
}

#[tokio::test]
async fn start_sends_the_client_id_and_scopes() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/device"))
        .and(body_string_contains("client_id=cid"))
        .and(body_string_contains(
            "scopes=user%3Aread%3Achat+channel%3Abot",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "device_code": "dev123", "expires_in": 1800, "interval": 5,
            "user_code": "ABCD-EFGH",
            "verification_uri": "https://www.twitch.tv/activate?device-code=ABCD-EFGH"
        })))
        .mount(&server)
        .await;
    let login = DeviceLogin::with_base("cid", &server.uri());
    let code = login
        .start(&["user:read:chat", "channel:bot"])
        .await
        .unwrap();
    assert_eq!(code.user_code, "ABCD-EFGH");
    assert_eq!((code.expires_in, code.interval), (1800, 5));
}

#[tokio::test(start_paused = true)]
async fn waits_while_pending_then_returns_the_streamers_credentials() {
    let server = server_with_owner().await;
    Mock::given(method("POST"))
        .and(path("/token"))
        .respond_with(error("authorization_pending"))
        .up_to_n_times(2)
        .with_priority(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/token"))
        .and(body_string_contains("device_code=dev123"))
        .and(body_string_contains("grant_type=urn%3Aietf"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "access_token": "acc", "refresh_token": "ref", "expires_in": 14000,
            "scope": ["user:read:chat"], "token_type": "bearer"
        })))
        .mount(&server)
        .await;
    let login = DeviceLogin::with_base("cid", &server.uri());
    let creds = login
        .complete(&code(1800), &STREAMER_SCOPES, || 1_000)
        .await
        .unwrap();
    assert_eq!(
        (creds.login.as_str(), creds.user_id.as_str()),
        ("bassote97", "42")
    );
    assert_eq!(creds.refresh_token, "ref");
    assert_eq!(creds.expires_at, 1_000 + 14_000_000);
    assert_eq!(creds.scopes, ["user:read:chat"]);
}

#[tokio::test(start_paused = true)]
async fn an_unused_code_expires() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/token"))
        .respond_with(error("authorization_pending"))
        .mount(&server)
        .await;
    let login = DeviceLogin::with_base("cid", &server.uri());
    let result = login.wait_for_approval(&code(3), &STREAMER_SCOPES).await;
    assert_eq!(result, Err(AuthError::Expired));
}

#[tokio::test(start_paused = true)]
async fn a_refused_or_used_code_ends_the_wait() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/token"))
        .respond_with(error("invalid device code"))
        .mount(&server)
        .await;
    let login = DeviceLogin::with_base("cid", &server.uri());
    let result = login.wait_for_approval(&code(1800), &STREAMER_SCOPES).await;
    assert_eq!(result, Err(AuthError::Expired));
}

#[tokio::test]
async fn other_failures_are_reported() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/device"))
        .respond_with(ResponseTemplate::new(400).set_body_json(json!({
            "status": 400, "message": "invalid client"
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/validate"))
        .respond_with(ResponseTemplate::new(200).set_body_string("not json"))
        .mount(&server)
        .await;
    let login = DeviceLogin::with_base("cid", &server.uri());
    assert_eq!(
        login.start(&STREAMER_SCOPES).await,
        Err(AuthError::Rejected {
            status: 400,
            message: "invalid client".into()
        })
    );
    assert_eq!(login.owner("x").await, Err(AuthError::Malformed));
    let offline = DeviceLogin::with_base("cid", "http://127.0.0.1:9");
    assert_eq!(offline.owner("x").await, Err(AuthError::Network));
}

#[tokio::test]
async fn refresh_sends_the_refresh_token() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/token"))
        .and(body_string_contains("grant_type=refresh_token"))
        .and(body_string_contains("refresh_token=old"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "access_token": "new", "refresh_token": "next", "expires_in": 14000,
            "scope": ["user:read:chat"], "token_type": "bearer"
        })))
        .mount(&server)
        .await;
    let login = DeviceLogin::with_base("cid", &server.uri());
    let tokens = login.refresh("old").await.unwrap();
    assert_eq!(
        (tokens.access_token.as_str(), tokens.refresh_token.as_str()),
        ("new", "next")
    );
}

#[tokio::test]
async fn via_server_sends_only_token_requests_to_the_bot_server() {
    let twitch = MockServer::start().await;
    let bot = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/device"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "device_code": "d", "user_code": "U", "verification_uri": "v",
            "expires_in": 60, "interval": 1
        })))
        .expect(1)
        .mount(&twitch)
        .await;
    Mock::given(method("POST"))
        .and(path("/oauth2/token"))
        .and(body_string_contains("refresh_token=old"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "access_token": "new", "refresh_token": "next", "expires_in": 14000
        })))
        .expect(1)
        .mount(&bot)
        .await;
    let login = DeviceLogin::with_base("cid", &twitch.uri()).via_server(&format!("{}/", bot.uri()));
    login.start(&STREAMER_SCOPES).await.unwrap();
    assert_eq!(login.refresh("old").await.unwrap().access_token, "new");
}

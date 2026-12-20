use std::sync::Mutex as StdMutex;

use serde_json::json;
use sorteo_core::credentials::{Credentials, VaultError};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::*;

#[derive(Default)]
struct MemoryVault(StdMutex<Option<Credentials>>);

impl CredentialVault for MemoryVault {
    fn load(&self) -> Result<Option<Credentials>, VaultError> {
        Ok(self.0.lock().unwrap().clone())
    }
    fn save(&self, credentials: &Credentials) -> Result<(), VaultError> {
        *self.0.lock().unwrap() = Some(credentials.clone());
        Ok(())
    }
    fn clear(&self) -> Result<(), VaultError> {
        *self.0.lock().unwrap() = None;
        Ok(())
    }
}

async fn twitch() -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/device"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "device_code": "dev", "user_code": "ABCD-EFGH",
            "verification_uri": "https://www.twitch.tv/activate?device-code=ABCD-EFGH",
            "expires_in": 1800, "interval": 1
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "access_token": "a", "refresh_token": "r", "expires_in": 14000,
            "scope": ["user:read:chat"]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/validate"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"login": "bs97", "user_id": "42"})),
        )
        .mount(&server)
        .await;
    server
}

fn sign_in(server: &MockServer) -> SignIn<MemoryVault> {
    SignIn::new(
        DeviceLogin::with_base(CLIENT_ID, &server.uri()),
        MemoryVault::default(),
    )
}

#[tokio::test]
async fn start_shows_the_code_and_finish_keeps_the_session() {
    let server = twitch().await;
    let sign_in = sign_in(&server);
    assert_eq!(sign_in.user().await, None);

    let code = sign_in.start().await.unwrap();
    assert_eq!(code.user_code, "ABCD-EFGH");
    assert_eq!(code.expires_in, 1800);

    assert_eq!(sign_in.finish().await.unwrap(), "bs97");
    assert_eq!(sign_in.user().await.as_deref(), Some("bs97"));

    sign_in.sign_out().await;
    assert_eq!(sign_in.user().await, None);
}

#[tokio::test]
async fn finishing_without_a_code_asks_for_a_new_one() {
    let server = twitch().await;
    assert_eq!(sign_in(&server).finish().await, Err(SignInError::Expired));
}

#[tokio::test]
async fn an_unreachable_twitch_is_a_network_problem() {
    let offline = SignIn::new(
        DeviceLogin::with_base(CLIENT_ID, "http://127.0.0.1:9"),
        MemoryVault::default(),
    );
    assert_eq!(offline.start().await, Err(SignInError::Network));
}

#[test]
fn the_shown_code_is_camel_case_for_the_window() {
    let code = SignInCode {
        user_code: "A".into(),
        verification_uri: "u".into(),
        expires_in: 1,
    };
    assert_eq!(
        serde_json::to_value(code).unwrap(),
        json!({"userCode": "A", "verificationUri": "u", "expiresIn": 1})
    );
}

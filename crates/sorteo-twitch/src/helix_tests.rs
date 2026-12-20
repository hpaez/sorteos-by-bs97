use std::sync::Mutex;

use serde_json::json;
use wiremock::matchers::{header, method, path, query_param, query_param_is_missing};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::*;

/// Hands out "old" first and "new" after a rejection.
#[derive(Default)]
struct Tokens {
    rejected: Mutex<Vec<String>>,
}

impl TokenSource for Tokens {
    fn access_token(&self) -> impl Future<Output = Result<String, SessionError>> + Send {
        std::future::ready(Ok("old".into()))
    }
    fn token_rejected(
        &self,
        token: &str,
    ) -> impl Future<Output = Result<String, SessionError>> + Send {
        self.rejected.lock().unwrap().push(token.to_owned());
        std::future::ready(Ok("new".into()))
    }
}

fn chatters(names: &[&str], cursor: Option<&str>) -> ResponseTemplate {
    let data: Vec<_> = names
        .iter()
        .map(|n| json!({"user_id": "1", "user_login": n, "user_name": n.to_uppercase()}))
        .collect();
    let pagination = cursor.map_or(json!({}), |c| json!({"cursor": c}));
    ResponseTemplate::new(200).set_body_json(json!({
        "data": data, "pagination": pagination, "total": 3
    }))
}

#[tokio::test]
async fn chatters_follow_pagination_with_the_apps_headers() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/chat/chatters"))
        .and(header("Client-Id", "cid"))
        .and(header("Authorization", "Bearer old"))
        .and(query_param("broadcaster_id", "10"))
        .and(query_param("moderator_id", "42"))
        .and(query_param_is_missing("after"))
        .respond_with(chatters(&["ana", "beto"], Some("page2")))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/chat/chatters"))
        .and(query_param("after", "page2"))
        .respond_with(chatters(&["carla"], None))
        .mount(&server)
        .await;
    let helix = Helix::with_base("cid", Tokens::default(), &server.uri());
    let list = helix.chatters("10", "42").await.unwrap();
    let logins: Vec<_> = list.iter().map(|c| c.user_login.as_str()).collect();
    assert_eq!(logins, ["ana", "beto", "carla"]);
    assert_eq!(list[0].user_name, "ANA");
}

#[tokio::test]
async fn a_401_gets_a_new_token_and_one_retry() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/users"))
        .and(header("Authorization", "Bearer old"))
        .respond_with(
            ResponseTemplate::new(401).set_body_json(json!({"message": "Invalid OAuth token"})),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/users"))
        .and(header("Authorization", "Bearer new"))
        .and(query_param("login", "bassote97"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": [
            {"id": "10", "login": "bassote97", "display_name": "Bassote97"}
        ]})))
        .mount(&server)
        .await;
    let helix = Helix::with_base("cid", Tokens::default(), &server.uri());
    let user = helix.user("bassote97").await.unwrap().unwrap();
    assert_eq!(
        (user.id.as_str(), user.display_name.as_str()),
        ("10", "Bassote97")
    );
    assert_eq!(*helix.tokens.rejected.lock().unwrap(), ["old"]);
}

#[tokio::test]
async fn refusals_are_reported() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/chat/chatters"))
        .respond_with(
            ResponseTemplate::new(403).set_body_json(json!({"message": "not a moderator"})),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/users"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
        .mount(&server)
        .await;
    let helix = Helix::with_base("cid", Tokens::default(), &server.uri());
    assert_eq!(
        helix.chatters("10", "42").await,
        Err(HelixError::NotModerator)
    );
    assert_eq!(helix.user("nadie").await, Ok(None));
}

#[tokio::test]
async fn subscribe_posts_the_json_body() {
    let server = MockServer::start().await;
    let body = crate::eventsub::chat_subscription("10", "42", "s1");
    Mock::given(method("POST"))
        .and(path("/eventsub/subscriptions"))
        .and(wiremock::matchers::body_json(&body))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({"data": [], "total": 1})))
        .mount(&server)
        .await;
    let helix = Helix::with_base("cid", Tokens::default(), &server.uri());
    assert_eq!(helix.subscribe(&body).await, Ok(()));
}

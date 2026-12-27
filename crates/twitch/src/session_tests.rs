use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex as StdMutex};
use std::time::Duration;

use sorteo_core::credentials::VaultError;

use super::*;

const NOW: Millis = 1_000_000_000;

struct Fixed;

impl Clock for Fixed {
    fn now(&self) -> Millis {
        NOW
    }
}

#[derive(Default)]
struct MemoryVault(StdMutex<Option<Credentials>>);

impl CredentialVault for MemoryVault {
    fn load(&self) -> Result<Option<Credentials>, VaultError> {
        Ok(self.0.lock().unwrap().clone())
    }
    fn save(&self, c: &Credentials) -> Result<(), VaultError> {
        *self.0.lock().unwrap() = Some(c.clone());
        Ok(())
    }
    fn clear(&self) -> Result<(), VaultError> {
        *self.0.lock().unwrap() = None;
        Ok(())
    }
}

/// Answers after a short wait, so concurrent callers really overlap.
struct FakeRefresher {
    calls: AtomicUsize,
    answer: Result<(), AuthError>,
}

impl FakeRefresher {
    fn answering(answer: Result<(), AuthError>) -> Self {
        Self {
            calls: AtomicUsize::new(0),
            answer,
        }
    }
}

impl Refresher for FakeRefresher {
    async fn refresh(&self, refresh_token: &str) -> Result<TokenResponse, AuthError> {
        let n = self.calls.fetch_add(1, Ordering::SeqCst) + 1;
        tokio::time::sleep(Duration::from_millis(50)).await;
        self.answer.clone().map(|()| TokenResponse {
            access_token: format!("access-{n}"),
            refresh_token: format!("{refresh_token}+{n}"),
            expires_in: 14_400,
            scope: Vec::new(),
        })
    }
}

fn saved(expires_at: Millis) -> MemoryVault {
    let vault = MemoryVault::default();
    vault
        .save(&Credentials {
            user_id: "42".into(),
            login: "bassote97".into(),
            access_token: "access-0".into(),
            refresh_token: "r".into(),
            expires_at,
            scopes: vec!["user:read:chat".into()],
        })
        .unwrap();
    vault
}

type TestSession = Session<FakeRefresher, MemoryVault, Fixed>;

fn session(answer: Result<(), AuthError>, expires_at: Millis) -> Arc<TestSession> {
    Arc::new(Session::restore(
        FakeRefresher::answering(answer),
        saved(expires_at),
        Fixed,
    ))
}

#[tokio::test(start_paused = true)]
async fn ten_callers_with_an_expired_token_share_one_renewal() {
    let s = session(Ok(()), NOW - 1);
    let tasks: Vec<_> = (0..10)
        .map(|_| {
            let s = Arc::clone(&s);
            tokio::spawn(async move { s.access_token().await })
        })
        .collect();
    for t in tasks {
        assert_eq!(t.await.unwrap(), Ok("access-1".to_owned()));
    }
    assert_eq!(s.refresher.calls.load(Ordering::SeqCst), 1);
    let stored = s.vault.load().unwrap().unwrap();
    assert_eq!(stored.refresh_token, "r+1");
    assert_eq!(stored.expires_at, NOW + 14_400_000);
    assert_eq!(
        stored.scopes,
        ["user:read:chat"],
        "kept when Twitch omits them"
    );
}

#[tokio::test]
async fn a_fresh_token_is_used_as_is() {
    let s = session(Ok(()), NOW + REFRESH_MARGIN + 1);
    assert_eq!(s.access_token().await, Ok("access-0".to_owned()));
    assert_eq!(s.refresher.calls.load(Ordering::SeqCst), 0);
    assert_eq!(s.user().await, Some(("42".into(), "bassote97".into())));
}

#[tokio::test(start_paused = true)]
async fn a_rejection_already_handled_by_another_task_is_not_renewed_again() {
    let s = session(Ok(()), NOW + 3_600_000);
    assert_eq!(
        s.token_rejected("access-0").await,
        Ok("access-1".to_owned())
    );
    assert_eq!(
        s.token_rejected("access-0").await,
        Ok("access-1".to_owned())
    );
    assert_eq!(s.refresher.calls.load(Ordering::SeqCst), 1);
}

#[tokio::test(start_paused = true)]
async fn a_refused_refresh_token_signs_out() {
    let refused = AuthError::Rejected {
        status: 400,
        message: "Invalid refresh token".into(),
    };
    let s = session(Err(refused), NOW - 1);
    assert_eq!(s.access_token().await, Err(SessionError::SignedOut));
    assert_eq!(s.vault.load(), Ok(None));
    assert_eq!(s.access_token().await, Err(SessionError::SignedOut));
}

#[tokio::test(start_paused = true)]
async fn a_network_failure_keeps_the_session() {
    let s = session(Err(AuthError::Network), NOW - 1);
    assert_eq!(
        s.access_token().await,
        Err(SessionError::Unavailable(AuthError::Network))
    );
    assert!(s.vault.load().unwrap().is_some());
    assert!(s.user().await.is_some());
}

#[tokio::test]
async fn sign_in_and_out() {
    let s: TestSession = Session::restore(
        FakeRefresher::answering(Ok(())),
        MemoryVault::default(),
        Fixed,
    );
    assert_eq!(s.access_token().await, Err(SessionError::SignedOut));
    let creds = saved(NOW + 3_600_000).load().unwrap().unwrap();
    s.signed_in(creds).await;
    assert_eq!(s.access_token().await, Ok("access-0".to_owned()));
    s.sign_out().await;
    assert_eq!(s.vault.load(), Ok(None));
    assert_eq!(s.user().await, None);
}

/// Starts a renewal and returns once it is waiting for Twitch's answer.
async fn renewal_in_progress(s: &Arc<TestSession>) -> tokio::task::JoinHandle<()> {
    let task = tokio::spawn({
        let s = Arc::clone(s);
        async move {
            let _ = s.access_token().await;
        }
    });
    while s.refresher.calls.load(Ordering::SeqCst) == 0 {
        tokio::task::yield_now().await;
    }
    task
}

#[tokio::test(start_paused = true)]
async fn signing_out_during_a_renewal_leaves_nothing_in_the_vault() {
    let s = session(Ok(()), NOW - 1);
    let renewal = renewal_in_progress(&s).await;
    s.sign_out().await;
    renewal.await.unwrap();
    assert_eq!(s.vault.load(), Ok(None));
    assert_eq!(s.user().await, None);
}

#[tokio::test(start_paused = true)]
async fn signing_in_during_a_renewal_keeps_the_new_account() {
    let s = session(Ok(()), NOW - 1);
    let renewal = renewal_in_progress(&s).await;
    let other = Credentials {
        user_id: "43".into(),
        login: "other".into(),
        ..saved(NOW + 3_600_000).load().unwrap().unwrap()
    };
    s.signed_in(other.clone()).await;
    renewal.await.unwrap();
    assert_eq!(s.vault.load(), Ok(Some(other)));
    assert_eq!(s.user().await, Some(("43".into(), "other".into())));
}

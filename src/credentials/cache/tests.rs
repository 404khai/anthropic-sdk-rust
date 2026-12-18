// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{
    sync::{
        Barrier,
        atomic::{AtomicUsize, Ordering},
    },
    task::{Context, Wake},
};

use futures_util::FutureExt as _;
use tokio::{runtime::Runtime, task::yield_now};

use super::*;
use crate::transport::{AsyncSleep, Body, BoxError, TransportError, client_fn, sleep_fn};

/// A lifetime that is over at once. Zero would mark the token as one for a single request.
const EXPIRED: Duration = Duration::from_nanos(1);

/// The client that asks. Its timeouts never pass.
fn offline() -> Client {
    with_sleep(sleep_fn(|_| std::future::pending()))
}

fn with_sleep(sleep: impl AsyncSleep) -> Client {
    let http = client_fn(|_, _| async {
        Err::<http::Response<Body>, _>(TransportError::other("offline"))
    });
    let client = Client::builder().without_auth().http_client(http);
    client.async_sleep(sleep).build().expect("a client")
}

/// A source whose answers are `token-1`, `token-2` and so on, each after a
/// turn of the executor, and how often it was asked.
fn counting(lifetime: Option<Duration>) -> (Arc<TokenCache>, Arc<AtomicUsize>) {
    let asked = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&asked);
    let cache = TokenCache::new(move || {
        let number = count.fetch_add(1, Ordering::SeqCst) + 1;
        async move {
            tokio::task::yield_now().await;
            let token = AccessToken::new(format!("token-{number}"));
            Ok::<_, std::io::Error>(match lifetime {
                Some(lifetime) => token.expires_in(lifetime),
                None => token,
            })
        }
    });
    (cache, asked)
}

async fn token(cache: &Arc<TokenCache>) -> String {
    cache
        .lease(&offline())
        .await
        .expect("a token")
        .token
        .value()
        .to_owned()
}

#[tokio::test]
async fn requests_at_once_wait_for_one_refresh() {
    let (cache, asked) = counting(Some(Duration::from_secs(3600)));
    let tokens = futures_util::future::join_all((0..50).map(|_| token(&cache))).await;
    assert!(tokens.iter().all(|token| token == "token-1"));
    assert_eq!(token(&cache).await, "token-1");
    assert_eq!(asked.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_token_without_expiry_is_kept_until_it_is_refused() {
    let (cache, asked) = counting(None);
    let first = cache.lease(&offline()).await.expect("a token").token;
    assert_eq!(token(&cache).await, "token-1");
    cache.refuse(&first);
    assert_eq!(token(&cache).await, "token-2");
    // A second request that was refused with the old one asks for nothing.
    cache.refuse(&first);
    assert_eq!(token(&cache).await, "token-2");
    assert_eq!(asked.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn the_source_is_told_of_a_refusal() {
    /// Keeps its own token, so the client asks for it every time.
    #[derive(Default)]
    struct Told(Mutex<Vec<Option<String>>>);

    impl Credentials for Told {
        async fn token(&self, request: TokenRequest) -> Result<AccessToken, BoxError> {
            let mut told = self.0.lock().expect("log");
            told.push(request.refused().map(|token| token.value().to_owned()));
            let refusals = told.iter().flatten().count();
            Ok(AccessToken::new(format!("token-{refusals}")).expires_in(EXPIRED))
        }
    }

    let told = Arc::new(Told::default());
    let cache = TokenCache::new(Arc::clone(&told));
    let first = cache.lease(&offline()).await.expect("a token").token;
    assert_eq!(token(&cache).await, "token-0");
    // Refused for the first request after a second one has asked.
    cache.refuse(&first);
    assert_eq!(token(&cache).await, "token-1");
    // And for the second one, with the same token, once there is another.
    cache.refuse(&first);
    assert_eq!(token(&cache).await, "token-1");
    let told = told.0.lock().expect("log");
    assert_eq!(*told, [None, None, Some("token-0".to_owned()), None]);
}

/// A source of `token-1`, `token-2` and so on, each after a turn of the executor, that
/// notes the refused token that each request for one names.
#[derive(Default)]
struct Telling {
    lifetime: Option<Duration>,
    told: Mutex<Vec<Option<String>>>,
}

impl Telling {
    fn told(&self) -> Vec<Option<String>> {
        self.told.lock().expect("log").clone()
    }
}

impl Credentials for Telling {
    async fn token(&self, request: TokenRequest) -> Result<AccessToken, BoxError> {
        let number = {
            let mut told = self.told.lock().expect("log");
            told.push(request.refused().map(|token| token.value().to_owned()));
            told.len()
        };
        tokio::task::yield_now().await;
        let token = AccessToken::new(format!("token-{number}"));
        Ok(match self.lifetime {
            Some(lifetime) => token.expires_in(lifetime),
            None => token,
        })
    }
}

#[tokio::test]
async fn a_source_that_returns_a_rejected_token_is_told_and_called_again_once() {
    #[derive(Default)]
    struct Insisting(Mutex<Vec<Option<String>>>);

    impl Credentials for Insisting {
        async fn token(&self, request: TokenRequest) -> Result<AccessToken, BoxError> {
            let refused = request.refused().map(|token| token.value().to_owned());
            self.0.lock().expect("log").push(refused);
            Ok(AccessToken::new("fixed").expires_in(Duration::ZERO))
        }
    }

    let make: [fn(Arc<Insisting>) -> Arc<TokenCache>; 2] = [
        |source| TokenCache::for_keys(source),
        |source| TokenCache::new(source),
    ];
    for make in make {
        let source = Arc::new(Insisting::default());
        let cache = make(Arc::clone(&source));
        cache.refuse(&cache.lease(&offline()).await.expect("a token").token);
        source.0.lock().expect("log").clear();
        for _ in 0..2 {
            assert_eq!(token(&cache).await, "fixed");
        }
        let told = source.0.lock().expect("log").clone();
        assert_eq!(told, [None, Some("fixed".to_owned()), None]);
    }
}

#[tokio::test]
async fn a_late_refusal_of_an_older_token_does_not_hide_that_of_the_newest() {
    let telling = Arc::new(Telling::default());
    let cache = TokenCache::new(Arc::clone(&telling));
    let first = cache.lease(&offline()).await.expect("a token").token;
    cache.refuse(&first);
    let second = cache.lease(&offline()).await.expect("a token").token;
    cache.refuse(&second);
    cache.refuse(&first);
    assert_eq!(token(&cache).await, "token-3");
    assert_eq!(telling.told()[2].as_deref(), Some("token-2"));
}

#[tokio::test]
async fn a_refusal_outlasts_a_source_that_fails_or_gives_an_empty_token() {
    #[derive(Default)]
    struct Failing(Mutex<Vec<Option<String>>>);

    impl Credentials for Failing {
        async fn token(&self, request: TokenRequest) -> Result<AccessToken, BoxError> {
            let mut told = self.0.lock().expect("log");
            told.push(request.refused().map(|token| token.value().to_owned()));
            match told.len() {
                2 => Err("not now".into()),
                3 => Ok(AccessToken::new(" ")),
                number => Ok(AccessToken::new(format!("token-{number}"))),
            }
        }
    }

    let failing = Arc::new(Failing::default());
    let cache = TokenCache::new(Arc::clone(&failing));
    let first = cache.lease(&offline()).await.expect("a token").token;
    cache.refuse(&first);
    for _ in 0..2 {
        cache.lease(&offline()).await.err().expect("no token");
    }
    assert_eq!(token(&cache).await, "token-4");
    let told = Some("token-1".to_owned());
    assert_eq!(
        *failing.0.lock().expect("log"),
        [None, told.clone(), told.clone(), told]
    );
}

/// Lets the refresh end that the last request started.
async fn settled(cache: &Arc<TokenCache>) {
    let refresh = cache.state().refresh.clone();
    if let Some(refresh) = refresh {
        refresh.await;
    }
}

#[cfg(feature = "rt-tokio")]
#[tokio::test]
async fn an_early_refresh_runs_in_the_background() {
    let (cache, asked) = counting(Some(Duration::from_secs(100)));
    let tokens = [(); 3].map(|()| token(&cache));
    for token in tokens {
        assert_eq!(token.await, "token-1");
    }
    settled(&cache).await;
    assert_eq!(token(&cache).await, "token-2");
    assert_eq!(asked.load(Ordering::SeqCst), 2, "not again right away");

    cache.state().early_at = None;
    token(&cache).await;
    settled(&cache).await;
    assert_eq!(asked.load(Ordering::SeqCst), 3);
}

#[cfg(feature = "rt-tokio")]
#[tokio::test]
async fn an_early_refresh_that_fails_leaves_the_token() {
    let asked = Arc::new(AtomicUsize::new(0));
    let cache = TokenCache::new({
        let asked = Arc::clone(&asked);
        move || async move {
            match asked.fetch_add(1, Ordering::SeqCst) {
                0 => Ok(AccessToken::new("token").expires_in(Duration::from_secs(100))),
                _ => Err("not now"),
            }
        }
    });
    for _ in 0..4 {
        assert_eq!(token(&cache).await, "token");
    }
    assert_eq!(asked.load(Ordering::SeqCst), 2);
}

#[cfg(feature = "rt-tokio")]
#[tokio::test]
async fn a_refresh_from_before_a_rejection_counts_unless_it_returns_the_rejected_token() {
    for (second, sent, asks) in [("second", "second", 2), ("first", "third", 3)] {
        let asked = Arc::new(AtomicUsize::new(0));
        let cache = TokenCache::new({
            let asked = Arc::clone(&asked);
            move || async move {
                let token = ["first", second, "third"][asked.fetch_add(1, Ordering::SeqCst)];
                yield_now().await;
                Ok::<_, BoxError>(AccessToken::new(token).expires_in(Duration::from_secs(100)))
            }
        });
        let first = cache.lease(&offline()).await.expect("a token").token;
        assert_eq!(token(&cache).await, "first");
        cache.refuse(&first);
        assert_eq!(token(&cache).await, sent);
        assert_eq!(asked.load(Ordering::SeqCst), asks);
    }
}

#[cfg(feature = "rt-tokio")]
#[tokio::test]
async fn a_panic_of_the_source_reaches_the_request_that_called_it() {
    let asked = Arc::new(AtomicUsize::new(0));
    let cache = TokenCache::new(move || async move {
        let is_first = asked.fetch_add(1, Ordering::SeqCst) == 0;
        yield_now().await;
        assert!(!is_first, "scripted");
        Ok::<_, BoxError>("token")
    });
    let first = tokio::spawn({
        let cache = Arc::clone(&cache);
        async move { token(&cache).await }
    });
    yield_now().await;
    assert_eq!(token(&cache).await, "token");
    assert!(first.await.expect_err("a panic").is_panic());
}

#[tokio::test(start_paused = true)]
async fn a_source_that_never_answers_is_called_again() {
    let asked = Arc::new(AtomicUsize::new(0));
    let cache = TokenCache::new(move || async move {
        if asked.fetch_add(1, Ordering::SeqCst) == 0 {
            std::future::pending::<()>().await;
        }
        Ok::<_, BoxError>("token")
    });
    let client = with_sleep(sleep_fn(tokio::time::sleep));
    let asked_at = tokio::time::Instant::now();
    let error = cache.lease(&client).await.err();
    assert!(crate::credentials::is_timeout(&*error.expect("no token")));
    assert_eq!(asked_at.elapsed().as_secs(), REFRESH_TIMEOUT.as_secs());
    assert_eq!(token(&cache).await, "token");
}

#[tokio::test(start_paused = true)]
async fn a_source_that_never_answers_one_request_is_given_up_too() {
    // The first request also shares a refresh, which tells that the token is for one request.
    for answered in [0, 2] {
        let asked = Arc::new(AtomicUsize::new(0));
        let source = move || async move {
            if asked.fetch_add(1, Ordering::SeqCst) >= answered {
                std::future::pending::<()>().await;
            }
            Ok::<_, BoxError>(AccessToken::new("token").expires_in(Duration::ZERO))
        };
        let cache = if answered == 0 {
            TokenCache::for_keys(source)
        } else {
            TokenCache::new(source)
        };
        if answered > 0 {
            assert_eq!(token(&cache).await, "token");
        }
        let client = with_sleep(sleep_fn(tokio::time::sleep));
        let asked_at = tokio::time::Instant::now();
        let error = cache.lease(&client).await.err();
        assert!(crate::credentials::is_timeout(&*error.expect("no token")));
        assert_eq!(asked_at.elapsed(), REFRESH_TIMEOUT);
    }
}

#[cfg(feature = "rt-tokio")]
#[test]
fn a_refresh_starts_again_after_its_runtime_ended() {
    use tokio::runtime::Builder;

    let (cache, asked) = counting(None);
    // In a runtime with worker threads, the refresh could end before the runtime does.
    let runtime = || Builder::new_current_thread().build().expect("a runtime");
    runtime().block_on(async { assert!(cache.lease(&offline()).now_or_never().is_none()) });
    assert_eq!(runtime().block_on(token(&cache)), "token-2");
    assert_eq!(asked.load(Ordering::SeqCst), 2);
}

#[cfg(feature = "rt-tokio")]
#[test]
fn a_refresh_starts_again_for_a_request_in_another_runtime_but_not_a_login() {
    let source = || {
        let asked = Arc::new(AtomicUsize::new(0));
        move || {
            let is_first = asked.fetch_add(1, Ordering::SeqCst) == 0;
            async move {
                if is_first {
                    std::future::pending::<()>().await;
                }
                Ok::<_, BoxError>("token")
            }
        }
    };
    let login = TokenCache::for_checked_base_urls(source(), |_| Ok(()), Vec::new());
    for (cache, is_answered) in [(TokenCache::new(source()), true), (login, false)] {
        let (ending, runtime) = (Runtime::new().unwrap(), Runtime::new().unwrap());
        ending.block_on(async { assert!(cache.lease(&offline()).now_or_never().is_none()) });
        let client = offline();
        let mut lease = std::pin::pin!(cache.lease(&client));
        runtime.block_on(async { assert!(lease.as_mut().now_or_never().is_none()) });
        ending.shutdown_background();
        assert_eq!(runtime.block_on(lease).is_ok(), is_answered);
    }
}

#[test]
fn without_a_runtime_no_refresh_starts_early() {
    let (cache, asked) = counting(Some(Duration::from_secs(100)));
    assert!(cache.lease(&offline()).now_or_never().is_none());
    for _ in 0..3 {
        let lease = cache.lease(&offline()).now_or_never().expect("an answer");
        assert_eq!(lease.expect("a token").token.value(), "token-1");
    }
    assert_eq!(asked.load(Ordering::SeqCst), 1);
}

#[test]
fn without_a_runtime_a_refresh_goes_on_with_the_next_request() {
    let (cache, asked) = counting(None);
    assert!(cache.lease(&offline()).now_or_never().is_none());
    let lease = cache.lease(&offline()).now_or_never().expect("an answer");
    assert_eq!(lease.expect("a token").token.value(), "token-1");
    assert_eq!(asked.load(Ordering::SeqCst), 1);
}

#[test]
fn a_request_does_not_miss_the_refresh_if_one_that_polls_it_is_dropped() {
    let (entered, is_polled) = std::sync::mpsc::channel();
    let cache = TokenCache::new(move || {
        let entered = entered.clone();
        let mut is_first = true;
        std::future::poll_fn(move |cx| {
            if !std::mem::take(&mut is_first) {
                return Poll::Ready(Ok::<_, BoxError>("token"));
            }
            cx.waker().wake_by_ref();
            entered.send(()).expect("a test that waits");
            // The other request polls meanwhile.
            std::thread::sleep(Duration::from_millis(50));
            Poll::Pending
        })
    });
    std::thread::scope(|scope| {
        scope.spawn(|| assert!(cache.lease(&offline()).now_or_never().is_none()));
        is_polled.recv().expect("a poll");
        let runtime = Runtime::new().expect("a runtime");
        let asked_at = Instant::now();
        let answer = runtime
            .block_on(async { tokio::time::timeout(Duration::from_secs(5), token(&cache)).await });
        assert_eq!(answer.expect("an answer"), "token");
        assert!(asked_at.elapsed() < Duration::from_secs(5), "not woken");
    });
}

/// Counts how often it wakes its task.
#[derive(Default)]
struct CountingWaker(AtomicUsize);

impl Wake for CountingWaker {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

#[test]
fn a_request_sleeps_while_the_source_blocks_the_thread_of_another() {
    let barrier = Arc::new(Barrier::new(2));
    let blocked = Arc::clone(&barrier);
    let cache = TokenCache::new(move || {
        // The second request polls between these two.
        blocked.wait();
        blocked.wait();
        async { Ok::<_, BoxError>("token") }
    });
    let client = offline();
    let mut lease = std::pin::pin!(cache.lease(&client));
    let wakes = Arc::new(CountingWaker::default());
    let waker = Arc::clone(&wakes).into();
    let mut cx = Context::from_waker(&waker);
    let (polled, wakes_meanwhile) = std::thread::scope(|scope| {
        scope.spawn(|| cache.lease(&offline()).now_or_never());
        barrier.wait();
        let polled = lease.as_mut().poll(&mut cx);
        let wakes = wakes.0.load(Ordering::SeqCst);
        barrier.wait();
        (polled, wakes)
    });
    assert!(polled.is_pending());
    assert_eq!(wakes_meanwhile, 0);
    assert_eq!(wakes.0.load(Ordering::SeqCst), 1);
    assert!(lease.as_mut().poll(&mut cx).is_ready());
}

#[tokio::test]
async fn a_token_for_one_request_is_not_shared() {
    let zero = AccessToken::new("token").expires_in(Duration::ZERO);
    assert_eq!(zero.get_expires_at(), Some(UNIX_EPOCH));
    let (cache, asked) = counting(Some(Duration::ZERO));
    for expected in [["token-2", "token-3"], ["token-4", "token-5"]] {
        let mut tokens = futures_util::future::join_all([token(&cache), token(&cache)]).await;
        tokens.sort();
        assert_eq!(tokens, expected, "not the shared one");
    }
    assert_eq!(asked.load(Ordering::SeqCst), 5);
}

#[tokio::test]
async fn a_token_at_its_end_is_waited_for_and_its_failure_is_the_requests() {
    let (cache, asked) = counting(Some(Duration::from_secs(20)));
    assert_eq!(token(&cache).await, "token-1");
    assert_eq!(token(&cache).await, "token-2");
    assert_eq!(asked.load(Ordering::SeqCst), 2);

    let failing = TokenCache::new(|| async { Err::<AccessToken, _>("signed out") });
    let error = failing.lease(&offline()).await.err().expect("no token");
    assert_eq!(error.to_string(), "signed out");
    let empty = TokenCache::new(|| async { Ok::<_, BoxError>(" ") });
    let error = empty.lease(&offline()).await.err().expect("no token");
    assert_eq!(
        error.to_string(),
        "the credential source returned an empty token"
    );
}

#[tokio::test]
async fn a_refresh_goes_on_after_its_request_is_dropped() {
    let (cache, asked) = counting(None);
    {
        let first = token(&cache);
        let mut first = std::pin::pin!(first);
        assert!(
            first.as_mut().now_or_never().is_none(),
            "asked, and not answered yet"
        );
    }
    assert_eq!(token(&cache).await, "token-1");
    assert_eq!(asked.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn requests_share_again_after_a_token_that_lasts() {
    let asked = Arc::new(AtomicUsize::new(0));
    let cache = TokenCache::new(move || async move {
        let number = asked.fetch_add(1, Ordering::SeqCst) + 1;
        tokio::task::yield_now().await;
        let lifetime = Duration::from_secs(if number == 1 { 0 } else { 3600 });
        Ok::<_, BoxError>(AccessToken::new(format!("token-{number}")).expires_in(lifetime))
    });
    token(&cache).await;
    let second = cache.lease(&offline()).await.expect("a token").token;
    assert_eq!(token(&cache).await, "token-2");
    cache.refuse(&second);
    let tokens = futures_util::future::join(token(&cache), token(&cache)).await;
    assert_eq!(tokens, ("token-3".to_owned(), "token-3".to_owned()));
}

#[tokio::test]
async fn logins_and_platforms_share_a_token_with_a_zero_lifetime() {
    for scope in [Scope::Checked(|_| Ok(())), Scope::AnyBaseUrl] {
        let telling = Telling {
            lifetime: Some(Duration::ZERO),
            ..Telling::default()
        };
        let cache = TokenCache::scoped(telling, scope);
        let tokens = futures_util::future::join_all([token(&cache), token(&cache)]).await;
        assert_eq!(tokens, ["token-1", "token-1"]);
    }
}

#[tokio::test]
async fn every_request_fetches_its_own_key() {
    let asked = Arc::new(AtomicUsize::new(0));
    let cache = TokenCache::for_keys(move || async move {
        let number = asked.fetch_add(1, Ordering::SeqCst);
        tokio::task::yield_now().await;
        Ok::<_, BoxError>(format!("key-{number}"))
    });
    let keys = futures_util::future::join(token(&cache), token(&cache)).await;
    assert_eq!(keys, ("key-0".to_owned(), "key-1".to_owned()));
}

#[test]
fn a_response_inside_an_io_error_is_not_logged() {
    let body = r#"{"request_id":"req_1","grant":"secret"}"#;
    let status = http::StatusCode::BAD_REQUEST;
    let refusal = crate::ApiError::new(
        http::Method::GET,
        &http::Uri::from_static("/x"),
        status,
        http::HeaderMap::new(),
        body,
    );
    let error = std::io::Error::other(crate::CallError::Api(refusal));
    assert!(error.to_string().contains("secret"));
    assert!(!logged_text(&error).contains("secret"));
    assert_eq!(crate::credentials::request_id(&error), Some("req_1"));
}

#[test]
fn a_response_behind_a_pointer_is_found_and_not_logged() {
    let api_error = || {
        let body = r#"{"request_id":"req_1","grant":"secret"}"#;
        let status = http::StatusCode::SERVICE_UNAVAILABLE;
        crate::ApiError::new(
            http::Method::GET,
            &http::Uri::from_static("/x"),
            status,
            http::HeaderMap::new(),
            body,
        )
    };
    let call_error = || -> crate::CallError { crate::CallError::Api(api_error()) };
    let general = || -> crate::Error { call_error().into() };
    let shared: SharedError = Arc::new(call_error());
    let errors: [BoxError; 6] = [
        shared.into(),
        Arc::new(call_error()).into(),
        Box::new(Box::new(call_error())),
        Arc::new(general()).into(),
        Box::new(Box::new(api_error())),
        Arc::new(std::io::Error::other(call_error())).into(),
    ];
    for error in errors {
        assert!(error.to_string().contains("secret"));
        assert!(!logged_text(&*error).contains("secret"));
        assert!(crate::credentials::is_retryable(&*error));
        assert_eq!(crate::credentials::request_id(&*error), Some("req_1"));
    }
}

#[test]
fn the_text_of_an_unknown_error_is_not_logged() {
    #[derive(Debug, thiserror::Error)]
    #[error(transparent)]
    struct Transparent(std::io::Error);

    let secret = || std::io::Error::new(std::io::ErrorKind::NotFound, "secret");
    let errors: [(BoxError, &str); 3] = [
        ("secret".into(), "the credential source failed"),
        (Transparent(secret()).into(), "the credential source failed"),
        (secret().into(), "the credential source failed: NotFound"),
    ];
    for (error, logged) in errors {
        assert!(error.to_string().contains("secret"));
        assert_eq!(logged_text(&*error), logged);
    }
    let empty = AccessToken::new("").validated().expect_err("empty");
    assert_eq!(logged_text(&*empty), empty.to_string());
}

#[test]
fn nothing_prints_a_token() {
    let token = AccessToken::new("secret").expires_in(Duration::from_secs(1));
    assert!(!format!("{token:?}").contains("secret"));
    assert!(
        AccessToken::new("t")
            .expires_in(Duration::MAX)
            .remaining()
            .is_none()
    );
}

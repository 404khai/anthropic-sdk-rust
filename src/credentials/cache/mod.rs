// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The token cache. It stores the token that a [`Credentials`] implementation (the source)
//! returned, and calls the source again (a refresh) when a new token is needed.
//!
//! One refresh runs at a time, and the requests that wait for it share its result. In a tokio
//! runtime it is a task, so it finishes even if these requests are dropped: the response that it
//! waits for may contain a single-use refresh token.

#[cfg(test)]
mod tests;

use std::{
    collections::VecDeque,
    panic::AssertUnwindSafe,
    sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError, Weak},
    task::{Poll, Waker},
    time::{Duration, UNIX_EPOCH},
};

use futures_util::{
    FutureExt as _,
    future::{BoxFuture, Shared},
};

use super::{AccessToken, Credentials, SharedCredentials, TokenRequest};
use crate::{
    CallError, Client,
    time::Instant,
    transport::{BoxError, DeadlinePassed, with_deadline},
};

/// How long before expiry a refresh starts. Requests continue to use the current token meanwhile.
const REFRESH_EARLY: Duration = Duration::from_secs(120);

/// How long before expiry requests stop using the current token and wait for the next one.
pub(super) const REFRESH_BLOCKING: Duration = Duration::from_secs(30);

/// The minimum time between early refreshes.
const REFRESH_BACKOFF: Duration = Duration::from_secs(5);

/// How long a refresh may take, unless it is for a login or a platform.
const REFRESH_TIMEOUT: Duration = Duration::from_secs(120);

/// How much longer than the client's timeout those may take. A short limit could lose a login's
/// single-use refresh token, or stop a program that waits for someone to sign in.
const REFRESH_EXTRA_TIME: Duration = Duration::from_secs(120);

/// How many rejected tokens are remembered.
const MAX_REFUSED: usize = 64;

/// An error from the source, shared by all the requests that waited for the token.
pub(crate) type SharedError = Arc<dyn std::error::Error + Send + Sync>;

type Answer = Result<Arc<AccessToken>, SharedError>;

/// The current token of a source, shared by clients.
pub(crate) struct TokenCache {
    source: SharedCredentials,
    scope: Scope,
    state: Mutex<State>,
    /// Headers that were configured together with the credential but are not secret, such as a
    /// workspace id. A helper that copies the client and changes its credential still sends them.
    context_headers: Vec<(&'static str, String)>,
}

/// What the cache stores, and for which base URLs.
enum Scope {
    /// Tokens for the base URL of the first client that is built with this cache.
    BaseUrl(OnceLock<String>),
    /// Tokens for any base URL.
    AnyBaseUrl,
    /// Tokens for any base URL that passes the check function stored in this variant.
    Checked(fn(&str) -> Result<(), SharedError>),
    /// API keys, fetched for every request.
    Keys,
}

/// A token to send.
pub(crate) struct Lease {
    pub(crate) token: Arc<AccessToken>,
}

#[derive(Default)]
struct State {
    /// The newest token.
    token: Option<Arc<AccessToken>>,
    /// The tokens that the API rejected, newest first.
    refused: VecDeque<String>,
    /// The refresh that is running, shared by the requests that wait for it.
    refresh: Option<Shared<BoxFuture<'static, Outcome>>>,
    /// Whether a request is polling the refresh.
    is_polled: bool,
    /// The requests to wake when that poll is over.
    waiting: Vec<Waker>,
    /// When the last early refresh started.
    early_at: Option<Instant>,
}

/// How a refresh ended.
#[derive(Clone)]
enum Outcome {
    Answered(Answer),
    /// An early refresh failed. Requests that joined it start another one.
    FailedEarly,
    #[allow(dead_code, reason = "only a tokio runtime can end")]
    RuntimeEnded,
    Panicked,
}

impl TokenCache {
    pub(crate) fn new(source: impl Credentials) -> Arc<Self> {
        Self::scoped(source, Scope::BaseUrl(OnceLock::new()))
    }

    #[allow(dead_code, reason = "only the platform features use it")]
    pub(crate) fn for_any_base_url(source: impl Credentials) -> Arc<Self> {
        Self::scoped(source, Scope::AnyBaseUrl)
    }

    pub(crate) fn for_checked_base_urls(
        source: impl Credentials,
        check: fn(&str) -> Result<(), SharedError>,
        context_headers: Vec<(&'static str, String)>,
    ) -> Arc<Self> {
        Arc::new(Self {
            context_headers,
            ..Self::unshared(source, Scope::Checked(check))
        })
    }

    pub(crate) fn for_keys(source: impl Credentials) -> Arc<Self> {
        Self::scoped(source, Scope::Keys)
    }

    fn scoped(source: impl Credentials, scope: Scope) -> Arc<Self> {
        Arc::new(Self::unshared(source, scope))
    }

    fn unshared(source: impl Credentials, scope: Scope) -> Self {
        Self {
            source: SharedCredentials::new(source),
            scope,
            state: Mutex::default(),
            context_headers: Vec::new(),
        }
    }

    #[allow(dead_code, reason = "only helpers use it")]
    pub(crate) fn context_headers(&self) -> &[(&'static str, String)] {
        &self.context_headers
    }

    pub(crate) fn has_keys(&self) -> bool {
        matches!(self.scope, Scope::Keys)
    }

    /// Returns this cache if it is valid for `base_url`, or else a new one with the same source,
    /// so that a token fetched for one host is not sent to another.
    pub(crate) fn for_base_url(self: Arc<Self>, base_url: &str) -> Arc<Self> {
        match &self.scope {
            Scope::BaseUrl(own) if own.get_or_init(|| base_url.to_owned()) != base_url => {
                let scope = Scope::BaseUrl(OnceLock::from(base_url.to_owned()));
                Self::scoped(self.source.clone(), scope)
            }
            _ => self,
        }
    }

    /// Returns the token to send.
    pub(crate) async fn lease(self: &Arc<Self>, client: &Client) -> Result<Lease, SharedError> {
        if let Scope::Checked(check) = self.scope {
            check(client.base_url())?;
        }
        let newest = self.state().token.clone();
        let is_own = self.has_keys() || newest.is_some_and(|token| self.is_for_one_request(&token));
        let token = if is_own {
            self.own_token(client).await?
        } else {
            self.shared_token(client).await?
        };
        Ok(Lease { token })
    }

    /// Whether the source marked the token with `expires_in(Duration::ZERO)`. Each request then
    /// calls the source itself. Logins and platforms share such tokens anyway.
    fn is_for_one_request(&self, token: &AccessToken) -> bool {
        matches!(self.scope, Scope::BaseUrl(_)) && token.expires_at == Some(UNIX_EPOCH)
    }

    /// Records that the API rejected `token`.
    pub(crate) fn refuse(&self, token: &AccessToken) {
        let mut state = self.state();
        if !state.is_refused(token) {
            state.refused.truncate(MAX_REFUSED - 1);
            state.refused.push_front(token.value.clone());
        }
    }

    /// Calls the source for this request alone.
    async fn own_token(&self, client: &Client) -> Answer {
        let mut token = self.fetch_own(TokenRequest::new(client)).await?;
        // The source may have cached a token that the API rejected.
        let is_refused = self.state().is_refused(&token);
        if is_refused {
            let request = TokenRequest {
                refused: Some(token),
                ..TokenRequest::new(client)
            };
            token = self.fetch_own(request).await?;
        }
        self.store(&token, is_refused);
        Ok(token)
    }

    /// Calls the user's own token or key function, and gives up after two minutes.
    /// Logins never come here: they refresh in `new_refresh`, which waits longer.
    async fn fetch_own(&self, request: TokenRequest) -> Answer {
        let sleep = request.client().async_sleep();
        let call = with_deadline(fetch(&self.source, request), &sleep, REFRESH_TIMEOUT);
        // Boxed, because rustc refuses a program whose futures are nested too deeply, and this one is
        // inside the future of every call.
        Box::pin(call)
            .await
            .unwrap_or_else(|DeadlinePassed| Err(timed_out(REFRESH_TIMEOUT)))
    }

    /// Returns the current token, or waits for a refresh.
    async fn shared_token(self: &Arc<Self>, client: &Client) -> Answer {
        loop {
            let (current, refresh, is_joined) = {
                let mut state = self.state();
                let current = state.token.clone();
                let current = current
                    .filter(|token| lasts(token, REFRESH_BLOCKING) && !state.is_refused(token));
                if let Some(token) = &current {
                    let is_backing_off = state
                        .early_at
                        .is_some_and(|at| at.elapsed() < REFRESH_BACKOFF);
                    if is_backing_off || lasts(token, REFRESH_EARLY) {
                        return Ok(Arc::clone(token));
                    }
                    state.early_at = Some(Instant::now());
                }
                let running = state.refresh.clone();
                let is_joined = running.is_some();
                let refresh = running.unwrap_or_else(|| {
                    let refused = state.token.clone().filter(|token| state.is_refused(token));
                    self.new_refresh(client, refused, current.is_some())
                });
                state.refresh = Some(refresh.clone());
                (current, refresh, is_joined)
            };
            if let Some(token) = current {
                // Starts the refresh without waiting for it.
                let _ = self.wait_for(refresh).now_or_never();
                return Ok(token);
            }
            match self.wait_for(refresh).await {
                // Any of the requests that shared the refresh may have called the source.
                Outcome::Answered(Ok(token)) if self.is_for_one_request(&token) => {
                    return self.own_token(client).await;
                }
                // The API rejected the token during the refresh.
                Outcome::Answered(Ok(token)) if self.state().is_refused(&token) => {}
                Outcome::Answered(answer) => return answer,
                Outcome::FailedEarly => {}
                // It starts again in the runtime of this request, but not for a login, whose refresh
                // token may be used up.
                Outcome::RuntimeEnded if is_joined && !matches!(self.scope, Scope::Checked(_)) => {}
                Outcome::RuntimeEnded => {
                    return Err(BoxError::from("the tokio runtime ended during the refresh").into());
                }
                // The panic hook has already printed the message.
                Outcome::Panicked => {
                    std::panic::resume_unwind(Box::new("the credential source panicked"))
                }
            }
        }
    }

    /// Lets one request at a time poll the refresh. If two did, and the first was then dropped, the
    /// second could miss its wake-up.
    async fn wait_for(&self, mut refresh: Shared<BoxFuture<'static, Outcome>>) -> Outcome {
        std::future::poll_fn(|cx| match Turn::take(self, cx.waker()) {
            Some(_turn) => refresh.poll_unpin(cx),
            None => Poll::Pending,
        })
        .await
    }

    /// Returns a refresh that starts when it is first polled. `refused` is the token to replace, if
    /// the API rejected it.
    fn new_refresh(
        self: &Arc<Self>,
        client: &Client,
        refused: Option<Arc<AccessToken>>,
        is_early: bool,
    ) -> Shared<BoxFuture<'static, Outcome>> {
        let timeout = client.timeout().unwrap_or(Client::DEFAULT_TIMEOUT);
        let limit = match self.scope {
            Scope::BaseUrl(_) => REFRESH_TIMEOUT,
            _ => timeout.saturating_add(REFRESH_EXTRA_TIME),
        };
        let source = self.source.clone();
        let was_told = refused.is_some();
        let request = TokenRequest {
            refused,
            ..TokenRequest::new(client)
        };
        let running = ClearOnDrop(Arc::downgrade(self));
        let refresh = async move {
            let sleep = request.client().async_sleep();
            // A panic inside the `Shared` would not wake the requests that wait for it.
            let call = AssertUnwindSafe(fetch(&source, request)).catch_unwind();
            let answer = match with_deadline(call, &sleep, limit).await {
                Ok(Ok(answer)) => answer,
                Ok(Err(_panic)) => return Outcome::Panicked,
                Err(DeadlinePassed) => Err(timed_out(limit)),
            };
            if let Ok(token) = &answer
                && let Some(cache) = running.0.upgrade()
            {
                cache.store(token, was_told);
            }
            match answer {
                Err(error) if is_early => {
                    warn_of(&error);
                    Outcome::FailedEarly
                }
                answer => Outcome::Answered(answer),
            }
        };
        spawn_if_pending(refresh, is_early).boxed().shared()
    }

    /// Stores a token. If the source was told of a rejected token, what it returns is used, even if
    /// the API rejected that too.
    fn store(&self, token: &Arc<AccessToken>, was_told: bool) {
        let mut state = self.state();
        if was_told {
            state.refused.retain(|refused| *refused != token.value);
        }
        state.token = Some(Arc::clone(token));
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl State {
    fn is_refused(&self, token: &AccessToken) -> bool {
        self.refused.contains(&token.value)
    }
}

/// A request's turn to poll the refresh.
struct Turn<'a>(&'a TokenCache);

impl<'a> Turn<'a> {
    /// If it is another request's turn, `waker` is woken when that is over.
    fn take(cache: &'a TokenCache, waker: &Waker) -> Option<Self> {
        let mut state = cache.state();
        if state.is_polled {
            if !state.waiting.iter().any(|other| other.will_wake(waker)) {
                state.waiting.push(waker.clone());
            }
            return None;
        }
        state.is_polled = true;
        Some(Self(cache))
    }
}

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        let mut state = self.0.state();
        state.is_polled = false;
        let waiting = std::mem::take(&mut state.waiting);
        // Released first, because a waker may poll its request.
        drop(state);
        waiting.into_iter().for_each(Waker::wake);
    }
}

/// Removes the refresh from its cache when it ends, also if its runtime ends.
struct ClearOnDrop(Weak<TokenCache>);

impl Drop for ClearOnDrop {
    fn drop(&mut self) {
        if let Some(cache) = self.0.upgrade() {
            let ended = cache.state().refresh.take();
            // Dropped after the lock is released.
            drop(ended);
        }
    }
}

/// Continues `refresh` in a tokio task if it has to wait, so that it finishes even if no request
/// polls it. The first poll is in the task of the request, where the source can read task-local
/// values. Without a tokio runtime, the requests poll it, and no refresh starts early, since it could
/// stop in the middle.
async fn spawn_if_pending(
    refresh: impl Future<Output = Outcome> + Send + 'static,
    is_early: bool,
) -> Outcome {
    #[cfg(all(feature = "rt-tokio", not(target_family = "wasm")))]
    if let Ok(runtime) = tokio::runtime::Handle::try_current() {
        let mut refresh = Box::pin(refresh);
        if let Some(outcome) = refresh.as_mut().now_or_never() {
            return outcome;
        }
        let task = runtime.spawn(tracing::Instrument::in_current_span(refresh));
        return task.await.unwrap_or(Outcome::RuntimeEnded);
    }
    if is_early {
        return Outcome::FailedEarly;
    }
    refresh.await
}

async fn fetch(source: &SharedCredentials, request: TokenRequest) -> Answer {
    let token = source.token(request).await;
    token
        .and_then(AccessToken::validated)
        .map(Arc::new)
        .map_err(SharedError::from)
}

fn timed_out(limit: Duration) -> SharedError {
    Arc::new(CallError::attempt_timeout("", limit))
}

/// Whether the token is valid for longer than `time`.
fn lasts(token: &AccessToken, time: Duration) -> bool {
    token.remaining().is_none_or(|left| left > time)
}

fn warn_of(error: &SharedError) {
    tracing::warn!(
        target: "anthropic::credentials",
        error = %logged_text(&**error),
        "could not refresh the access token"
    );
}

/// Describes the error without its text, which can quote a secret. For example, a token endpoint's
/// error response can repeat a secret from the request.
fn logged_text(error: &(dyn std::error::Error + 'static)) -> String {
    if let Some(part) = super::causes(error).find_map(crate::error::Part::of) {
        return crate::telemetry::log::Reason(part).to_string();
    }
    if let Some(invalid) = error.downcast_ref::<super::InvalidToken>() {
        return invalid.to_string();
    }
    match super::causes(error).find_map(|cause| cause.downcast_ref::<std::io::Error>()) {
        Some(error) => format!("the credential source failed: {:?}", error.kind()),
        None => "the credential source failed".to_owned(),
    }
}

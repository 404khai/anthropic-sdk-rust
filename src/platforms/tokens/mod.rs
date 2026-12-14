// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Bearer tokens fetched from a token source.

#[cfg(all(test, feature = "test-util", feature = "rt-tokio"))]
mod tests;

use std::{
    sync::Arc,
    time::{Duration, UNIX_EPOCH},
};

use crate::{
    Client,
    credentials::{
        AccessToken, Credentials, Lease, SharedCredentials, SharedError, TokenCache, TokenRequest,
        is_retryable,
    },
    error::RequestError,
    host::Request,
    time::Instant,
    transport::BoxError,
};

/// If a fetch takes longer than this, its token may have expired. The fetch is then repeated,
/// unless the token has an expiry in the future.
const MAX_FETCH_TIME: Duration = Duration::from_secs(60);

/// A token source, shared by clones.
#[derive(Clone)]
pub(super) struct Tokens {
    source: Source,
    /// The start of the error message when no token can be fetched.
    failure: &'static str,
}

#[derive(Clone)]
enum Source {
    OneIdentity(Arc<TokenCache>),
    OfCaller(SharedCredentials),
}

impl Tokens {
    /// For a source that has one identity. Requests share its tokens and one fetch.
    pub(super) fn new(source: impl Credentials, failure: &'static str) -> Self {
        let cache = TokenCache::for_any_base_url(UncachedWithoutExpiry(source));
        let source = Source::OneIdentity(cache);
        Self { source, failure }
    }

    /// For a source that may choose the token by who is calling. Each request calls it itself.
    pub(super) fn of_caller(source: impl Credentials, failure: &'static str) -> Self {
        let source = Source::OfCaller(SharedCredentials::new(source));
        Self { source, failure }
    }

    pub(super) fn provided(provider: impl Credentials) -> Self {
        let failure = "could not get a token from the token provider";
        Self::of_caller(provider, failure)
    }

    pub(super) async fn authorize(&self, request: &mut Request) -> Result<(), RequestError> {
        let (lease, cache) = self.lease(request.client()).await?;
        request.set_token(&cache, lease)
    }

    /// Returns a token, and the cache to notify if it is rejected.
    pub(super) async fn lease(
        &self,
        client: &Client,
    ) -> Result<(Lease, Arc<TokenCache>), RequestError> {
        let cache = match &self.source {
            Source::OneIdentity(cache) => Arc::clone(cache),
            // A cache for keys fetches in this task. It serves this request alone, so that no
            // other caller's fetch hears of a rejection.
            Source::OfCaller(source) => TokenCache::for_keys(source.clone()),
        };
        let lease = cache.lease(client).await.map_err(|error| {
            let (transient, error) = match error.downcast_ref() {
                Some(Transient(source)) => (true, Arc::clone(source)),
                None => (is_retryable(&*error), error),
            };
            RequestError::no_host_token(self.failure, error).transient(transient)
        })?;
        Ok((lease, cache))
    }
}

/// Marks a failure as transient.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub(super) struct Transient(SharedError);

impl Transient {
    pub(super) fn boxed(source: impl Into<BoxError>) -> BoxError {
        Box::new(Self(source.into().into()))
    }
}

/// Stops the cache from reusing a token that has no expiry, by marking it as already expired. Cloud
/// tokens always expire, so a source that reports no expiry is assumed to cache and refresh its
/// tokens itself.
struct UncachedWithoutExpiry<C>(C);

impl<C: Credentials> UncachedWithoutExpiry<C> {
    async fn fetch(&self, request: TokenRequest) -> Result<AccessToken, BoxError> {
        let asked_at = Instant::now();
        let token = self.0.token(request).await?;
        // A source can count the lifetime from the end of the fetch, which is late after a stall.
        // For other sources, the token is renewed early by the duration of the fetch.
        let expiry = token.get_expires_at();
        let expiry = expiry.and_then(|expiry| expiry.checked_sub(asked_at.elapsed()));
        // Not `now`, which is in the future again if the clock is set back.
        Ok(token.expires_at(expiry.unwrap_or(UNIX_EPOCH)))
    }
}

impl<C: Credentials> Credentials for UncachedWithoutExpiry<C> {
    async fn token(&self, request: TokenRequest) -> Result<AccessToken, BoxError> {
        let asked_at = Instant::now();
        let first = self.fetch(request.clone()).await;
        let expiry = first.as_ref().ok().and_then(AccessToken::get_expires_at);
        // The fetch makes progress only while an API request is running, so it can stall between
        // requests and finish after the token has expired. The API call would then fail, since a
        // 401 is not retried.
        if asked_at.elapsed() > MAX_FETCH_TIME
            && expiry.is_none_or(|expiry| expiry <= crate::time::now())
        {
            return self.fetch(request).await;
        }
        first
    }
}

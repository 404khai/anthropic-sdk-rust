// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Access tokens that a client fetches, caches and refreshes.
//!
//! To give a client a source of tokens, pass it to
//! [`ClientBuilder::credentials`](crate::ClientBuilder::credentials). The source can be a
//! [`TokenFile`], a function that returns a token, or any other type that implements
//! [`Credentials`]. The docs of [`ClientBuilder::from_env`](crate::ClientBuilder::from_env)
//! list where a client looks for credentials in the environment.

use std::{
    fmt, io,
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use futures_util::future::BoxFuture;

use crate::{
    Client, ConfigError,
    dispatch::{add_to_header, is_additive_header},
    error::{InvalidHeader, Part},
    time,
    transport::BoxError,
};

mod env;
mod login;
pub mod profiles;
#[cfg(all(test, feature = "test-util"))]
mod tests;

pub(crate) mod ambient;
mod cache;
mod sign_in_error;
mod token_endpoint;
mod workload_identity;

pub(crate) use cache::{Lease, SharedError, TokenCache};
pub use sign_in_error::{OAuthErrorCode, SignInError};
pub use workload_identity::{IdentityToken, WorkloadIdentity, WorkloadIdentityBuilder};

/// An access token and its expiry.
///
/// A string converts into a token without an expiry. For a source passed to
/// [`ClientBuilder::credentials`](crate::ClientBuilder::credentials), the client caches such a
/// token and uses it until the API rejects it.
///
/// If your source caches tokens itself, or chooses them by who is calling, call
/// `expires_in(Duration::ZERO)` on all tokens that it returns. The client sends such a token with
/// one request only. Later requests call the source in the task that sends them, so calls can run
/// at the same time and are cancelled with their request. Until such a token has come, requests
/// share one call and its error, and the call can continue in another task. So find out who is
/// calling before the first `.await`.
#[derive(Clone)]
pub struct AccessToken {
    value: String,
    expires_at: Option<SystemTime>,
    headers: Vec<(String, String)>,
    invalid_header: Option<InvalidHeader>,
    /// Extra data, keyed by type, such as the signing keys of a platform that uses no bearer token.
    extensions: http::Extensions,
}

impl AccessToken {
    /// Creates a token without an expiry. Set one with [`expires_in`](Self::expires_in) or
    /// [`expires_at`](Self::expires_at).
    #[must_use]
    pub fn new(token: impl Into<String>) -> Self {
        Self {
            value: token.into(),
            expires_at: None,
            headers: Vec::new(),
            invalid_header: None,
            extensions: http::Extensions::new(),
        }
    }

    /// Sets when the token expires.
    #[must_use]
    pub fn expires_at(mut self, time: SystemTime) -> Self {
        self.expires_at = Some(time);
        self
    }

    /// Sets the token to expire after `lifetime`, counted from now. A zero lifetime sets the expiry
    /// to [`UNIX_EPOCH`], which marks the token as good [for one request](Self). If you compute the
    /// lifetime and requests must share one call, keep it above zero.
    #[must_use]
    pub fn expires_in(self, lifetime: Duration) -> Self {
        if lifetime.is_zero() {
            return self.expires_at(UNIX_EPOCH);
        }
        match time::now().checked_add(lifetime) {
            Some(time) => self.expires_at(time),
            None => self,
        }
    }

    /// Adds a header to send with the token, unless the request already sets that header. The value
    /// of `anthropic-beta` is added to the one that the request sets.
    ///
    /// A redirect to another origin removes the token but not this header, so the header must not
    /// contain a secret. If the name or value is invalid, requests that use the token fail.
    #[must_use]
    pub fn header<K, V>(mut self, name: K, value: V) -> Self
    where
        http::HeaderName: TryFrom<K, Error: Into<http::Error>>,
        http::HeaderValue: TryFrom<V, Error: Into<http::Error>>,
    {
        match crate::dispatch::header_strings(name, value) {
            Ok(header) => self.headers.push(header),
            Err(invalid) => self.invalid_header = Some(invalid),
        }
        self
    }

    /// Returns the token. The `Debug` output redacts it.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }

    /// Returns when the token expires, or `None` if it has no expiry.
    #[must_use]
    pub fn get_expires_at(&self) -> Option<SystemTime> {
        self.expires_at
    }

    pub(crate) fn headers(&self) -> &[(String, String)] {
        &self.headers
    }

    #[allow(dead_code, reason = "only the platform features use it")]
    pub(crate) fn with_extension<T: Clone + Send + Sync + 'static>(mut self, value: T) -> Self {
        self.extensions.insert(value);
        self
    }

    #[allow(dead_code, reason = "only the platform features use it")]
    pub(crate) fn extension<T: Send + Sync + 'static>(&self) -> Option<&T> {
        self.extensions.get()
    }

    /// Trims the token, since a token read from a file often ends in a newline. Fails if the token
    /// is empty, or if the token or one of its headers is not valid in an HTTP header.
    fn validated(mut self) -> Result<Self, BoxError> {
        self.value = self.value.trim().to_owned();
        if self.value.is_empty() {
            return Err(InvalidToken::Empty.into());
        }
        if http::HeaderValue::from_str(&self.value).is_err() {
            return Err(InvalidToken::NotAHeaderValue.into());
        }
        if let Some(invalid) = self.invalid_header {
            return Err(ConfigError::from(invalid).into());
        }
        Ok(self)
    }

    fn remaining(&self) -> Option<Duration> {
        let expiry = self.expires_at?;
        Some(expiry.duration_since(time::now()).unwrap_or_default())
    }
}

#[derive(Debug, thiserror::Error)]
enum InvalidToken {
    #[error("the credential source returned an empty token")]
    Empty,
    #[error("the credential source returned a token that cannot be sent in an HTTP header")]
    NotAHeaderValue,
}

impl From<String> for AccessToken {
    fn from(token: String) -> Self {
        Self::new(token)
    }
}

impl From<&str> for AccessToken {
    fn from(token: &str) -> Self {
        Self::new(token)
    }
}

impl From<&String> for AccessToken {
    fn from(token: &String) -> Self {
        Self::new(token)
    }
}

impl fmt::Debug for AccessToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AccessToken")
            .field("value", &"REDACTED")
            .field("expires_at", &self.expires_at)
            .field("headers", &crate::dispatch::names_redacted(&self.headers))
            .finish_non_exhaustive()
    }
}

/// The argument of [`Credentials::token`]: a client to fetch the token with, and the token that the
/// API rejected, if any.
#[derive(Clone, Debug)]
pub struct TokenRequest {
    client: Client,
    refused: Option<Arc<AccessToken>>,
}

impl TokenRequest {
    /// Creates the `TokenRequest` that `client` passes to [`Credentials::token`] when it first
    /// needs a token. Use it to test a [`Credentials`] implementation.
    #[must_use]
    pub fn new(client: &Client) -> Self {
        Self {
            client: client.for_token_requests(),
            refused: None,
        }
    }

    /// Marks `token` as rejected by the API, as the client does after a 401 response.
    /// [`refused`](Self::refused) then returns it.
    #[must_use]
    pub fn after_refusal(mut self, token: AccessToken) -> Self {
        self.refused = Some(Arc::new(token));
        self
    }

    /// Returns a client to fetch the token with.
    ///
    /// It shares the connection pool, base URL and default headers of the client that needs the
    /// token, but adds no credential and runs no middleware. Headers added with
    /// [`Client::with_options`] are not included. The bodies of its requests and responses are not
    /// logged. It does not follow redirects, because a redirect could forward a secret to another
    /// host. If [`max_response_bytes`](crate::ClientBuilder::max_response_bytes) is set, it applies
    /// here too, but a limit below 1 MiB is raised to 1 MiB.
    ///
    /// The values of most response headers are not logged either, and its calls have no span. The
    /// `Api` and `Decode` errors of its calls leave the body of the response out of their text, and
    /// their `raw_body()` returns it.
    #[must_use]
    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Returns the token that the API rejected, or `None` if the client needs a token for another
    /// reason. A source that caches tokens should not return the rejected token again.
    ///
    /// If a source of [`ClientBuilder::credentials`](crate::ClientBuilder::credentials) returns a
    /// recently rejected token with `expires_in(Duration::ZERO)` again, the client calls it once
    /// more and passes the token here.
    #[must_use]
    pub fn refused(&self) -> Option<&AccessToken> {
        self.refused.as_deref()
    }
}

/// A source of access tokens.
///
/// The simplest source is an async function or closure without arguments. It returns
/// `Result<T, E>`, where `T` converts into an [`AccessToken`] (as `String` and `&str` do) and `E`
/// converts into a [`BoxError`]. A closure must be `Clone`, so wrap captured values that are not
/// `Clone` in an [`Arc`]:
///
/// ```
/// # use std::sync::Arc;
/// # use anthropic::Client;
/// # struct SignIn;
/// # impl SignIn { async fn token(&self) -> Result<String, std::io::Error> { Ok("token".into()) } }
/// # let sign_in = Arc::new(SignIn);
/// let builder = Client::builder().credentials(move || async move { sign_in.token().await });
/// ```
///
/// You can also implement the trait for your own type. To fetch the token over HTTP, use the client
/// that [`TokenRequest::client`] returns:
///
/// ```
/// use std::time::Duration;
///
/// use anthropic::{
///     credentials::{AccessToken, Credentials, TokenRequest},
///     transport::BoxError,
/// };
///
/// struct SignIn {
///     user: String,
///     password: String,
/// }
///
/// #[derive(serde::Deserialize)]
/// struct SignedIn {
///     token: String,
///     seconds: u64,
/// }
///
/// impl Credentials for SignIn {
///     async fn token(&self, request: TokenRequest) -> Result<AccessToken, BoxError> {
///         let signed_in: SignedIn = request
///             .client()
///             .post("/sign-in")
///             .json_body(&[&self.user, &self.password])
///             .await?;
///         let lifetime = Duration::from_secs(signed_in.seconds);
///         Ok(AccessToken::new(signed_in.token).expires_in(lifetime))
///     }
/// }
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a source of tokens",
    note = "pass a function that takes no arguments and returns a `Send` future of `Result<T, E>`, where `T` converts into an `AccessToken` (as `String` and `&str` do) and `E` converts into a `BoxError`",
    note = "a closure must be `Clone`: wrap captured values that are not `Clone` in an `Arc`",
    note = "for an existing token, pass `AccessToken::new(token)` or `TokenFile::new(path)`",
    note = "or implement `Credentials` for a type"
)]
pub trait Credentials: Send + Sync + 'static {
    /// Returns a token for the client's next requests.
    ///
    /// For a source set with [`ClientBuilder::credentials`](crate::ClientBuilder::credentials), the
    /// client runs one call to `token` at a time. Requests that need the token wait for that call,
    /// and fail if their own timeout elapses first. The call is cancelled after two minutes. After a
    /// token with `expires_in(Duration::ZERO)`, each request makes its own call, until another kind
    /// of token comes.
    ///
    /// With the `rt-tokio` feature, in a tokio runtime, a shared call continues in a task when it
    /// first has to wait. It then finishes even if the requests are dropped, and cannot read their
    /// task-local values. Otherwise, it runs only while a request waits for it. If it panics, the
    /// requests that wait for it panic too.
    ///
    /// To send a request from this method, use [`TokenRequest::client`]. Do not use the client that
    /// these credentials belong to: its request would call or wait for this method, and never end.
    ///
    /// # Errors
    ///
    /// If this method returns an error, the waiting requests fail with
    /// [`RequestError::Credentials`](crate::error::RequestError::Credentials), and
    /// [`CallError::downcast_ref`](crate::CallError::downcast_ref) returns the error.
    ///
    /// The client may log a failure that no request returns, such as a failed early refresh. The
    /// log leaves out the text of your error, because it can quote a secret.
    ///
    /// Return an error of the SDK as it is, as a `source`, or in one `io::Error`, `Arc` or `Box`.
    /// The following can hide it, and the failure is then not
    /// [retryable](crate::CallError::is_retryable):
    ///
    /// - text made from the error, such as `error.to_string()`
    /// - an `anyhow::Error` without context
    /// - an `#[error(transparent)]` wrapper
    fn token(
        &self,
        request: TokenRequest,
    ) -> impl Future<Output = Result<AccessToken, BoxError>> + Send;
}

impl<T: Credentials> Credentials for Arc<T> {
    async fn token(&self, request: TokenRequest) -> Result<AccessToken, BoxError> {
        (**self).token(request).await
    }
}

impl<F, Fut, T, E> Credentials for F
where
    F: FnOnce() -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = Result<T, E>> + Send,
    T: Into<AccessToken>,
    E: Into<BoxError>,
{
    async fn token(&self, _request: TokenRequest) -> Result<AccessToken, BoxError> {
        match self.clone()().await {
            Ok(token) => Ok(token.into()),
            Err(error) => Err(error.into()),
        }
    }
}

/// Always returns this token.
impl Credentials for AccessToken {
    async fn token(&self, _request: TokenRequest) -> Result<AccessToken, BoxError> {
        Ok(self.clone())
    }
}

/// A token in a file that another process keeps up to date.
///
/// The client does not cache these tokens. The file is read for every request, so a rotated token
/// takes effect immediately.
///
/// ```
/// # use anthropic::Client;
/// use anthropic::credentials::TokenFile;
///
/// let builder = Client::builder().credentials(TokenFile::new("/run/secrets/token"));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenFile {
    path: PathBuf,
}

impl TokenFile {
    /// Creates a source that reads the token from the file at `path` and trims whitespace.
    #[must_use]
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Returns the path of the file.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Credentials for TokenFile {
    async fn token(&self, _request: TokenRequest) -> Result<AccessToken, BoxError> {
        // A blocking read, because the file is small and the async runtime is not known here.
        let text = std::fs::read_to_string(&self.path)
            .map_err(|error| with_path(error, "read the token file", &self.path))?;
        match text.trim() {
            "" => Err(format!("the token file {} is empty", self.path.display()).into()),
            token => Ok(AccessToken::new(token).expires_in(Duration::ZERO)),
        }
    }
}

/// The credential of a [`Client`], for use in requests that you send with a different HTTP client.
/// It is returned by [`Client::authorization`].
///
/// ```no_run
/// # #[cfg(feature = "reqwest-0_13")]
/// # async fn run(client: anthropic::Client) -> Result<(), Box<dyn std::error::Error>> {
/// # use anthropic::transport::reqwest;
/// let http = reqwest::Client::new();
/// let mut request = http.get(client.base_url()).build()?;
/// let authorization = client.authorization().await?;
/// authorization.apply_to(request.headers_mut());
/// let response = http.execute(request).await?;
/// if response.status() == 401 && authorization.invalidate() {
///     // Fetch a new authorization and retry once.
/// }
/// # Ok(())
/// # }
/// ```
///
/// Send the credential only to the origin of the client's base URL. The `Debug` output redacts it.
#[derive(Clone)]
pub struct Authorization {
    pub(crate) credential: http::HeaderMap,
    pub(crate) token_headers: http::HeaderMap,
    /// Pairs of a header name and an entry to add to that header's comma-separated list.
    pub(crate) list_entries: Vec<(&'static str, &'static str)>,
    pub(crate) token: Option<(Arc<TokenCache>, Arc<AccessToken>)>,
}

impl Authorization {
    /// Inserts the credential and the headers that are sent with it into `headers`.
    pub fn apply_to(&self, headers: &mut http::HeaderMap) {
        headers.extend(self.credential.clone());
        for (name, value) in &self.token_headers {
            match value.to_str() {
                // Fails only if the merged value is invalid. The header is then left unchanged.
                Ok(entries) if is_additive_header(name.as_str()) => {
                    let _ = add_to_header(headers, name.as_str(), entries, true);
                }
                _ => {
                    headers.entry(name).or_insert_with(|| value.clone());
                }
            }
        }
        for &(name, entry) in &self.list_entries {
            let _ = add_to_header(headers, name, entry, false);
        }
    }

    /// Reports that the API rejected this credential, so that the next
    /// [`Client::authorization`] fetches a new credential.
    ///
    /// Returns `false` if the credential does not come from a [`Credentials`] source, for example
    /// because it is a fixed key that was passed to a builder method as a string. In that case
    /// there is no new credential to fetch.
    ///
    /// If it returns `true`, retry the request only once, because a source may return the same
    /// token.
    #[expect(clippy::must_use_candidate, reason = "called for its effect")]
    pub fn invalidate(self) -> bool {
        let Some((cache, token)) = self.token else {
            return false;
        };
        cache.refuse(&token);
        true
    }
}

impl fmt::Debug for Authorization {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names = self.credential.keys().chain(self.token_headers.keys());
        f.debug_struct("Authorization")
            .field("headers", &names.collect::<Vec<_>>())
            .finish_non_exhaustive()
    }
}

/// A cloneable wrapper that can contain any [`Credentials`]. Use it to choose a source at run time.
#[derive(Clone)]
pub struct SharedCredentials(Arc<dyn DynCredentials>);

impl SharedCredentials {
    /// Wraps `credentials`, unless it is already a `SharedCredentials`.
    #[must_use]
    pub fn new(credentials: impl Credentials) -> Self {
        match (&credentials as &dyn std::any::Any).downcast_ref::<Self>() {
            Some(shared) => shared.clone(),
            None => Self(Arc::new(credentials)),
        }
    }
}

impl Credentials for SharedCredentials {
    async fn token(&self, request: TokenRequest) -> Result<AccessToken, BoxError> {
        self.0.token_boxed(request).await
    }
}

impl fmt::Debug for SharedCredentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SharedCredentials").finish_non_exhaustive()
    }
}

/// The dyn-compatible form of [`Credentials`]. `Any` allows downcasting to a known source.
trait DynCredentials: std::any::Any + Send + Sync {
    fn token_boxed(&self, request: TokenRequest) -> BoxFuture<'_, Result<AccessToken, BoxError>>;
}

impl<T: Credentials> DynCredentials for T {
    fn token_boxed(&self, request: TokenRequest) -> BoxFuture<'_, Result<AccessToken, BoxError>> {
        Box::pin(self.token(request))
    }
}

/// Adds the action and the path to the message of an I/O error, keeping its kind.
fn with_path(error: io::Error, action: &str, path: &Path) -> io::Error {
    let message = format!("could not {action} {}: {error}", path.display());
    io::Error::new(error.kind(), FileError { message, error })
}

#[derive(Debug)]
struct FileError {
    message: String,
    error: io::Error,
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for FileError {
    /// Returns an OS error as the source even though the message already includes its text, because
    /// callers have no other way to reach its `raw_os_error`.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self.error.raw_os_error() {
            Some(_) => Some(&self.error),
            None => self.error.source(),
        }
    }
}

fn causes<'a>(
    error: &'a (dyn std::error::Error + 'static),
) -> impl Iterator<Item = &'a (dyn std::error::Error + 'static)> {
    std::iter::successors(Some(error), |&cause| crate::error::cause_of(cause))
}

/// Whether an error from a credential source is transient.
pub(crate) fn is_retryable(error: &(dyn std::error::Error + 'static)) -> bool {
    causes(error).any(|cause| {
        cause
            .downcast_ref()
            .map(SignInError::is_retryable)
            .or_else(|| Part::of(cause).map(Part::is_retryable))
            .unwrap_or(false)
    })
}

/// Whether a request made by the credential source timed out.
pub(crate) fn is_timeout(error: &(dyn std::error::Error + 'static)) -> bool {
    causes(error).any(|cause| {
        cause.downcast_ref().is_some_and(SignInError::is_timeout)
            || Part::of(cause).is_some_and(Part::is_timeout)
    })
}

/// The request id of the credential source's failed request.
pub(crate) fn request_id<'a>(error: &'a (dyn std::error::Error + 'static)) -> Option<&'a str> {
    causes(error).find_map(|cause| {
        cause
            .downcast_ref()
            .and_then(SignInError::request_id)
            .or_else(|| Part::of(cause)?.request_id())
    })
}

/// A search for credentials, deferred until `build` so that it runs only if it is needed.
#[derive(Clone)]
pub(crate) struct Lookup {
    /// The `ClientBuilder` method that registered the lookup.
    pub(crate) setter: &'static str,
    /// Runs the search. Its argument is the base URL set on the client, if any.
    pub(crate) find: Arc<Find>,
}

type Find = dyn Fn(Option<&str>) -> Result<Option<ResolvedCredentials>, ConfigError> + Send + Sync;

pub(crate) struct ResolvedCredentials {
    pub(crate) credentials: Arc<TokenCache>,
    /// A base URL that the lookup found along with the credentials, for example in a config file.
    /// It is used unless the client has a base URL set.
    pub(crate) base_url: Option<String>,
}

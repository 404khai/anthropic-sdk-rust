// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{fmt, sync::Arc, time::Duration};

use super::{Body, BoxFuture, TransportError};

/// The settings that the transport receives for one attempt (the first request of an API call, or a
/// retry).
///
/// The SDK enforces `timeout` and `read_timeout` itself. It cannot enforce `connect_timeout`, so
/// that timeout applies only if the transport enforces it.
///
/// To create a value in a test, start from [`Default`]:
///
/// ```
/// # use std::time::Duration;
/// # use anthropic::transport::AttemptOptions;
/// let mut options = AttemptOptions::default();
/// options.timeout = Some(Duration::from_secs(30));
/// options.retries_taken = 1;
/// # assert!(!options.expect_stream);
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct AttemptOptions {
    /// The timeout of the whole attempt. `None` if the response is streamed or there is no limit.
    pub timeout: Option<Duration>,
    /// The longest wait between chunks of a streamed response. `None` if the response is not
    /// streamed or there is no limit.
    pub read_timeout: Option<Duration>,
    /// The timeout for establishing a connection. `None` if there is no limit.
    pub connect_timeout: Option<Duration>,
    /// Whether the response is streamed.
    pub expect_stream: bool,
    /// The number of retries before this attempt.
    pub retries_taken: u32,
    /// The maximum number of retries. It is zero if the request body can be sent only once, such
    /// as an upload from a stream. If the SDK refreshes its access token after a 401 response,
    /// resending the request does not count as a retry.
    pub max_retries: u32,
}

/// A transport that sends HTTP requests for the SDK.
///
/// An implementation must follow the [rules for transports](super#what-a-transport-must-do).
///
/// ```
/// # use anthropic::transport::{http, AttemptOptions, Body, HttpClient, TransportError};
/// # struct Stack; impl Stack { async fn execute(&self, r: http::Request<Body>) -> std::io::Result<http::Response<Body>> { Ok(http::Response::new(r.into_body())) } }
/// struct MyTransport { stack: Stack }
///
/// impl HttpClient for MyTransport {
///     async fn send(
///         &self,
///         request: http::Request<Body>,
///         _options: AttemptOptions,
///     ) -> Result<http::Response<Body>, TransportError> {
///         self.stack.execute(request).await.map_err(TransportError::io)
///     }
/// }
/// ```
///
/// [`client_fn`] creates a transport from a closure, and [`SharedHttpClient`] wraps a transport of
/// any type.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not an HTTP transport",
    note = "implement `HttpClient` for it, or wrap a closure `|request, options| async {{ ... }}` with `transport::client_fn`",
    note = "`reqwest::Client` (version 0.13) implements `HttpClient` if the `reqwest-0_13` feature is enabled"
)]
pub trait HttpClient: Send + Sync + 'static {
    /// Sends `request` and returns once the response headers have arrived.
    ///
    /// The SDK follows redirects itself and sends each redirected request through this method,
    /// even if the request goes to another host. A transport that adds a credential must therefore
    /// add it only to requests for the host that the credential is meant for.
    ///
    /// # Errors
    ///
    /// Returns an error if no response arrived. A response with an error status, such as 500, is
    /// returned as `Ok`.
    fn send(
        &self,
        request: http::Request<Body>,
        options: AttemptOptions,
    ) -> impl Future<Output = Result<http::Response<Body>, TransportError>> + Send;
}

impl<T: HttpClient> HttpClient for Arc<T> {
    fn send(
        &self,
        request: http::Request<Body>,
        options: AttemptOptions,
    ) -> impl Future<Output = Result<http::Response<Body>, TransportError>> + Send {
        T::send(self, request, options)
    }
}

/// Creates an [`HttpClient`] from a closure or an `async fn`.
///
/// The response body can be anything that converts into a [`Body`]. Each request gets its own clone
/// of the closure, so the `async move` block that the closure returns can take ownership of the
/// captured values. To share state between requests, capture an [`Arc`].
///
/// ```
/// # use anthropic::transport::{client_fn, http, HttpClient, TransportError};
/// let echo_path = client_fn(|request, options| async move {
///     if options.retries_taken > 0 {
///         return Err(TransportError::other("this fake never fails, so is never retried"));
///     }
///     Ok(http::Response::new(format!("{{\"path\": \"{}\"}}", request.uri().path())))
/// });
/// # fn check(_: impl HttpClient) {} check(echo_path);
/// ```
pub fn client_fn<F, Fut, B>(f: F) -> ClientFn<F>
where
    F: FnOnce(http::Request<Body>, AttemptOptions) -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = Result<http::Response<B>, TransportError>> + Send,
    B: Into<Body>,
{
    ClientFn(f)
}

/// An [`HttpClient`] created by [`client_fn`].
#[derive(Clone, Copy)]
#[must_use = "a transport does nothing until it is passed to a client"]
pub struct ClientFn<F>(F);

impl<F, Fut, B> HttpClient for ClientFn<F>
where
    F: FnOnce(http::Request<Body>, AttemptOptions) -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = Result<http::Response<B>, TransportError>> + Send,
    B: Into<Body>,
{
    async fn send(
        &self,
        request: http::Request<Body>,
        options: AttemptOptions,
    ) -> Result<http::Response<Body>, TransportError> {
        Ok((self.0.clone())(request, options).await?.map(Into::into))
    }
}

impl<F> fmt::Debug for ClientFn<F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("ClientFn")
            .field(&std::any::type_name::<F>())
            .finish()
    }
}

/// The dyn-compatible version of [`HttpClient`], used in [`SharedHttpClient`].
trait DynHttpClient: Send + Sync + 'static {
    fn send_boxed(
        &self,
        request: http::Request<Body>,
        options: AttemptOptions,
    ) -> BoxFuture<'_, Result<http::Response<Body>, TransportError>>;
}

impl<T: HttpClient> DynHttpClient for T {
    fn send_boxed(
        &self,
        request: http::Request<Body>,
        options: AttemptOptions,
    ) -> BoxFuture<'_, Result<http::Response<Body>, TransportError>> {
        Box::pin(HttpClient::send(self, request, options))
    }
}

/// An [`HttpClient`] that wraps a transport of any type and is cheap to clone.
#[derive(Clone)]
pub struct SharedHttpClient {
    inner: Arc<dyn DynHttpClient>,
    type_name: &'static str,
}

impl SharedHttpClient {
    /// Wraps `client`, or returns it unchanged if it is already a `SharedHttpClient`.
    #[must_use]
    pub fn new<T: HttpClient>(client: T) -> Self {
        if let Some(shared) = (&client as &dyn std::any::Any).downcast_ref::<Self>() {
            return shared.clone();
        }
        Self {
            inner: Arc::new(client),
            type_name: std::any::type_name::<T>(),
        }
    }

    #[cfg(test)]
    pub(crate) fn ptr_eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner)
    }
}

impl HttpClient for SharedHttpClient {
    fn send(
        &self,
        request: http::Request<Body>,
        options: AttemptOptions,
    ) -> impl Future<Output = Result<http::Response<Body>, TransportError>> + Send {
        self.inner.send_boxed(request, options)
    }
}

impl fmt::Debug for SharedHttpClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SharedHttpClient({})", self.type_name)
    }
}

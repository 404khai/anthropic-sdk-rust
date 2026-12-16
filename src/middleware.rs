// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Custom code that runs around each request.
//!
//! A middleware receives the request and a [`Next`], which passes the request on to the remaining
//! middleware and then to the HTTP client. A middleware can inspect or modify the request and the
//! response, return a response without calling [`Next::run`], or send the request more than once.
//!
//! Create a middleware from a closure with [`from_fn`]:
//!
//! ```no_run
//! use std::time::Instant;
//!
//! use anthropic::{Client, middleware};
//!
//! # fn build() -> Result<(), anthropic::ConfigError> {
//! # #[cfg(feature = "reqwest")]
//! let client = Client::builder()
//!     .middleware(middleware::from_fn(|request, next| async move {
//!         let started = Instant::now();
//!         let response = next.run(request).await?;
//!         println!("{} after {:?}", response.status(), started.elapsed());
//!         Ok(response)
//!     }))
//!     .build()?;
//! # Ok(())
//! # }
//! ```
//!
//! To write a middleware as a type with its own state, implement [`Middleware`].
//!
//! # How middleware runs
//!
//! - A middleware runs once per attempt, so it sees every retry.
//! - The middleware that is added first is the outermost: it sees the request first and the
//!   response last.
//! - The request has all its headers, including the credential. The exception is a client for a
//!   cloud [platform](crate::platforms): the request is converted to the platform's format after
//!   it has passed through all middleware. Middleware therefore does not see what the conversion
//!   adds, such as a signature or, in most cases, the credential.
//! - If a middleware changes the URL, the credential is sent to the new URL.
//! - After a 401 response, the client replaces its access token as
//!   [`credentials`](crate::ClientBuilder::credentials) describes, even if a middleware moved or
//!   removed the token or changed the URL. It does not after a redirect to another origin. To send
//!   no token, remove its header with [`Call::remove_header`](crate::Call::remove_header).
//! - A token that a middleware moves to another header is sent along when a redirect leads to
//!   another origin. To prevent that, set [`max_redirects`](crate::Call::max_redirects) to 0.
//! - [`Next::run`] follows redirects and returns once the response headers have arrived, whatever
//!   the status. The client converts an error status into a [`CallError`] only after the outermost
//!   middleware has returned.
//! - The request's [`extensions`](http::Request::extensions) (typed values that are not sent)
//!   contain the attempt's [`AttemptOptions`] and the values set with
//!   [`Call::extension`](crate::Call::extension). A middleware can add values for inner middleware
//!   and the HTTP client to read. These values last only for the current attempt.
//! - The [attempt timeout](crate::Call::timeout) starts when the innermost middleware calls
//!   [`Next::run`], so time spent in middleware before that does not count. The timeout keeps
//!   running until the response body has been read, except for the successful response of a stream
//!   or a `raw` call (see below). Each request that the innermost middleware sends gets its own
//!   timeout.
//! - If a middleware returns a response of its own, or replaces the body of a response, the client
//!   applies a separate timeout to reading the new body. It has the same duration as the attempt
//!   timeout and starts when the outermost middleware returns. For streams and
//!   [`raw`](crate::Call::raw) calls, see the next item instead.
//! - If the call returns a stream or uses `raw`, and the response is successful, only the
//!   [read timeout](crate::Call::read_timeout) applies to the body. For such calls, the read
//!   timeout also applies to a response that a middleware builds from scratch. But if a middleware
//!   replaces only the body of the response from [`Next::run`], the read timeout limits only reads
//!   from the old body. The middleware must apply its own timeout to any other wait.
//! - The [total timeout](crate::Call::total_timeout) includes all the time spent in middleware.
//!
//! # Reading a response
//!
//! To read a response body, use [`Body::json`] or [`Body::buffer`]. They read the whole body and
//! store it, so the client and other middleware still receive it. To observe the events of a stream
//! as they pass, use [`inspect_events`]. To rewrite events, use
//! [`ServerSentEvents`](crate::streaming::ServerSentEvents).
//!
//! This middleware logs the body of each error response:
//!
//! ```
//! use anthropic::middleware;
//!
//! let log_errors = middleware::from_fn(|request, next| async move {
//!     let mut response = next.run(request).await?;
//!     let status = response.status();
//!     if !status.is_success()
//!         && let Ok(body) = response.body_mut().buffer().await
//!     {
//!         eprintln!("{status}: {}", String::from_utf8_lossy(body));
//!     }
//!     Ok(response)
//! });
//! ```
//!
//! # Modifying a request
//!
//! [`Body::json`] and [`Body::buffer`] also read a request's body. A `serde_json::Value` converts
//! into a new body with `.into()`, and the client updates `content-length` for you. This middleware
//! adds a field to a JSON body:
//!
//! ```
//! use anthropic::middleware;
//!
//! let tagged = middleware::from_fn(|mut request, next| async move {
//!     if request.uri().path().ends_with("/v1/widgets") {
//!         let mut body: serde_json::Value = request.body_mut().json().await?;
//!         body["owner"] = "user_123".into();
//!         *request.body_mut() = body.into();
//!     }
//!     next.run(request).await
//! });
//! ```
//!
//! # Errors
//!
//! To fail the call, return an error created with [`CallError::other`]. The caller receives that error.
//! To ask the client to retry the request, create the error with [`CallError::retryable`] instead. The
//! client retries only if it has retries left and the request body can be sent again.
//!
//! After a connection error or a timeout from [`Next::run`], the client retries the request as
//! usual, even if you wrap the error as the [`source`](std::error::Error::source) of your own
//! error.
//!
//! # Testing
//!
//! To test a middleware, add it to a client that uses `transport::mock::MockHttpClient` (Cargo
//! feature `test-util`). The mock records requests and returns the responses that you queue.
//!
//! [`AttemptOptions`]: crate::transport::AttemptOptions

use std::{
    any::{Any, type_name},
    fmt,
    sync::Arc,
};

use crate::{
    CallError,
    dispatch::Sender,
    transport::{Body, BoxFuture},
};

/// The request passed to a middleware.
pub type Request = http::Request<Body>;

/// The response returned by a middleware.
pub type Response = http::Response<Body>;

/// Code that runs around each request. The [module documentation](self) describes how middleware
/// runs.
///
/// ```
/// use std::sync::atomic::{AtomicU64, Ordering};
///
/// use anthropic::{
///     CallError,
///     middleware::{Middleware, Next, Request, Response},
/// };
///
/// #[derive(Default)]
/// struct Numbered(AtomicU64);
///
/// impl Middleware for Numbered {
///     async fn handle(&self, mut request: Request, next: Next) -> Result<Response, CallError> {
///         let number = self.0.fetch_add(1, Ordering::Relaxed);
///         request.headers_mut().insert("x-request-number", number.into());
///         next.run(request).await
///     }
/// }
/// ```
///
/// To use a closure instead of a type, wrap it with [`from_fn`]. To store middleware of different
/// types together, use [`SharedMiddleware`].
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a middleware",
    note = "wrap a closure `|request, next| async move {{ ... }}` with `middleware::from_fn`, or implement `Middleware`"
)]
pub trait Middleware: Send + Sync + 'static {
    /// Handles one attempt, usually by calling [`next.run(request)`](Next::run) and returning the
    /// response.
    ///
    /// # Errors
    ///
    /// Returns the error from [`Next::run`], or an error of your own. The
    /// [module documentation](crate::middleware#errors) shows how to create one.
    fn handle(
        &self,
        request: Request,
        next: Next,
    ) -> impl Future<Output = Result<Response, CallError>> + Send;
}

impl<M: Middleware> Middleware for Arc<M> {
    fn handle(
        &self,
        request: Request,
        next: Next,
    ) -> impl Future<Output = Result<Response, CallError>> + Send {
        M::handle(self, request, next)
    }
}

/// Creates a middleware from a closure or an `async fn`.
///
/// The closure is cloned for each attempt, and each clone is called once, so its `async move` block
/// can take ownership of the captured values. Each attempt gets its own copy of those values. To
/// share state between attempts, put it in an [`Arc`]:
///
/// ```
/// use std::sync::{
///     Arc,
///     atomic::{AtomicU32, Ordering},
/// };
///
/// use anthropic::middleware;
///
/// let attempts = Arc::new(AtomicU32::new(0));
/// let count = middleware::from_fn(move |request, next| async move {
///     attempts.fetch_add(1, Ordering::Relaxed);
///     next.run(request).await
/// });
/// ```
pub fn from_fn<F, Fut>(f: F) -> FromFn<F>
where
    F: FnOnce(Request, Next) -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = Result<Response, CallError>> + Send,
{
    FromFn(f)
}

/// A middleware created by [`from_fn`].
#[derive(Clone, Copy)]
#[must_use = "a middleware does nothing until it is added to a client or a call"]
pub struct FromFn<F>(F);

impl<F, Fut> Middleware for FromFn<F>
where
    F: FnOnce(Request, Next) -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = Result<Response, CallError>> + Send,
{
    fn handle(
        &self,
        request: Request,
        next: Next,
    ) -> impl Future<Output = Result<Response, CallError>> + Send {
        (self.0.clone())(request, next)
    }
}

impl<F> fmt::Debug for FromFn<F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("FromFn").field(&type_name::<F>()).finish()
    }
}

/// A wrapper that can contain any [`Middleware`] and is cheap to clone. Use it to store middleware
/// of different types in a list, or to choose a middleware at run time.
#[derive(Clone)]
pub struct SharedMiddleware {
    inner: Arc<dyn DynMiddleware>,
    type_name: &'static str,
}

impl SharedMiddleware {
    /// Wraps `middleware`, unless it is already a `SharedMiddleware`.
    #[must_use]
    pub fn new<M: Middleware>(middleware: M) -> Self {
        if let Some(shared) = (&middleware as &dyn Any).downcast_ref::<Self>() {
            return shared.clone();
        }
        Self {
            inner: Arc::new(middleware),
            type_name: type_name::<M>(),
        }
    }
}

impl Middleware for SharedMiddleware {
    fn handle(
        &self,
        request: Request,
        next: Next,
    ) -> impl Future<Output = Result<Response, CallError>> + Send {
        self.inner.handle_boxed(request, next)
    }
}

impl fmt::Debug for SharedMiddleware {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SharedMiddleware({})", self.type_name)
    }
}

/// The rest of the middleware chain: the inner middleware, then the HTTP client.
#[derive(Clone)]
pub struct Next {
    layers: Arc<[SharedMiddleware]>,
    at: usize,
    sender: Arc<Sender>,
}

impl Next {
    pub(crate) fn new(layers: Arc<[SharedMiddleware]>, sender: Arc<Sender>) -> Self {
        Self {
            layers,
            at: 0,
            sender,
        }
    }

    /// Ends the call's telemetry span without marking it as failed. Middleware inside the crate can
    /// call it before returning an error that a helper handles by sending a different request.
    #[allow(dead_code, reason = "only helpers use it")]
    pub(crate) fn cancel_span(&self) {
        self.sender.cancel_span();
    }

    /// Passes the request down the chain, follows redirects and returns the response, whatever its
    /// status.
    ///
    /// To send a request more than once, copy it with [`try_clone`] and call `run` for each copy.
    ///
    /// # Errors
    ///
    /// Fails if:
    ///
    /// - the URI of the request is not a valid absolute URL,
    /// - the cloud [platform](crate::platforms) does not support the request, or its credential
    ///   cannot be obtained,
    /// - the connection fails or the request times out,
    /// - the client does not allow a redirect, for example because
    ///   [`max_redirects`](crate::Call::max_redirects) is exceeded, or
    /// - an inner middleware returns an error.
    pub fn run(
        &self,
        request: Request,
    ) -> impl Future<Output = Result<Response, CallError>> + Send + use<> {
        let next = Self {
            at: self.at + 1,
            ..self.clone()
        };
        let layer = self.layers.get(self.at).cloned();
        async move {
            let sender = Arc::clone(&next.sender);
            let response = match layer {
                Some(layer) => layer.inner.handle_boxed(request, next).await?,
                None => sender.send(request).await?,
            };
            Ok(sender.limit_reads(response))
        }
    }
}

impl fmt::Debug for Next {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Next").finish_non_exhaustive()
    }
}

/// Copies `request`, so that it can be sent more than once.
///
/// Returns `None` if the body is a stream that can be read only once. A request that uploads a file
/// from disk can be copied, because the file can be read again.
///
/// ```
/// use anthropic::{StatusCode, middleware};
///
/// let once_more = middleware::from_fn(|request, next| async move {
///     let again = middleware::try_clone(&request);
///     let response = next.run(request).await?;
///     match again {
///         Some(again) if response.status() == StatusCode::TOO_EARLY => next.run(again).await,
///         _ => Ok(response),
///     }
/// });
/// ```
#[must_use]
pub fn try_clone(request: &Request) -> Option<Request> {
    let mut copy = Request::new(request.body().try_clone()?);
    *copy.method_mut() = request.method().clone();
    *copy.uri_mut() = request.uri().clone();
    *copy.version_mut() = request.version();
    *copy.headers_mut() = request.headers().clone();
    *copy.extensions_mut() = request.extensions().clone();
    Some(copy)
}

/// Wraps a streamed response so that `inspect` is called with each event as it is read.
///
/// `inspect` receives the events that an [`EventStream<E>`](crate::streaming::EventStream) would
/// yield. It is not called for an event that the stream would report as an error, such as one that
/// does not deserialize into `E`. A response that is not an event stream is returned unchanged.
///
/// To see events that do not deserialize too, use [`Unvalidated`](crate::Unvalidated) or
/// `serde_json::Value` as `E`.
///
/// ```
/// use anthropic::middleware;
///
/// let log_events = middleware::from_fn(|request, next| async move {
///     let response = next.run(request).await?;
///     Ok(middleware::inspect_events(response, |event: serde_json::Value| {
///         eprintln!("{}", event["type"]);
///     }))
/// });
/// ```
#[must_use]
pub fn inspect_events<E, F>(response: Response, inspect: F) -> Response
where
    E: serde::de::DeserializeOwned,
    F: FnMut(E) + Send + 'static,
{
    if is_event_stream(&response) {
        let limit = crate::streaming::MaxEventSize::of(response.extensions());
        response.map(|body| crate::streaming::inspect_events(body, limit, inspect))
    } else {
        response
    }
}

/// Returns `true` if `response` is a successful, uncompressed event stream.
#[must_use]
pub fn is_event_stream(response: &Response) -> bool {
    let headers = response.headers();
    response.status().is_success()
        && headers
            .get_all(http::header::CONTENT_ENCODING)
            .iter()
            .all(|coding| coding.as_bytes().eq_ignore_ascii_case(b"identity"))
        && crate::dispatch::header_str(headers, http::header::CONTENT_TYPE)
            .and_then(|value| value.split(';').next())
            .is_some_and(|media_type| media_type.trim().eq_ignore_ascii_case("text/event-stream"))
}

trait DynMiddleware: Send + Sync {
    fn handle_boxed(
        &self,
        request: Request,
        next: Next,
    ) -> BoxFuture<'_, Result<Response, CallError>>;
}

impl<M: Middleware> DynMiddleware for M {
    fn handle_boxed(
        &self,
        request: Request,
        next: Next,
    ) -> BoxFuture<'_, Result<Response, CallError>> {
        Box::pin(self.handle(request, next))
    }
}

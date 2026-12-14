// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The default transport, compiled with the `reqwest` feature.

use std::{
    io,
    pin::Pin,
    task::{Context, Poll, ready},
    time::Duration,
};

use bytes::Bytes;
use futures_util::{
    FutureExt,
    future::{AbortHandle, Abortable, Pending, abortable, pending},
};
use http_body::{Frame, SizeHint};
use tokio::runtime::Handle;

use super::{AttemptOptions, Body, BoxError, HttpClient, TransportError, defaults::Proxy};
use crate::ConfigError;

/// The default [`HttpClient`], built on [reqwest](https://docs.rs/reqwest).
///
/// It trusts the system's root certificates, uses the proxy from environment variables or the
/// system settings, decompresses gzip responses and pools connections. The Cargo features `rustls`,
/// `rustls-no-provider` and `native-tls` select the TLS library, and `http2` enables HTTP/2.
///
/// For other settings, such as a custom root certificate or a client certificate, enable the
/// `reqwest-0_13` feature and configure reqwest's builder:
///
/// ```no_run
/// use anthropic::{Client, transport::ReqwestClient};
///
/// # #[cfg(feature = "reqwest-0_13")]
/// # fn run() -> Result<(), anthropic::ConfigError> {
/// let http = ReqwestClient::configure(|builder| builder.no_proxy().pool_max_idle_per_host(8))?;
/// let client = Client::builder().http_client(http).build()?;
/// # let _ = client;
/// # Ok(())
/// # }
/// ```
///
/// With that feature, `reqwest::Client` also implements [`HttpClient`], so you can pass an existing
/// client. Without the feature, no reqwest type is part of the public API, so the reqwest version
/// is an implementation detail that can change.
#[derive(Clone, Debug)]
pub struct ReqwestClient {
    inner: reqwest::Client,
    /// Set if the value came from the client's `connect_timeout`.
    connect_timeout: Option<Duration>,
}

impl ReqwestClient {
    /// Creates a transport with the SDK's defaults.
    ///
    /// # Panics
    ///
    /// Panics if TLS or the system's DNS resolver cannot be initialized.
    /// [`try_new`](Self::try_new) returns the error instead.
    #[must_use]
    #[track_caller]
    pub fn new() -> Self {
        match Self::try_new() {
            Ok(client) => client,
            Err(error) => panic!("{error}"),
        }
    }

    /// Creates a transport with the SDK's defaults.
    ///
    /// # Errors
    ///
    /// Fails with [`ConfigError::Transport`] if TLS
    /// or the system's DNS resolver cannot be initialized.
    pub fn try_new() -> Result<Self, ConfigError> {
        check_crypto_provider()?;
        Self::with_defaults(|builder| builder)
    }

    /// Creates a transport with the SDK's defaults, changed by the closure `configure`.
    ///
    /// The closure receives a reqwest builder with the defaults applied. Redirects are disabled on
    /// the builder afterwards, because the SDK [follows redirects itself](super#redirects).
    ///
    /// Set credentials and the timeout on [`ClientBuilder`](crate::ClientBuilder), not on
    /// reqwest's builder. A credential in reqwest's `default_headers` is sent with every request,
    /// even one that the SDK redirects to another host. reqwest's `timeout` would cut off a long
    /// stream.
    ///
    /// # Errors
    ///
    /// Fails with [`ConfigError::Transport`] if
    /// reqwest rejects the settings or TLS cannot be initialized.
    ///
    /// # Panics
    ///
    /// Panics if reqwest finds no rustls `CryptoProvider`. This happens if `rustls-no-provider` is
    /// the only TLS feature, `CryptoProvider::install_default` was not called, and the closure
    /// does not pass a prebuilt configuration to `tls_backend_preconfigured`.
    #[cfg(feature = "reqwest-0_13")]
    pub fn configure(
        configure: impl FnOnce(reqwest::ClientBuilder) -> reqwest::ClientBuilder,
    ) -> Result<Self, ConfigError> {
        // No crypto provider check, because the closure may set a TLS configuration of its own.
        Self::with_defaults(configure)
    }

    /// Creates a transport from your own reqwest builder, without the SDK's defaults.
    ///
    /// The only change to the builder is that redirects are disabled.
    ///
    /// # Errors
    ///
    /// Fails or panics in the same cases as [`configure`](Self::configure).
    #[cfg(feature = "reqwest-0_13")]
    pub fn from_builder(builder: reqwest::ClientBuilder) -> Result<Self, ConfigError> {
        Self::build(builder)
    }

    /// Creates the transport that `ClientBuilder::build` uses when none is set.
    pub(crate) fn for_client(
        base_url: &str,
        connect_timeout: Duration,
        proxy: Option<&Proxy>,
    ) -> Result<Self, ConfigError> {
        if !HAS_TLS && base_url.starts_with("https:") {
            return Err(ConfigError::transport(
                "an https URL needs TLS; enable the crate's `rustls` or `native-tls` feature, or pass a `reqwest::Client` with TLS to `ClientBuilder::http_client` (this needs the `reqwest-0_13` feature)".into(),
            ));
        }
        check_crypto_provider()?;
        let builder = defaults(reqwest::Client::builder()).connect_timeout(connect_timeout);
        let client = Self::build(match proxy {
            Some(Proxy::Url(url)) => builder.proxy(parse_proxy(url)?),
            Some(Proxy::Disabled) => builder.no_proxy(),
            None => builder,
        })?;
        Ok(Self {
            // `Duration::MAX` stands for no limit.
            connect_timeout: Some(connect_timeout).filter(|limit| *limit < Duration::MAX),
            ..client
        })
    }

    pub(crate) fn with_defaults(
        configure: impl FnOnce(reqwest::ClientBuilder) -> reqwest::ClientBuilder,
    ) -> Result<Self, ConfigError> {
        Self::build(configure(defaults(reqwest::Client::builder())))
    }

    fn build(builder: reqwest::ClientBuilder) -> Result<Self, ConfigError> {
        let inner = builder
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|error| ConfigError::transport(error.into()))?;
        Ok(Self {
            inner,
            connect_timeout: None,
        })
    }
}

/// Returns an error if rustls has no crypto provider, in which case reqwest would panic.
#[cfg(all(
    feature = "rustls-no-provider",
    not(any(feature = "rustls", feature = "native-tls"))
))]
fn check_crypto_provider() -> Result<(), ConfigError> {
    match rustls::crypto::CryptoProvider::get_default() {
        Some(_) => Ok(()),
        None => Err(ConfigError::transport(
            "rustls has no crypto provider; call `CryptoProvider::install_default` first, or enable the crate's `rustls` feature".into(),
        )),
    }
}

#[cfg(not(all(
    feature = "rustls-no-provider",
    not(any(feature = "rustls", feature = "native-tls"))
)))]
#[expect(clippy::unnecessary_wraps, reason = "it can fail with other features")]
fn check_crypto_provider() -> Result<(), ConfigError> {
    Ok(())
}

const HAS_TLS: bool = cfg!(any(
    feature = "rustls",
    feature = "rustls-no-provider",
    feature = "native-tls"
));

fn defaults(builder: reqwest::ClientBuilder) -> reqwest::ClientBuilder {
    // Set explicitly, so that reqwest features enabled by another crate don't change the defaults.
    let builder = builder.no_brotli().no_deflate().no_zstd();
    #[cfg(feature = "native-tls")]
    let builder = builder.tls_backend_native();
    #[cfg(all(
        any(feature = "rustls", feature = "rustls-no-provider"),
        not(feature = "native-tls")
    ))]
    let builder = builder.tls_backend_rustls();
    #[cfg(not(feature = "http2"))]
    let builder = builder.http1_only();
    #[cfg(feature = "http2")]
    let builder = builder
        // The connection window is far larger than a stream's, so that a response that is not
        // being read does not block the others on the connection.
        .http2_initial_stream_window_size(4 << 20)
        .http2_initial_connection_window_size(1 << 30)
        .http2_keep_alive_interval(Duration::from_secs(30))
        .http2_keep_alive_timeout(Duration::from_secs(15));
    // reqwest's default of 30 seconds would abort an upload that the server reads slowly.
    #[cfg(any(target_os = "android", target_os = "fuchsia", target_os = "linux"))]
    let builder = builder.tcp_user_timeout(None);
    builder
        .connect_timeout(crate::Client::DEFAULT_CONNECT_TIMEOUT)
        // Keeps a connection that waits for a slow response alive through NATs, and detects a dead
        // peer within two minutes.
        .tcp_keepalive(Duration::from_secs(60))
        .tcp_keepalive_interval(Duration::from_secs(15))
        .tcp_keepalive_retries(3)
        // Load balancers often close an idle connection after 60 seconds.
        .pool_idle_timeout(Duration::from_secs(55))
}

fn parse_proxy(text: &str) -> Result<reqwest::Proxy, ConfigError> {
    const SCHEMES: [&str; 6] = ["http", "https", "socks4", "socks4a", "socks5", "socks5h"];
    // A proxy that cannot be used has to fail here, before any request.
    url::Url::parse(text)
        .ok()
        .filter(|url| url.has_host() && SCHEMES.contains(&url.scheme()))
        .filter(|url| url.as_str().parse::<http::Uri>().is_ok())
        .and_then(|url| reqwest::Proxy::all(url).ok())
        .ok_or_else(ConfigError::invalid_proxy)
}

impl Default for ReqwestClient {
    fn default() -> Self {
        Self::new()
    }
}

impl HttpClient for ReqwestClient {
    async fn send(
        &self,
        request: http::Request<Body>,
        _options: AttemptOptions,
    ) -> Result<http::Response<Body>, TransportError> {
        // Without TLS, reqwest would send an https request unencrypted if a proxy is set.
        if !HAS_TLS && request.uri().scheme() == Some(&http::uri::Scheme::HTTPS) {
            return Err(TransportError::connect(
                "an https URL needs TLS; enable the crate's `rustls` or `native-tls` feature, or pass a `reqwest::Client` with TLS to `ClientBuilder::http_client` (this needs the `reqwest-0_13` feature)",
            ));
        }
        let response = execute(&self.inner, request).await;
        response.map_err(|mut error| {
            error.connect_timeout = self.connect_timeout;
            error
        })
    }
}

/// Sends requests through an existing reqwest client, with its connection pool and settings.
///
/// Build the client with `redirect(reqwest::redirect::Policy::none())`. A call fails if reqwest
/// follows a redirect, because reqwest can forward headers that the [SDK removes](super#redirects).
#[cfg(feature = "reqwest-0_13")]
#[cfg_attr(docsrs, doc(cfg(feature = "reqwest-0_13")))]
impl HttpClient for reqwest::Client {
    async fn send(
        &self,
        request: http::Request<Body>,
        _options: AttemptOptions,
    ) -> Result<http::Response<Body>, TransportError> {
        execute(self, request).await
    }
}

async fn execute(
    client: &reqwest::Client,
    request: http::Request<Body>,
) -> Result<http::Response<Body>, TransportError> {
    let (aborted, abort) = abortable(pending());
    let abort = AbortOnDrop(abort);
    let request = request.map(|body| match body.try_into_bytes() {
        Ok(bytes) if bytes.len() <= MAX_FRAME_BYTES => reqwest::Body::from(bytes),
        body => reqwest::Body::wrap(AbortableBody {
            body: body.map_or_else(|streaming| streaming, Body::from),
            rest: Bytes::new(),
            aborted,
        }),
    });
    let request = reqwest::Request::try_from(request).map_err(classify)?;
    let url = request.url().clone();
    let is_head = request.method() == http::Method::HEAD;
    let response = InRuntime::new(client.execute(request))
        .await
        .map_err(classify)?;
    if *response.url() != url {
        return Err(TransportError::other(crate::CallError::other(
            "the reqwest client followed a redirect; build it with `redirect(Policy::none())`",
        )));
    }
    let has_body = !is_head && !matches!(response.status().as_u16(), 204 | 304);
    Ok(http::Response::from(response).map(|body| {
        Body::new(ResponseBody {
            body,
            has_body,
            _abort: abort,
        })
    }))
}

/// A future that re-enters its original tokio runtime when it is dropped outside a runtime.
/// Dropping the future can return a connection to its pool, which needs a runtime.
struct InRuntime<F> {
    request: Option<Pin<Box<F>>>,
    runtime: Option<Handle>,
}

impl<F> InRuntime<F> {
    fn new(request: F) -> Self {
        Self {
            request: Some(Box::pin(request)),
            runtime: Handle::try_current().ok(),
        }
    }
}

impl<F: Future> Future for InRuntime<F> {
    type Output = F::Output;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<F::Output> {
        let request = self.request.as_mut().expect("taken only on drop");
        request.poll_unpin(cx)
    }
}

impl<F> Drop for InRuntime<F> {
    fn drop(&mut self) {
        let is_outside = Handle::try_current().is_err_and(|error| error.is_missing_context());
        let runtime = self.runtime.as_ref().filter(|_| is_outside);
        let _entered = runtime.map(Handle::enter);
        self.request = None;
    }
}

/// A response body that fails if it ends before its declared length. An HTTP/2 stream can end
/// early without an error.
struct ResponseBody {
    body: reqwest::Body,
    has_body: bool,
    _abort: AbortOnDrop,
}

impl http_body::Body for ResponseBody {
    type Data = Bytes;
    type Error = TransportError;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, TransportError>>> {
        let frame = ready!(Pin::new(&mut self.body).poll_frame(cx));
        if frame.is_none() && self.has_body && self.body.size_hint().lower() > 0 {
            let error = io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "the body is shorter than its content-length",
            );
            return Poll::Ready(Some(Err(TransportError::io(error))));
        }
        Poll::Ready(frame.map(|frame| frame.map_err(classify)))
    }

    fn is_end_stream(&self) -> bool {
        self.body.is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        // On HTTP/2, the hint is the stated length even if no body follows.
        if !self.has_body {
            return SizeHint::default();
        }
        self.body.size_hint()
    }
}

/// The largest frame of a request body. A frame that the connection has accepted is written in
/// full, so small frames let an aborted upload stop sooner.
const MAX_FRAME_BYTES: usize = 256 * 1024;

/// A request body that fails once either the request's future or the response is dropped.
struct AbortableBody {
    body: Body,
    rest: Bytes,
    aborted: Abortable<Pending<()>>,
}

impl http_body::Body for AbortableBody {
    type Data = Bytes;
    type Error = BoxError;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, BoxError>>> {
        if let Poll::Ready(Err(aborted)) = self.aborted.poll_unpin(cx) {
            return Poll::Ready(Some(Err(aborted.into())));
        }
        if self.rest.is_empty() {
            match ready!(Pin::new(&mut self.body).poll_frame(cx)?).map(Frame::into_data) {
                Some(Ok(data)) => self.rest = data,
                Some(Err(trailers)) => return Poll::Ready(Some(Ok(trailers))),
                None => return Poll::Ready(None),
            }
        }
        let length = self.rest.len().min(MAX_FRAME_BYTES);
        Poll::Ready(Some(Ok(Frame::data(self.rest.split_to(length)))))
    }

    fn is_end_stream(&self) -> bool {
        self.rest.is_empty() && self.body.is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        let (mut hint, rest) = (self.body.size_hint(), self.rest.len() as u64);
        if let Some(upper) = hint.upper() {
            hint.set_upper(upper + rest);
        }
        hint.set_lower(hint.lower() + rest);
        hint
    }
}

struct AbortOnDrop(AbortHandle);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Converts a reqwest error. Its message includes the URL, so the parts of the URL that can contain
/// a secret are removed.
fn classify(mut error: reqwest::Error) -> TransportError {
    if let Some(url) = error.url_mut() {
        url.set_query(None);
        url.set_fragment(None);
        let _ = url.set_username("");
        let _ = url.set_password(None);
    }
    if error.is_timeout() && error.is_connect() {
        TransportError::connect_timeout(error)
    } else if error.is_timeout() {
        TransportError::timeout(error)
    } else if error.is_connect() {
        TransportError::connect(error)
    } else if error.is_builder() {
        TransportError::other(error)
    } else {
        TransportError::io(error)
    }
}

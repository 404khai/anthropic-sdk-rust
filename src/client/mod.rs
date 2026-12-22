// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

// Declared in the order in which rustdoc should list the methods that these modules define.
mod env;
// The client options and their docs come from the code generator's config, and can trip these
// lints.
#[allow(
    clippy::doc_lazy_continuation,
    clippy::doc_overindented_list_items,
    clippy::fn_params_excessive_bools,
    clippy::needless_update,
    clippy::struct_excessive_bools,
    clippy::struct_field_names,
    clippy::too_many_arguments,
    clippy::unused_self
)]
mod options;
#[allow(clippy::doc_lazy_continuation, clippy::doc_overindented_list_items)] // docs from the spec
mod resources;

mod build;
mod builder;
mod debug;
mod headers;
mod platform;
mod requests;
mod rivals;
#[cfg(test)]
mod tests;
mod tokens;

use std::{sync::Arc, time::Duration};

#[allow(unused_imports, reason = "only optional hosts use them")]
pub(crate) use self::env::{env_var, non_blank};
use self::options::Keys;
#[allow(unused_imports, reason = "only the platform features use it")]
pub(crate) use self::platform::Sealed;
pub use self::platform::{ClaudeApi, Platform};
pub(crate) use self::tokens::{HostSettings, TokenSettings, Tokens};
use crate::{
    call::RequestOptions,
    dispatch::{DefaultHeaders, query_without},
    error::InvalidHeader,
    middleware::SharedMiddleware,
    transport::{SharedAsyncSleep, SharedHttpClient, defaults::Proxy},
};

/// A client for the Anthropic API.
///
/// ```no_run
/// # #[cfg(feature = "reqwest")]
/// # fn run() -> anthropic::Result<()> {
/// let client = anthropic::Client::from_env()?;
/// # Ok(())
/// # }
/// ```
///
/// Create a client with [`Client::new`], [`Client::from_env`] or [`Client::builder`], then call the
/// API through the methods of its [resources](crate::resources). A client is cheap to clone, and
/// clones share a connection pool, so create one client and reuse it. To call an endpoint that this
/// SDK has no method for, send a custom request with [`Client::get`], [`Client::post`] or a similar
/// method.
///
/// A pooled connection belongs to the async runtime that opened it. If that runtime is idle, such
/// as a single-threaded one after `block_on` has returned, a call from another runtime can hang, so
/// build a client for each.
///
/// The [`transport`](crate::transport) module describes how to configure or replace the HTTP client
/// and the timer used for timeouts and retry delays, and how redirects are followed.
#[derive(Clone)]
pub struct Client {
    pub(crate) inner: Arc<ClientInner>,
}

#[derive(Clone)]
pub(crate) struct ClientInner {
    pub(crate) http: SharedHttpClient,
    pub(crate) sleep: SharedAsyncSleep,
    pub(crate) default_headers: DefaultHeaders,
    pub(crate) base_url: String,
    /// The query of the base URL as written, which is sent with every request to the base URL's
    /// origin.
    pub(crate) base_query: String,
    /// Whether the base URL was set in code or read by `from_env`.
    base_url_set: bool,
    /// Whether the default base URL is used: none came from the builder, the environment, the
    /// platform or a credential that was loaded together with a base URL.
    base_url_default: bool,
    pub(crate) keys: Keys,
    pub(crate) tokens: Tokens,
    pub(crate) config: Config,
    proxy: Option<Proxy>,
    pub(crate) tracer: crate::telemetry::Tracer,
    pub(crate) warned: Arc<crate::telemetry::Warned>,
}

/// The settings that the builder passes to the client unchanged.
#[derive(Clone, Default)]
#[allow(clippy::struct_excessive_bools, reason = "independent settings")]
pub(crate) struct Config {
    pub(crate) auth_omitted: bool,
    /// Default headers. A value of `None` removes a header that the SDK would otherwise send.
    pub(crate) extra_headers: Vec<(String, Option<String>)>,
    pub(crate) extra_query: Vec<(String, String)>,
    /// The options that every call starts with.
    pub(crate) options: RequestOptions,
    pub(crate) middleware: Arc<[SharedMiddleware]>,
    pub(crate) connect_timeout: Option<Duration>,
    pub(crate) initial_retry_delay: Option<Duration>,
    pub(crate) max_retry_delay: Option<Duration>,
    pub(crate) max_event_bytes: Option<usize>,
    pub(crate) max_response_bytes: Option<usize>,
    /// Whether the HTTP client is the default one.
    pub(crate) http_is_default: bool,
    pub(crate) allow_browser: bool,
    /// Whether to keep bodies and response headers out of logs, spans and the text of errors, since
    /// they can hold credentials.
    pub(crate) hides_bodies: bool,
}

impl Config {
    /// The timeout of an attempt. `Duration::MAX` means no limit.
    pub(crate) fn timeout(&self) -> Duration {
        self.options.timeout.unwrap_or(Client::DEFAULT_TIMEOUT)
    }

    pub(crate) fn connect_timeout(&self) -> Duration {
        self.connect_timeout
            .unwrap_or(Client::DEFAULT_CONNECT_TIMEOUT)
    }

    /// Returns the options that a new call starts with. Headers added with `append_header` are not
    /// included, because they are applied later, together with the client's default headers.
    pub(crate) fn call_options(&self) -> RequestOptions {
        RequestOptions {
            appended: Vec::new(),
            ..self.options.clone()
        }
    }

    /// Returns the default headers, including the values added with `append_header`.
    fn default_headers(&self) -> Vec<(String, Option<String>)> {
        let appended = self.options.appended.iter().cloned();
        let appended = appended.map(|(name, value)| (name, Some(value)));
        self.extra_headers.iter().cloned().chain(appended).collect()
    }

    /// Sets a default header, or removes it if `value` is `None`.
    fn set_header(&mut self, name: String, value: Option<String>) {
        if value.is_none() || !crate::dispatch::is_additive_header(&name) {
            let is_other = |other: &String| !other.eq_ignore_ascii_case(&name);
            self.extra_headers.retain(|(other, _)| is_other(other));
            self.options.appended.retain(|(other, _)| is_other(other));
        }
        self.extra_headers.push((name, value));
    }

    /// Adds a default query parameter, or removes all those named `name` if `value` is `None`.
    fn set_query(&mut self, name: String, value: Option<String>) {
        if let Some(value) = value {
            self.extra_query.push((name, value));
        } else {
            self.extra_query.retain(|(other, _)| *other != name);
        }
    }
}

impl Client {
    /// The default base URL for the API.
    pub const DEFAULT_BASE_URL: &str = "https://api.anthropic.com";

    /// The API version that is sent in the `anthropic-version` header.
    pub const API_VERSION: &str = "2026-10-21";

    /// The default timeout of each attempt to send a request (10 minutes).
    pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(600);

    /// The default maximum number of retries.
    pub const DEFAULT_MAX_RETRIES: u32 = 2;

    /// The default delay before the first retry (0.5s).
    pub const DEFAULT_INITIAL_RETRY_DELAY: Duration = Duration::from_millis(500);

    /// The default maximum delay before a retry (8s).
    pub const DEFAULT_MAX_RETRY_DELAY: Duration = Duration::from_secs(8);

    /// The default maximum number of redirects.
    pub const DEFAULT_MAX_REDIRECTS: u32 = 10;

    /// The default connect timeout (5 seconds).
    pub const DEFAULT_CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

    /// The default maximum size of a streamed event, or of a line of a JSON Lines response
    /// (64 MiB).
    pub const DEFAULT_MAX_EVENT_BYTES: usize = 64 * 1024 * 1024;

    /// Returns the normalized base URL, without a query or a trailing slash.
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.inner.base_url
    }

    /// Returns the timeout of each attempt, or `None` if the timeout is disabled. See
    /// [`ClientBuilder::timeout`].
    #[must_use]
    pub fn timeout(&self) -> Option<Duration> {
        let timeout = self.inner.config.timeout();
        (timeout < Duration::MAX).then_some(timeout)
    }

    /// Returns the maximum number of retries. See [`ClientBuilder::max_retries`].
    #[must_use]
    pub fn max_retries(&self) -> u32 {
        let options = &self.inner.config.options;
        options.max_retries.unwrap_or(Self::DEFAULT_MAX_RETRIES)
    }

    /// Returns the OpenTelemetry settings. To build a client with a changed setting, clone the
    /// settings, change them and pass them to [`ClientBuilder::open_telemetry`].
    #[cfg(feature = "opentelemetry-0_33")]
    #[must_use]
    pub fn open_telemetry(&self) -> &crate::telemetry::OpenTelemetry {
        self.inner.tracer.options()
    }

    /// Returns the HTTP client. Pass it to [`ClientBuilder::http_client`] to build another client
    /// that shares its connection pool.
    #[must_use]
    pub fn http_client(&self) -> SharedHttpClient {
        self.inner.http.clone()
    }

    /// Returns the timer that the client uses for timeouts and retry delays. See
    /// [`ClientBuilder::async_sleep`].
    #[must_use]
    pub fn async_sleep(&self) -> SharedAsyncSleep {
        self.inner.sleep.clone()
    }

    /// Returns a builder with this client's settings, HTTP client and timer.
    ///
    /// If this client uses the default HTTP client and you change the proxy or the connect timeout
    /// on the builder, the new client gets its own HTTP client and connection pool.
    ///
    /// # Credentials
    ///
    /// The builder keeps this client's credential. If you set a new base URL but no new
    /// credential, this client's credential is sent to the new base URL.
    ///
    /// If this client gets access tokens from a source passed to [`ClientBuilder::credentials`] and
    /// the base URL changes, the new client does not reuse the cached token. It asks the source for
    /// a new one.
    ///
    /// A credential set on the builder replaces this client's credential, even if the old
    /// credential was in a default header (`authorization`, `api-key` or `x-api-key`).
    /// Other default headers are kept, even if they contain secrets. To drop one, call
    /// [`remove_default_header`](ClientBuilder::remove_default_header).
    ///
    /// If this client uses a cloud [platform](crate::platforms), the builder that this method
    /// returns cannot replace the credential: `build` fails if a key or token is set on it. Use
    /// `to_builder` of the platform's own client instead.
    ///
    /// A [credential](crate::credentials) can be loaded together with a base URL, for example from
    /// a saved configuration. If this client got its base URL that way and you set another
    /// credential, the new client does not keep that base URL. It uses the base URL that you set,
    /// or else the base URL that is loaded with the new credential, or else the default.
    pub fn to_builder(&self) -> ClientBuilder {
        self.builder_for(ClaudeApi)
    }

    pub(crate) fn base_url_with_query(&self) -> String {
        format!("{}?{}", self.inner.base_url, self.inner.base_query)
    }

    pub(crate) fn builder_for<P>(&self, platform: P) -> Builder<P> {
        let inner = &*self.inner;
        let base_url = || self.base_url_with_query();
        let mut config = inner.config.clone();
        let inherited_query = std::mem::take(&mut config.extra_query);
        let invalid_header = config.options.invalid_header.take();
        let mut keys = inner.keys.clone();
        let found_keys = keys.take_credentials();
        Builder {
            base_url: inner.base_url_set.then(base_url),
            keys,
            found_keys,
            copied_headers: config.default_headers(),
            tokens: TokenSettings::copied(inner, (!inner.base_url_default).then(base_url)),
            config,
            invalid_header,
            inherited_query,
            #[cfg(feature = "opentelemetry-0_33")]
            open_telemetry: inner.tracer.options().clone(),
            http_client: Some(inner.http.clone()),
            inherited_proxy: inner.proxy.clone(),
            sleep: Some(inner.sleep.clone()),
            ..Builder::for_platform(platform)
        }
    }

    /// Returns a copy of this client that applies `options` to every call.
    ///
    /// A call can still override these options. The headers and query parameters in `options`
    /// become defaults, as with [`ClientBuilder::default_header`] and
    /// [`ClientBuilder::default_query`]. The copy shares this client's connection pool.
    ///
    /// Headers that a cloud [platform](crate::platforms) sets take precedence over headers in
    /// `options`.
    ///
    /// If this client uses [access tokens](ClientBuilder::credentials), the copy shares its cached
    /// token, and the requests that fetch a new token do not use `options`.
    ///
    /// ```no_run
    /// # fn run(client: anthropic::Client) {
    /// use std::time::Duration;
    ///
    /// use anthropic::RequestOptions;
    ///
    /// let quick = client.with_options(RequestOptions::new().timeout(Duration::from_secs(5)));
    /// # }
    /// ```
    #[must_use]
    pub fn with_options(&self, options: impl Into<RequestOptions>) -> Self {
        let mut inner = ClientInner::clone(&self.inner);
        inner.tokens.keep_token_client(&self.inner);
        let mut options = options.into();
        let config = &mut inner.config;
        let headers = std::mem::take(&mut options.headers);
        for (name, value) in headers {
            config.set_header(name, value);
        }
        let query = std::mem::take(&mut options.query);
        let is_given = |name: &str| query.iter().any(|(given, _)| given == name);
        config.extra_query.retain(|(name, _)| !is_given(name));
        inner.base_query = query_without(&inner.base_query, |name, _| is_given(name));
        for (name, value) in query {
            config.set_query(name, value);
        }
        let middleware = std::mem::take(&mut options.middleware);
        if !middleware.is_empty() {
            config.middleware = config
                .middleware
                .iter()
                .cloned()
                .chain(middleware)
                .collect();
        }
        config.options = std::mem::take(&mut config.options).then(options);
        Self {
            inner: Arc::new(inner),
        }
    }
}

/// A builder for [`Client`].
///
/// ```no_run
/// # #[cfg(feature = "reqwest")]
/// # fn run() -> anthropic::Result<()> {
/// use std::time::Duration;
///
/// use anthropic::ClientBuilder;
///
/// let client = ClientBuilder::from_env()
///     .timeout(Duration::from_secs(60))
///     .max_retries(5)
///     .build()?;
/// # Ok(())
/// # }
/// ```
///
/// The methods that all [platforms](crate::platforms) share are defined on [`Builder`]. They
/// include [`timeout`](Builder::timeout), [`max_retries`](Builder::max_retries),
/// [`base_url`](Builder::base_url) and [`build`](Builder::build).
pub type ClientBuilder = Builder<ClaudeApi>;

/// The generic builder behind [`ClientBuilder`] and the `ClientBuilder` of each
/// [platform](crate::platforms).
///
/// This page lists the methods of every platform. To see only the methods that apply to one
/// platform, open the page of its `ClientBuilder`. You need to name this type only in code that is
/// generic over [`Platform`].
#[derive(Clone)]
#[must_use]
pub struct Builder<P> {
    pub(crate) platform: P,
    base_url: Option<String>,
    base_url_from_env: bool,
    /// The values of the options in `Keys`. Credentials that exclude each other are stored here
    /// only if they were set in code.
    keys: Keys,
    /// The credentials that `from_env` read or `to_builder` copied, used if none is set in code.
    found_keys: Keys,
    /// The default headers that `to_builder` copied from the client.
    copied_headers: Vec<(String, Option<String>)>,
    /// The default headers that came from the environment.
    headers_from_env: Vec<(String, Option<String>)>,
    pub(crate) tokens: TokenSettings,
    pub(crate) config: Config,
    invalid_header: Option<InvalidHeader>,
    inherited_query: Vec<(String, String)>,
    #[cfg(feature = "opentelemetry-0_33")]
    open_telemetry: crate::telemetry::OpenTelemetry,
    http_client: Option<SharedHttpClient>,
    proxy: Option<Proxy>,
    inherited_proxy: Option<Proxy>,
    sleep: Option<SharedAsyncSleep>,
}

impl Default for ClientBuilder {
    fn default() -> Self {
        Self::for_platform(ClaudeApi)
    }
}

impl<P> Builder<P> {
    pub(crate) fn for_platform(platform: P) -> Self {
        Self {
            platform,
            base_url: None,
            base_url_from_env: false,
            keys: Keys::default(),
            found_keys: Keys::default(),
            copied_headers: Vec::new(),
            headers_from_env: Vec::new(),
            tokens: TokenSettings::default(),
            config: Config::default(),
            invalid_header: None,
            inherited_query: Vec::new(),
            #[cfg(feature = "opentelemetry-0_33")]
            open_telemetry: crate::telemetry::OpenTelemetry::default(),
            http_client: None,
            proxy: None,
            inherited_proxy: None,
            sleep: None,
        }
    }
}

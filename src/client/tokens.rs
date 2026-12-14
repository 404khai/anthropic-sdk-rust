// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{fmt, sync::Arc};

use super::{Builder, Client, ClientBuilder, ClientInner, Config, Platform, debug::redacted};
use crate::{
    call::RequestOptions,
    credentials::{Credentials, Lookup, ResolvedCredentials, TokenCache},
    dispatch::{is_loopback, split_off_query, validate_header},
    error::ConfigError,
    host::{BuildContext, Host, PlatformConfig},
    transport::{
        SharedHttpClient,
        defaults::{self, Proxy},
    },
};

/// A client's source of access tokens, and the cloud platform that the client sends requests to.
#[derive(Clone, Default)]
pub(crate) struct Tokens {
    pub(crate) credentials: Option<Arc<TokenCache>>,
    /// The cloud platform, if any. It decides which credential is sent.
    pub(crate) host: Option<Arc<Host>>,
    /// The client at the start of a chain of `with_options` calls. It fetches the tokens for every
    /// client in the chain.
    token_client: Option<Arc<ClientInner>>,
}

impl Tokens {
    pub(super) fn base_url(&self) -> Option<String> {
        self.host.as_ref().map(|host| host.base_url.clone())
    }

    /// Returns the platform's API key, if it was set with `Host::key`.
    pub(super) fn key(&self) -> Option<&str> {
        self.host.as_ref()?.key.as_deref()
    }

    pub(super) fn product(&self) -> Option<&'static str> {
        self.host.as_ref().map(|host| host.product)
    }

    /// Returns the platform's name and its attributes for telemetry.
    pub(super) fn platform(&self) -> Option<(&'static str, &http::Extensions)> {
        let host = self.host.as_ref()?;
        Some((host.name, &host.extensions))
    }

    pub(super) fn keep_token_client(&mut self, client: &Arc<ClientInner>) {
        self.token_client.get_or_insert_with(|| Arc::clone(client));
    }

    pub(super) fn for_base_url(self, base_url: &str) -> Self {
        let credentials = self.credentials;
        Self {
            credentials: credentials.map(|credentials| credentials.for_base_url(base_url)),
            ..self
        }
    }

    pub(super) fn fmt_fields(&self, debug: &mut fmt::DebugStruct<'_, '_>) {
        let platform = self.host.as_ref().map(|host| &host.settings);
        debug
            .field("credentials", &redacted(self.credentials.as_ref()))
            .field("platform", &platform);
    }
}

pub(crate) type HostSettings = Arc<dyn PlatformConfig>;

/// The builder's credential and platform settings.
#[derive(Clone, Default)]
pub(crate) struct TokenSettings {
    /// Whether the base URL was set on this builder, not read from the environment or copied by
    /// `to_builder`.
    base_url_in_code: bool,
    /// The base URL of the client that `to_builder` copied. It is used only if neither a base URL
    /// nor a credential is set in code.
    inherited_base_url: Option<String>,
    pub(super) credentials: Option<Arc<TokenCache>>,
    /// The token source of the client that `to_builder` copied, used only if no credential is set
    /// in code.
    pub(super) inherited_credentials: Option<Arc<TokenCache>>,
    /// Credentials set in code that are resolved when the client is built.
    pub(super) lookups: Vec<Lookup>,
    /// The credential lookup that `from_env` adds, used if no other credential is set.
    pub(crate) lookup_from_env: Option<Lookup>,
    pub(super) host: Option<HostSettings>,
    /// Whether a platform-specific credential, such as AWS keys, was set on this builder.
    host_credential_in_code: bool,
    /// Whether a setter dropped the credentials that were read or copied, to replace them.
    found_dropped: bool,
}

impl TokenSettings {
    pub(super) fn copied(inner: &ClientInner, base_url: Option<String>) -> Self {
        let host = inner.tokens.host.as_ref();
        Self {
            inherited_base_url: base_url,
            inherited_credentials: inner.tokens.credentials.clone(),
            host: host.map(|host| Arc::clone(&host.settings)),
            ..Self::default()
        }
    }

    pub(super) fn read_env(&mut self) {
        self.base_url_in_code = false;
        self.lookup_from_env = crate::credentials::ambient::lookup();
    }

    pub(super) fn base_url_set(&mut self) {
        self.base_url_in_code = true;
    }

    pub(super) fn inherited_base_url(&self) -> Option<&str> {
        self.inherited_base_url.as_deref()
    }

    /// Removes the query from the inherited base URL and returns it.
    pub(super) fn take_inherited_query(&mut self) -> Option<String> {
        self.inherited_base_url.as_mut().map(split_off_query)
    }

    pub(super) fn setters(&self) -> impl Iterator<Item = &'static str> {
        let credentials = self.credentials.as_ref().map(|_| "credentials");
        let lookups = self.lookups.iter().map(|lookup| lookup.setter);
        credentials.into_iter().chain(lookups)
    }

    pub(super) fn take_found(&mut self) -> bool {
        if self.inherited_credentials.is_none() {
            return false;
        }
        self.credentials = self.inherited_credentials.take();
        true
    }

    pub(super) fn drop_found(&mut self) {
        self.inherited_credentials = None;
        self.lookup_from_env = None;
        self.found_dropped = true;
    }

    pub(super) fn drop_all(&mut self) {
        self.drop_found();
        self.found_dropped = false;
        self.credentials = None;
        self.lookups.clear();
    }

    pub(super) fn fmt_fields(
        &self,
        platform: Option<HostSettings>,
        debug: &mut fmt::DebugStruct<'_, '_>,
    ) {
        let credentials = self
            .credentials
            .as_ref()
            .or(self.inherited_credentials.as_ref());
        let lookup = self.lookups.last().or(self.lookup_from_env.as_ref());
        debug
            .field("credentials", &redacted(credentials))
            .field("lookup", &lookup.map(|lookup| lookup.setter))
            .field("platform", &platform.or(self.host.clone()));
    }
}

impl ClientBuilder {
    /// Sets a source of access tokens, which are sent as `authorization: Bearer …`.
    ///
    /// Use it instead of [`api_key`](Self::api_key) or [`auth_token`](Self::auth_token)
    /// if your own code obtains tokens that expire. Pass an async function without arguments,
    /// a [`TokenFile`](crate::credentials::TokenFile), or any other type that implements
    /// [`Credentials`]:
    ///
    /// ```no_run
    /// # use anthropic::{Client, credentials::AccessToken};
    /// # use std::time::Duration;
    /// async fn company_token() -> Result<AccessToken, std::io::Error> {
    ///     let (token, lifetime) = sign_in().await?;
    ///     Ok(AccessToken::new(token).expires_in(lifetime))
    /// }
    /// # async fn sign_in() -> Result<(String, Duration), std::io::Error> { unimplemented!() }
    ///
    /// # fn build() -> Result<(), anthropic::ConfigError> {
    /// # #[cfg(feature = "reqwest")]
    /// let client = Client::builder().credentials(company_token).build()?;
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// The client fetches a token when a request first needs one, and starts refreshing it two
    /// minutes before it expires. Requests keep using the current token until 30 seconds before it
    /// expires, and then wait for the refresh. Requests share one fetch and its token, unless the
    /// token is [for one request](crate::credentials::AccessToken). After a 401 response,
    /// the client fetches a new token and resends the request once, regardless of
    /// [`max_retries`](Self::max_retries). If the request cannot safely be sent again, for example
    /// because its body is a stream, the call fails with the 401 error, and the next request uses a
    /// new token.
    ///
    /// Clones of the client and clients made with [`Client::with_options`] share the token. A
    /// client made with [`Client::to_builder`] shares it too, unless the base URL was changed.
    /// If the token depends on a default header or query parameter that you change after
    /// `to_builder`, such as a tenant's id, call this method again on that builder.
    ///
    /// No token is added to a request that sets
    /// `authorization`, `api-key` or `x-api-key`
    /// with a default header or with [`Call::header`](crate::Call::header).
    ///
    /// A call that has to wait for a token fails with
    /// [`RequestError::Credentials`](crate::error::RequestError::Credentials) if the source
    /// returns an error, returns an empty token, or does not return within two minutes or the
    /// per-attempt [`timeout`](Self::timeout), whichever is shorter. This also applies when a token
    /// is fetched after a 401 response. If a refresh fails while the current token is still in use,
    /// the client logs a warning and keeps using that token.
    ///
    /// If you also set [`api_key`](Self::api_key) or [`auth_token`](Self::auth_token),
    /// [`build`](Self::build) fails with
    /// [`ConfigError::ConflictingCredentials`].
    /// A source set here replaces any credential from the environment.
    pub fn credentials(mut self, credentials: impl Credentials) -> Self {
        self.tokens.credentials = Some(TokenCache::new(credentials));
        self.config.auth_omitted = false;

        self
    }

    /// Sets a function that returns the key to send, instead of a fixed
    /// [`api_key`](Self::api_key). The function is called before every request, so that
    /// the key can be rotated while the program runs.
    ///
    /// ```
    /// # use anthropic::Client;
    /// async fn current_key() -> Result<String, std::io::Error> {
    ///     // Read it from your secret store.
    ///     # unimplemented!()
    /// }
    ///
    /// let builder = Client::builder().api_key_provider(current_key);
    /// ```
    ///
    /// The argument can be an async function without arguments that returns `Result<String, E>`, or
    /// any other type that implements [`Credentials`]. In that case, the token that it returns is
    /// sent as the key.
    ///
    /// Errors are reported in the same way as for [`credentials`](Self::credentials). Unlike that
    /// method, this one does not cache the key or resend a request after a 401 response.
    pub fn api_key_provider(self, key: impl Credentials) -> Self {
        self.set_api_key_provider(key)
    }
}

impl<P: Platform> Builder<P> {
    pub(crate) fn set_api_key_provider(self, key: impl Credentials) -> Self {
        let keys = TokenCache::for_keys(key);
        self.look_up("api_key_provider", move |_| {
            Ok(Some(ResolvedCredentials {
                credentials: Arc::clone(&keys),
                base_url: None,
            }))
        })
    }

    /// Sets credentials that are resolved when the client is built.
    pub(crate) fn look_up(
        mut self,
        setter: &'static str,
        find: impl Fn(Option<&str>) -> Result<Option<ResolvedCredentials>, ConfigError>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.tokens.lookups.retain(|lookup| lookup.setter != setter);
        self.config.auth_omitted = false;

        self.tokens.lookups.push(Lookup {
            setter,
            find: Arc::new(find),
        });
        self
    }

    /// Drops the credentials and the credential headers that were read from the environment or
    /// copied by `to_builder`. Does nothing after `omit_auth`, which has already dropped the
    /// credentials and keeps the headers on purpose.
    #[allow(dead_code, reason = "only optional hosts use it")]
    pub(crate) fn drop_copied_credentials(&mut self) {
        if !self.config.auth_omitted {
            self.drop_found_credentials();
            self.drop_copied_credential_header();
            self.tokens.host_credential_in_code = true;
        }
    }

    /// Records that a platform-specific credential was set, and drops the copied credentials.
    #[allow(dead_code, reason = "only optional hosts use it")]
    pub(crate) fn host_credential_set(&mut self) {
        self.config.auth_omitted = false;
        self.drop_copied_credentials();
    }

    /// Drops a base URL that was not set on this builder. Called by a platform setter that
    /// replaces the base URL, such as the setter of a resource name.
    #[allow(dead_code, reason = "only optional hosts use it")]
    pub(crate) fn drop_copied_base_url(&mut self) {
        if !self.tokens.base_url_in_code {
            self.base_url = None;
        }
    }

    /// Keeps one credential: the one set in code, or else the first that was copied or read from
    /// the environment. Returns the base URL that was loaded with that credential, if any.
    pub(super) fn resolve_credentials(&mut self) -> Result<Option<String>, ConfigError> {
        let in_code = self.credential_in_code()?;
        let mut lookup = self.tokens.lookups.pop();
        if in_code.is_some() || (self.tokens.host_credential_in_code && !self.config.auth_omitted) {
            self.copied_headers.append(&mut self.headers_from_env);
            self.drop_copied_credential_header();
        }
        let is_own = self.platform.settings().is_none();
        if let Some(setter) = in_code {
            // The inherited base URL may have come with the credential that is being replaced.
            self.tokens.inherited_base_url = None;
            // A credential set on `crate::ClientBuilder` (not a platform's builder) is never sent
            // to a cloud platform.
            if let Some(host) = self
                .tokens
                .host
                .as_deref()
                .filter(|host| is_own || !host.accepts().contains(&setter))
            {
                return Err(ConfigError::unsupported_credentials(setter, host));
            }
        } else if let Some(host) = self.tokens.host.as_deref()
            && is_own
            && self.tokens.found_dropped
            && !self.config.auth_omitted
        {
            // The platform would go on with the credential in its own settings, or look for one.
            return Err(ConfigError::invalid_setting(format!(
                "the key or token set on the builder is blank, and this builder cannot change the credential for {}; remove the call, or use `to_builder` of the platform's own client",
                host.label()
            )));
        } else if !self.take_found_credential()
            && !crate::dispatch::names_credentials(&self.config.extra_headers)
        {
            lookup = self.tokens.lookup_from_env.take();
        }
        let Some(lookup) = lookup else {
            if in_code.is_none() && self.tokens.lookup_from_env.is_some() {
                crate::credentials::ambient::warn_if_shadowed();
            }
            return Ok(None);
        };
        let Some(found) = (lookup.find)(self.base_url.as_deref())? else {
            return Ok(None);
        };
        self.tokens.credentials = Some(found.credentials);
        Ok(found.base_url)
    }

    /// Selects the builder's platform, or else keeps the platform that `to_builder` copied.
    pub(super) fn choose_host(&mut self) {
        self.tokens.host = self.platform.settings().or(self.tokens.host.take());
    }

    /// Resolves the platform's settings into a `Host`, and returns it with the token source.
    pub(super) fn connect_host(&mut self) -> Result<Tokens, ConfigError> {
        let credentials = self.tokens.credentials.take();
        let Some(settings) = self.tokens.host.take() else {
            return Ok(Tokens {
                credentials,
                ..Tokens::default()
            });
        };
        let host = settings.resolve(&BuildContext {
            base_url: self.base_url.as_deref(),
            base_url_in_code: self.tokens.base_url_in_code,
            without_auth: self.config.auth_omitted,
            credential: [
                ("api_key", &self.keys.api_key),
                ("auth_token", &self.keys.auth_token),
            ]
            .into_iter()
            .find_map(|(setter, value)| Some((setter, value.as_deref()?))),
            has_token_source: credentials.is_some(),
            headers: &self.config.extra_headers,
        })?;
        for (name, value) in &host.headers {
            validate_header(name, value.as_deref().unwrap_or_default())?;
        }
        Ok(Tokens {
            credentials,
            host: Some(Arc::new(host)),
            token_client: None,
        })
    }
}

impl Client {
    /// Returns the client for token requests. See
    /// [`TokenRequest::client`](crate::credentials::TokenRequest::client).
    pub(crate) fn for_token_requests(&self) -> Self {
        let inner = self
            .inner
            .tokens
            .token_client
            .as_ref()
            .unwrap_or(&self.inner);
        let mut keys = inner.keys.clone();
        keys.drop_credentials();
        let options = inner.config.options.clone();
        Self {
            inner: Arc::new(ClientInner {
                keys,
                tokens: Tokens::default(),
                config: Config {
                    auth_omitted: true,
                    options: RequestOptions {
                        timeout: options.timeout,
                        read_timeout: options.read_timeout,
                        max_retries: options.max_retries,
                        lenient_responses: options.lenient_responses,
                        conversation_id: options.conversation_id,
                        ..RequestOptions::new().max_redirects(0)
                    },
                    middleware: Arc::default(),
                    hides_bodies: true,
                    // A small limit that is meant for API responses must not break signing in.
                    max_response_bytes: inner
                        .config
                        .max_response_bytes
                        .map(|limit| limit.max(1 << 20)),
                    ..inner.config.clone()
                },
                sleep: self.inner.sleep.clone(),
                ..ClientInner::clone(inner)
            }),
        }
    }

    /// Like `for_token_requests`, but for a token server at `base_url`, which must be normalized
    /// like `Client::base_url` (no query or trailing slash). Of the default headers set on the
    /// builder, only `user-agent` is kept.
    pub(crate) fn for_token_requests_to(&self, base_url: &str) -> Self {
        let client = self.for_token_requests();
        let base_query = if base_url == client.inner.base_url {
            client.inner.base_query.clone()
        } else {
            String::new()
        };
        let mut extra_headers = client.inner.config.extra_headers.clone();
        extra_headers.retain(|(name, _)| name.eq_ignore_ascii_case("user-agent"));

        Self {
            inner: Arc::new(ClientInner {
                http: client.http_client_for_tokens(base_url),
                base_url: base_url.to_owned(),
                base_query,
                base_url_default: false,
                config: Config {
                    extra_headers,
                    extra_query: Vec::new(),
                    ..client.inner.config.clone()
                },
                ..ClientInner::clone(&client.inner)
            }),
        }
    }

    /// Returns the HTTP client for a token request to `url`. With the default HTTP client, a
    /// request to localhost bypasses the proxy, because such a request can use plain HTTP, which a
    /// proxy could read.
    pub(crate) fn http_client_for_tokens(&self, url: &str) -> SharedHttpClient {
        let config = &self.inner.config;
        if config.http_is_default
            && url.parse().is_ok_and(|url| is_loopback(&url))
            && let Ok(direct) =
                defaults::http_client(url, config.connect_timeout(), Some(&Proxy::Disabled))
        {
            return direct;
        }
        self.http_client()
    }
}

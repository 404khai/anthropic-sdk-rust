// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::sync::Arc;

use super::{Builder, Client, ClientInner, Platform};
use crate::{
    dispatch::{DefaultHeaders, split_off_query, validate_base_url, validate_header},
    error::ConfigError,
    transport::defaults,
};

impl<P: Platform> Builder<P> {
    /// Builds the client.
    ///
    /// # Errors
    ///
    /// Fails if a setting is invalid or missing, two settings conflict, or the HTTP client cannot
    /// be initialized. [`ConfigError`] lists the causes.
    ///
    /// A missing credential is not an error, because a call can set its own credential with
    /// [`Call::header`](crate::Call::header). A call without a credential fails with
    /// [`RequestError::MissingCredentials`](crate::error::RequestError::MissingCredentials).
    ///
    /// Cloud [platforms](crate::platforms) differ. Their builders can fail without a credential.
    /// If credentials are fetched later and cannot be found, the first call fails with
    /// [`RequestError::Credentials`](crate::error::RequestError::Credentials).
    ///
    /// To check for a credential at startup, call [`Client::authorization`]. Its docs list the
    /// cases in which it fails.
    /// `authorization` always fails for a platform client that signs each request instead of
    /// sending a key or token, so it cannot check such a client.
    pub fn build(mut self) -> Result<P::Client, ConfigError> {
        self.choose_host();
        // Split the query off the base URL (set on the builder or copied by `to_builder`) before a
        // path is appended.
        let explicit_query = self.base_url.as_mut().map(split_off_query);
        let inherited_query = self.tokens.take_inherited_query();
        let found_base_url = self.resolve_credentials()?;
        let tokens = self.connect_host()?;
        let base_url_set = self.base_url.is_some();
        let platform_base_url = tokens.base_url();
        let is_inherited = platform_base_url.is_none()
            && found_base_url.is_none()
            && self.tokens.inherited_base_url().is_some();
        let query = explicit_query.or(inherited_query.filter(|_| is_inherited));
        let source = if self.base_url_from_env && platform_base_url.is_none() {
            "ANTHROPIC_BASE_URL"
        } else {
            "the client's base URL"
        };
        let base_url = platform_base_url
            .or(self.base_url.take())
            .or(found_base_url)
            .or(self.tokens.inherited_base_url().map(str::to_owned));
        let base_url_default = base_url.is_none();
        let default = Client::DEFAULT_BASE_URL;
        let mut base_url = base_url.unwrap_or_else(|| default.to_string());
        let base_query = query.unwrap_or_else(|| split_off_query(&mut base_url));
        let base_url = validate_base_url(&base_url, source)?
            .as_str()
            .trim_end_matches('/')
            .to_owned();
        if let Some(invalid) = self.invalid_header {
            return Err(invalid.into());
        }
        let mut config = self.config;
        for (name, value) in &config.extra_headers {
            validate_header(name, value.as_deref().unwrap_or_default())?;
        }
        config.extra_query = [self.inherited_query, config.extra_query].concat();
        if !config.allow_browser && !config.auth_omitted && defaults::in_browser() {
            return Err(ConfigError::invalid_setting(
                "the client is running in a browser, where anyone who opens the page can read the credential; call ClientBuilder::dangerously_allow_browser(true) to accept that risk",
            ));
        }
        config.http_is_default |= self.http_client.is_none();
        if self.proxy.is_some() && !config.http_is_default {
            return Err(ConfigError::proxy_unused());
        }
        let proxy = self.proxy.or(self.inherited_proxy);
        let sleep = self.sleep.map_or_else(defaults::sleep, Ok)?;
        let http = match self.http_client {
            Some(http) => http,
            None => defaults::http_client(&base_url, config.connect_timeout(), proxy.as_ref())?,
        };
        let tracer = crate::telemetry::Tracer::new(
            #[cfg(feature = "opentelemetry-0_33")]
            self.open_telemetry,
            &base_url,
            tokens.platform(),
        );
        let client = Client {
            inner: Arc::new(ClientInner {
                http,
                sleep,
                default_headers: DefaultHeaders::default(),
                tokens: tokens.for_base_url(&format!("{base_url}?{base_query}")),
                base_url,
                base_query,
                base_url_set,
                base_url_default,
                keys: self.keys,
                config,
                proxy,
                tracer,
                warned: Arc::default(),
            }),
        };
        for (name, value) in client.default_headers() {
            validate_header(name, &value)?;
        }
        Ok(P::wrap(client))
    }
}

#[cfg(test)]
impl super::ClientBuilder {
    /// Builds a client whose requests all fail, for unit tests that send no requests.
    pub(crate) fn try_build_offline(self) -> Result<Client, ConfigError> {
        use crate::transport::{Body, TransportError, client_fn, http, sleep_fn};
        self.http_client(client_fn(|_, _| async {
            Err::<http::Response<Body>, _>(TransportError::other("offline test client"))
        }))
        .async_sleep(sleep_fn(|_| std::future::ready(())))
        .build()
    }

    /// Like [`try_build_offline`](Self::try_build_offline), but panics if the settings are invalid.
    pub(crate) fn build_offline(self) -> Client {
        self.try_build_offline()
            .expect("a valid offline test configuration")
    }
}

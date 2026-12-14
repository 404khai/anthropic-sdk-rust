// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! `Debug` output, with credentials, other secrets, and the values of headers and query parameters
//! redacted.

use std::fmt;

use super::{Builder, Client, Config, Platform};
use crate::call::Limit;

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let inner = &*self.inner;
        let mut debug = f.debug_struct("Client");
        debug.field("base_url", &inner.base_url);
        inner.keys.fmt_fields(&mut debug);
        inner.tokens.fmt_fields(&mut debug);
        inner.config.fmt_fields(&[], &mut debug);
        debug
            .field("tracer", &inner.tracer)
            .field("http", &inner.http)
            .field("sleep", &inner.sleep)
            .finish_non_exhaustive()
    }
}

impl<P: Platform> fmt::Debug for Builder<P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut debug = f.debug_struct("ClientBuilder");
        let base_url = self
            .base_url
            .as_deref()
            .or(self.tokens.inherited_base_url());
        debug.field("base_url", &base_url.map(crate::dispatch::redacted_url));
        let mut keys = self.keys.clone();
        keys.take_first_credential(&mut self.found_keys.clone());
        keys.fmt_fields(&mut debug);
        self.tokens.fmt_fields(self.platform.settings(), &mut debug);
        self.config.fmt_fields(&self.inherited_query, &mut debug);
        #[cfg(feature = "opentelemetry-0_33")]
        debug.field("open_telemetry", &self.open_telemetry);
        let proxy = self.proxy.as_ref().or(self.inherited_proxy.as_ref());
        debug
            .field("http_client", &self.http_client)
            .field("proxy", &redacted(proxy))
            .field("sleep", &self.sleep)
            .finish_non_exhaustive()
    }
}

impl Config {
    fn fmt_fields(
        &self,
        inherited_query: &[(String, String)],
        debug: &mut fmt::DebugStruct<'_, '_>,
    ) {
        let query = [inherited_query, &self.extra_query].concat();
        debug
            .field("auth_omitted", &self.auth_omitted)
            .field(
                "default_headers",
                &crate::dispatch::overrides_redacted(&self.extra_headers),
            )
            .field("default_query", &crate::dispatch::names_redacted(&query))
            .field("options", &self.options)
            .field("middleware", &self.middleware.len())
            .field("connect_timeout", &self.connect_timeout.map(Limit))
            .field("initial_retry_delay", &self.initial_retry_delay)
            .field("max_retry_delay", &self.max_retry_delay)
            .field("max_event_bytes", &self.max_event_bytes)
            .field("max_response_bytes", &self.max_response_bytes)
            .field("hides_bodies", &self.hides_bodies);
    }
}

pub(super) fn redacted<T>(secret: Option<T>) -> Option<&'static str> {
    secret.map(|_| "REDACTED")
}

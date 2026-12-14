// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::{Builder, ClientBuilder, Platform};

impl ClientBuilder {
    /// Creates a builder with the default settings. It is the same as
    /// [`Client::builder`](crate::Client::builder).
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a builder from environment variables, as in
    /// `ClientBuilder::from_env().timeout(…).build()?`.
    ///
    /// Values set on the builder afterwards take precedence. The method reads these variables, and
    /// later versions may read more:
    ///
    /// - `ANTHROPIC_API_KEY`: [`api_key`](Self::api_key)
    /// - `ANTHROPIC_AUTH_TOKEN`: [`auth_token`](Self::auth_token)
    /// - `ANTHROPIC_WEBHOOK_SIGNING_KEY`: [`webhook_key`](Self::webhook_key)
    /// - `ANTHROPIC_BASE_URL`: [`base_url`](Self::base_url)
    /// - `ANTHROPIC_CUSTOM_HEADERS`: [`default_header`](Self::default_header), one `Name: value` per line
    /// - `ANTHROPIC_OPEN_TELEMETRY` and the variables whose names start with it (with the
    ///   `opentelemetry-0_33` Cargo feature): see [`telemetry`](crate::telemetry)
    ///
    /// If several credential variables are set, such as both `ANTHROPIC_API_KEY` and
    /// `ANTHROPIC_AUTH_TOKEN`, the first in this list is used.
    /// A credential set in code replaces any credential from a variable.
    ///
    /// `ANTHROPIC_CUSTOM_HEADERS` can also set a credential header
    /// (`authorization`, `api-key` or `x-api-key`).
    /// If the key or token from a credential variable uses the same header, the custom header is
    /// sent, and the key or token is not. Otherwise both are sent. A credential set in code takes
    /// precedence over such a custom header. It does not take precedence over a header set in code
    /// with [`default_header`](Self::default_header).
    ///
    /// Values are trimmed, and a blank value counts as unset. If the base URL is invalid, or a
    /// header, key or token cannot be sent in HTTP, [`build`](Self::build) fails. A line of
    /// `ANTHROPIC_CUSTOM_HEADERS` without a colon is ignored.
    /// An invalid value of an OpenTelemetry variable is ignored.
    #[doc = include_str!("../credentials/from_env.md")]
    pub fn from_env() -> Self {
        let mut builder = Self::new();
        builder.found_keys.api_key = env_var("ANTHROPIC_API_KEY");
        builder.found_keys.auth_token = env_var("ANTHROPIC_AUTH_TOKEN");
        if let Some(url) = env_var("ANTHROPIC_BASE_URL") {
            builder = builder.base_url(url);
            builder.base_url_from_env = true;
        }
        builder.tokens.read_env();
        builder.shared_from_env()
    }
}

impl<P: Platform> Builder<P> {
    /// Reads the variables that apply to every platform.
    pub(crate) fn shared_from_env(mut self) -> Self {
        #[cfg(feature = "opentelemetry-0_33")]
        {
            self.open_telemetry = crate::telemetry::OpenTelemetry::from_env();
        }
        if let Some(value) = env_var("ANTHROPIC_WEBHOOK_SIGNING_KEY") {
            self = self.webhook_key(value);
        }
        if let Some(raw) = env_var("ANTHROPIC_CUSTOM_HEADERS") {
            for (name, value) in parse_custom_headers(&raw) {
                self.config.set_header(name, Some(value));
            }
        }
        self.headers_from_env.clone_from(&self.config.extra_headers);
        self
    }
}

/// Returns the trimmed value, or `None` if the variable is unset, blank or not valid Unicode.
pub(crate) fn env_var(name: &str) -> Option<String> {
    non_blank(std::env::var(name).ok()?)
}

/// Parses one `Name: value` per line, ignoring lines without a colon or a name.
pub(super) fn parse_custom_headers(raw: &str) -> Vec<(String, String)> {
    raw.lines()
        .filter_map(|line| {
            let (name, value) = line.split_once(':')?;
            let name = name.trim();
            (!name.is_empty()).then(|| (name.to_owned(), value.trim().to_owned()))
        })
        .collect()
}

/// Trims the value, because a key read from a file often ends in a newline. Returns `None` if the
/// value is blank.
pub(crate) fn non_blank(value: impl AsRef<str>) -> Option<String> {
    let value = value.as_ref().trim();
    (!value.is_empty()).then(|| value.to_owned())
}

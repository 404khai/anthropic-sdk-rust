// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Reading and validating platform settings.

use std::{fmt, sync::Arc};

use bytes::Bytes;

use super::{Builder, Platform};
use crate::{
    Client, ConfigError, Method,
    client::env_var,
    dispatch::path_segment,
    error::Detail,
    host::Request,
    transport::{
        Body, BoxError, SharedHttpClient,
        defaults::{self, Proxy},
    },
};

/// The values read from environment variables. `to_builder` carries them over, so they are not
/// read again. For a builder from `ClientBuilder::new`, the snapshot is empty.
#[derive(Clone, Default)]
pub(super) struct EnvSnapshot {
    pub(super) base_url: Option<String>,
    pub(super) api_key: Option<String>,
    /// Whether the builder came from `from_env`.
    pub(super) was_read: bool,
}

impl EnvSnapshot {
    pub(super) fn read(base_url: &str, api_key: &[&str]) -> Self {
        Self {
            base_url: env_var(base_url),
            api_key: setting(None, api_key),
            was_read: true,
        }
    }
}

// Hides the API key. The base URL is hidden too, because it can contain a secret.
impl fmt::Debug for EnvSnapshot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EnvSnapshot").finish_non_exhaustive()
    }
}

/// Returns the value set on the builder, or else the value of the first variable that is set.
pub(super) fn setting(value: Option<&str>, variables: &[&str]) -> Option<String> {
    value
        .map(str::to_owned)
        .or_else(|| variables.iter().find_map(|variable| env_var(variable)))
}

/// Encodes the setting as a URL path segment.
pub(super) fn segment(name: &str, value: &str) -> Result<String, ConfigError> {
    path_segment(name, value).map_err(|error| {
        let detail = Detail::new(format!(
            "the {name} {value:?} cannot be part of a URL; it must be non-empty, not a dot segment and not start with \";\""
        ));
        ConfigError::InvalidSetting {
            detail: detail.caused_by(Arc::new(error)),
        }
    })
}

/// The two endpoints whose requests are translated into a platform's format.
#[derive(Clone, Copy)]
pub(super) enum MessageEndpoint {
    Create,
    CountTokens,
}

impl MessageEndpoint {
    pub(super) fn of(request: &Request) -> Option<Self> {
        if request.method() != Method::POST {
            return None;
        }
        match request.route()? {
            "/v1/messages" => Some(Self::Create),
            "/v1/messages/count_tokens" => Some(Self::CountTokens),
            _ => None,
        }
    }
}

/// Returns an HTTP client for the machine's metadata services. A proxy cannot reach them, so the
/// default HTTP client is replaced by one that uses no proxy.
pub(super) fn metadata_http_client(client: &Client) -> SharedHttpClient {
    let config = &client.inner.config;
    if config.http_is_default
        && let Ok(direct) = defaults::http_client(
            "http://169.254.169.254",
            config.connect_timeout(),
            Some(&Proxy::Disabled),
        )
    {
        return direct;
    }
    client.http_client()
}

/// Reads the body of a response from a token or metadata service, up to 1 MiB.
pub(super) async fn read_small_body(body: Body) -> Result<Bytes, BoxError> {
    let bytes = body.collect_up_to(1 << 20).await?;
    bytes.ok_or_else(|| "the response is larger than 1 MiB".into())
}

/// Whether `route` is `root` or below it.
pub(super) fn is_under(route: &str, root: &str) -> bool {
    route
        .strip_prefix(root)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// Validates that the setting is a single DNS label, so that it cannot change the domain.
pub(super) fn host_label<'a>(name: &str, value: &'a str) -> Result<&'a str, ConfigError> {
    let allowed = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-';
    if !value.is_empty() && value.bytes().all(allowed) {
        return Ok(value);
    }
    Err(ConfigError::invalid_setting(format!(
        "the {name} {value:?} cannot be part of a host name; to use another host, call `base_url` on the builder"
    )))
}

/// Makes the builder send no credential, for `Auth::None`.
pub(super) fn omit_auth<P: Platform>(builder: Builder<P>) -> Builder<P> {
    builder.omit_auth()
}

pub(super) fn blank_credential() -> ConfigError {
    ConfigError::invalid_setting("the credential passed to `auth` has a blank value")
}

pub(super) fn blank(setter: &str) -> ConfigError {
    ConfigError::invalid_setting(format!(
        "`{setter}` was called with a blank value; pass a value or remove the call"
    ))
}

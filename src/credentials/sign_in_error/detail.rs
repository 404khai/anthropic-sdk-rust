// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! How a [`SignInError`] is made, and what it keeps.

use std::{error::Error as StdError, sync::Arc};

use http::StatusCode;

use super::{OAuthErrorCode, SignInError};
use crate::{
    ApiError, ConfigError, ErrorType,
    dispatch::{escape_controls, escape_controls_within},
    transport::BoxError,
};

/// What every variant has.
#[derive(Clone, Debug)]
pub struct Detail(Box<Inner>);

#[derive(Clone, Debug, Default)]
pub(super) struct Inner {
    pub(super) message: String,
    pub(super) retryable: bool,
    pub(super) timed_out: bool,
    pub(super) request_id: Option<String>,
    pub(super) source: Option<Arc<dyn StdError + Send + Sync>>,
}

impl Detail {
    pub(in crate::credentials) fn new(message: impl Into<String>) -> Self {
        Self(Box::new(Inner {
            message: message.into(),
            ..Inner::default()
        }))
    }

    /// Wraps `source`, with its message.
    pub(in crate::credentials) fn of(source: impl Into<BoxError>) -> Self {
        let source = source.into();
        Self(Box::new(Inner {
            message: source.to_string(),
            retryable: crate::credentials::is_retryable(&*source),
            timed_out: crate::credentials::is_timeout(&*source),
            request_id: None,
            source: Some(source.into()),
        }))
    }

    pub(in crate::credentials) fn retryable(mut self) -> Self {
        self.0.retryable = true;
        self
    }

    fn request_id(mut self, request_id: Option<&str>) -> Self {
        self.0.request_id = request_id.map(str::to_owned);
        self
    }
}

impl SignInError {
    /// Returns the name of the variant, and what every variant has.
    pub(super) fn parts(&self) -> (&'static str, &Inner) {
        match self {
            Self::ProfileNotFound { detail, .. } => ("ProfileNotFound", &detail.0),
            Self::Config { detail } => ("Config", &detail.0),
            Self::IdentityToken { detail, .. } => ("IdentityToken", &detail.0),
            Self::CredentialsFile { detail, .. } => ("CredentialsFile", &detail.0),
            Self::ErrorResponse { detail, .. } => ("ErrorResponse", &detail.0),
            Self::InvalidResponse { detail } => ("InvalidResponse", &detail.0),
            Self::NoResponse { detail } => ("NoResponse", &detail.0),
        }
    }

    /// Returns the cause, also if the message repeats it.
    pub(crate) fn cause(&self) -> Option<&(dyn StdError + 'static)> {
        self.parts().1.source.as_deref().map(|source| source as _)
    }

    fn detail_mut(&mut self) -> &mut Inner {
        match self {
            Self::ProfileNotFound { detail, .. }
            | Self::Config { detail }
            | Self::IdentityToken { detail, .. }
            | Self::CredentialsFile { detail, .. }
            | Self::ErrorResponse { detail, .. }
            | Self::InvalidResponse { detail }
            | Self::NoResponse { detail } => &mut detail.0,
        }
    }

    pub(in crate::credentials) fn config(message: impl Into<String>) -> Self {
        let detail = Detail::new(message);
        Self::Config { detail }
    }

    /// Returns the status of the token endpoint's error response, unless it is a success status.
    pub(crate) fn error_status(&self) -> Option<StatusCode> {
        match self {
            Self::ErrorResponse { status, .. } if !status.is_success() => Some(*status),
            _ => None,
        }
    }

    pub(in crate::credentials) fn from_exchange(
        base_url: &str,
        secret: &str,
        error: crate::CallError,
    ) -> Self {
        let retryable = error.is_retryable();
        let mut error = match error {
            crate::CallError::Api(error) => Self::from_response(base_url, &error, secret),
            crate::CallError::Decode(error) if error.is_too_large() => Self::unusable(
                base_url,
                "with a body larger than 1 MiB",
                error.request_id(),
            ),
            error => {
                let request_id = error.request_id().map(str::to_owned);
                let detail = Detail::of(error).request_id(request_id.as_deref());
                Self::NoResponse { detail }
                    .context(&format!("could not reach the token endpoint of {base_url}"))
            }
        };
        error.detail_mut().retryable = retryable;
        error
    }

    pub(in crate::credentials) fn unusable(
        base_url: &str,
        what: &str,
        request_id: Option<&str>,
    ) -> Self {
        let message = format!("the token endpoint of {base_url} responded {what}");
        let detail = Detail::new(message).request_id(request_id);
        Self::InvalidResponse { detail }
    }

    /// Keeps only the OAuth fields of the body, with `secret` redacted.
    fn from_response(base_url: &str, error: &ApiError, secret: &str) -> Self {
        #[derive(Default, serde::Deserialize)]
        #[serde(default)]
        struct Body {
            error: serde_json::Value,
            error_description: Option<String>,
            error_uri: Option<String>,
        }

        let body: Body = crate::wire::parse(error.raw_body()).unwrap_or_default();
        let redact = |text: &str| text.replace(secret, "REDACTED");
        let text = |value: &serde_json::Value| value.as_str().map(redact);
        // The body has the format of an OAuth error or of an API error.
        let code = text(&body.error).map(OAuthErrorCode::from_raw);
        let error_type = text(&body.error["type"]).map(ErrorType::from_raw);
        let description = body
            .error_description
            .map(|text| redact(&text))
            .or_else(|| text(&body.error["message"]));
        let mut message = match error.error_status() {
            Some(status) => format!("the token endpoint of {base_url} responded with {status}"),
            None => format!("the token endpoint of {base_url} responded with an error"),
        };
        let code_text = code.as_ref().map(OAuthErrorCode::as_str);
        if let Some(text) = code_text.or(error_type.as_ref().map(ErrorType::as_str)) {
            message = format!("{message}, {}", escape_controls(text.to_owned()));
        }
        if let Some(description) = &description {
            let shown = escape_controls_within(description.clone(), 500);
            message = format!("{message}: {shown}");
        }
        if let Some(id) = error.request_id() {
            message = format!("{message} (request_id: {})", escape_controls(id.to_owned()));
        }
        Self::ErrorResponse {
            status: error.status(),
            error_type,
            code,
            description,
            uri: body.error_uri.map(|uri| redact(&uri)),
            detail: Detail::new(message).request_id(error.request_id()),
        }
    }

    pub(in crate::credentials) fn context(mut self, what: &str) -> Self {
        self.detail_mut()
            .message
            .insert_str(0, &format!("{what}: "));
        self
    }

    pub(in crate::credentials) fn hint(mut self, hint: &str) -> Self {
        let message = &mut self.detail_mut().message;
        message.push_str("; ");
        message.push_str(hint);
        self
    }

    pub(in crate::credentials) fn login_hint(self) -> Self {
        self.hint("run `ant auth login`, with `--profile <name>` if this is not the active profile")
    }

    pub(in crate::credentials) fn into_config_error(self) -> ConfigError {
        ConfigError::credentials(self.to_string(), self)
    }
}

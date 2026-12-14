// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Cow, error::Error as StdError, fmt, sync::Arc};

use super::{InvalidHeader, excerpt::EXCERPT_CHARS, invalid_url, repr::Detail};
use crate::{
    credentials::{self, SharedError},
    dispatch::{escape_controls, escape_controls_within},
    multipart::Aborted,
};

/// An error for a request that the SDK refused to send or aborted
/// ([`CallError::Request`](crate::CallError::Request)).
#[derive(Clone)]
#[non_exhaustive]
pub enum RequestError {
    /// The request has no credential.
    ///
    /// To send requests without one, use
    /// [`ClientBuilder::without_auth`](crate::ClientBuilder::without_auth), or remove the
    /// credential's header with
    /// [`ClientBuilder::remove_default_header`](crate::ClientBuilder::remove_default_header) or
    /// [`RequestOptions::remove_header`](crate::RequestOptions::remove_header).
    #[non_exhaustive]
    MissingCredentials {
        #[doc(hidden)]
        detail: Detail,
    },
    /// The client's [credentials](crate::ClientBuilder::credentials) returned an error or an empty
    /// token, or did not return within the timeout.
    Credentials(CredentialsError),
    /// The request was not sent, because the SDK estimates from the method's params that the call
    /// may take longer than the default timeout. Stream the response instead, or set a
    /// [timeout](crate::Call::timeout) explicitly.
    #[non_exhaustive]
    StreamingRequired {
        #[doc(hidden)]
        detail: Detail,
    },
    /// The name of a header is not allowed in HTTP.
    #[non_exhaustive]
    InvalidHeaderName {
        #[doc(hidden)]
        detail: Detail,
    },
    /// The value of a header is not allowed in HTTP, such as a value with a line break, or is not
    /// UTF-8.
    #[non_exhaustive]
    InvalidHeaderValue {
        /// The name of the header.
        name: String,
        #[doc(hidden)]
        detail: Detail,
    },
    /// A path parameter is empty, `.` or `..`, which would change the request's path. A value such
    /// as `..;x` is invalid too, because some servers ignore everything from the first `;` of a
    /// path segment.
    #[non_exhaustive]
    InvalidPathParam {
        /// The name of the parameter.
        name: String,
        #[doc(hidden)]
        detail: Detail,
    },
    /// The URL of the request is invalid. For a custom request, such as one made with
    /// [`Client::get`](crate::Client::get), an absolute URL must use `http` or `https` and must not
    /// contain `user:password@`. The path must not have a `.` or `..` segment, or a segment that
    /// starts with `;`, `.;` or `..;`. The path or URL must not be longer than 16 KiB, not counting
    /// query parameters that are added to it.
    #[non_exhaustive]
    InvalidUrl {
        #[doc(hidden)]
        detail: Detail,
    },
    /// The body cannot be serialized as JSON, for example because a map has non-string keys, or the
    /// body does not have the form that the client's cloud platform needs.
    #[non_exhaustive]
    InvalidBody {
        #[doc(hidden)]
        detail: Detail,
    },
    /// The [`content_type`](crate::Upload::content_type) of an upload contains control characters.
    #[non_exhaustive]
    InvalidMediaType {
        /// The file name of the upload.
        filename: String,
        #[doc(hidden)]
        detail: Detail,
    },
    /// The size of an upload did not match the length given to
    /// [`from_stream_with_length`](crate::Upload::from_stream_with_length) or a similar
    /// constructor, or a file shrank before it was sent, so the request was aborted.
    #[non_exhaustive]
    UploadLengthMismatch {
        /// The file name of the upload.
        filename: String,
        #[doc(hidden)]
        detail: Detail,
    },
    /// Reading an [`Upload`](crate::Upload) failed, so the request was aborted.
    #[non_exhaustive]
    UploadRead {
        /// The file name of the upload.
        filename: String,
        #[doc(hidden)]
        detail: Detail,
    },
    /// A helper (SDK code built on top of the API methods) was used in a way that it does not
    /// support. The message says what went wrong and, in most cases, how to fix it.
    #[non_exhaustive]
    InvalidUse {
        #[doc(hidden)]
        detail: Detail,
    },
    /// The request was redirected more times than
    /// [`ClientBuilder::max_redirects`](crate::ClientBuilder::max_redirects) allows.
    #[non_exhaustive]
    TooManyRedirects {
        /// The limit that was reached.
        limit: u32,
        #[doc(hidden)]
        detail: Detail,
    },
    /// The request was redirected from `https` to `http`.
    #[non_exhaustive]
    InsecureRedirect {
        #[doc(hidden)]
        detail: Detail,
    },
    /// The cloud platform that the client is configured for does not support this call, or a helper
    /// does not support it. The message says why.
    /// See [`platforms`](crate::platforms) for the clients that use a cloud platform.
    #[non_exhaustive]
    Unsupported {
        #[doc(hidden)]
        detail: Detail,
    },
    /// The call needs a setting, such as the project id on a cloud platform, that was not set and
    /// could not be found in the environment. The message says how to set it.
    #[non_exhaustive]
    MissingSetting {
        #[doc(hidden)]
        detail: Detail,
    },
}

impl RequestError {
    /// Returns the first cause of type `T`. See
    /// [`CallError::downcast_ref`](crate::CallError::downcast_ref).
    #[must_use]
    pub fn downcast_ref<T: StdError + 'static>(&self) -> Option<&T> {
        self.part().downcast_ref()
    }

    pub(super) fn part(&self) -> super::Part<'_> {
        super::Part::Request(self)
    }

    /// Returns the name of the variant, and the message with the cause.
    fn parts(&self) -> (&'static str, &Detail) {
        match self {
            Self::MissingCredentials { detail, .. } => ("MissingCredentials", detail),
            Self::Credentials(error) => ("Credentials", &error.0.detail),
            Self::StreamingRequired { detail, .. } => ("StreamingRequired", detail),
            Self::InvalidHeaderName { detail, .. } => ("InvalidHeaderName", detail),
            Self::InvalidHeaderValue { detail, .. } => ("InvalidHeaderValue", detail),
            Self::InvalidPathParam { detail, .. } => ("InvalidPathParam", detail),
            Self::InvalidUrl { detail, .. } => ("InvalidUrl", detail),
            Self::InvalidBody { detail, .. } => ("InvalidBody", detail),
            Self::InvalidMediaType { detail, .. } => ("InvalidMediaType", detail),
            Self::UploadLengthMismatch { detail, .. } => ("UploadLengthMismatch", detail),
            Self::UploadRead { detail, .. } => ("UploadRead", detail),
            Self::InvalidUse { detail, .. } => ("InvalidUse", detail),
            Self::TooManyRedirects { detail, .. } => ("TooManyRedirects", detail),
            Self::InsecureRedirect { detail, .. } => ("InsecureRedirect", detail),
            Self::Unsupported { detail, .. } => ("Unsupported", detail),
            Self::MissingSetting { detail, .. } => ("MissingSetting", detail),
        }
    }

    pub(crate) fn variant(&self) -> &'static str {
        self.parts().0
    }

    pub(super) fn cause(&self) -> Option<&(dyn StdError + 'static)> {
        self.parts().1.cause()
    }
}

impl From<InvalidHeader> for RequestError {
    fn from(invalid: InvalidHeader) -> Self {
        let (name, detail) = invalid.into_parts();
        match name {
            Some(name) => Self::InvalidHeaderValue { name, detail },
            None => Self::InvalidHeaderName { detail },
        }
    }
}

impl fmt::Display for RequestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.parts().1.message())
    }
}

impl fmt::Debug for RequestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (variant, detail) = self.parts();
        if let Self::Credentials(_) = self {
            return detail.debug_as_text(variant, f);
        }
        detail.debug(variant, f)
    }
}

impl StdError for RequestError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        self.parts().1.source()
    }
}

/// An error from getting an [access token](crate::credentials::AccessToken) or a cloud platform's
/// credentials for a request ([`RequestError::Credentials`]).
#[derive(Clone)]
pub struct CredentialsError(Box<Failure>);

#[derive(Clone)]
struct Failure {
    detail: Detail,
    transient: bool,
    timed_out: bool,
    request_id: Option<String>,
}

impl CredentialsError {
    /// Returns the request id of the token request, if it got a response with an id.
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        self.0.request_id.as_deref()
    }

    /// Returns whether a retry may succeed. See
    /// [`CallError::is_retryable`](crate::CallError::is_retryable).
    #[must_use]
    pub fn is_retryable(&self) -> bool {
        self.0.transient
    }

    /// Returns whether the wait for a credential timed out.
    #[must_use]
    pub fn is_timeout(&self) -> bool {
        self.0.timed_out
    }

    /// Returns the first cause of type `T`. See
    /// [`CallError::downcast_ref`](crate::CallError::downcast_ref).
    #[must_use]
    pub fn downcast_ref<T: StdError + 'static>(&self) -> Option<&T> {
        super::Part::Credentials(self).downcast_ref()
    }

    pub(super) fn set_retryable(&mut self, retryable: bool) {
        self.0.transient = retryable;
    }

    pub(super) fn cause(&self) -> Option<&(dyn StdError + 'static)> {
        self.0.detail.cause()
    }
}

impl From<CredentialsError> for RequestError {
    fn from(error: CredentialsError) -> Self {
        Self::Credentials(error)
    }
}

impl fmt::Display for CredentialsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0.detail.message())
    }
}

impl fmt::Debug for CredentialsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.detail.debug_as_text("CredentialsError", f)
    }
}

impl StdError for CredentialsError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        self.0.detail.source()
    }
}

impl RequestError {
    pub(crate) fn no_token(error: SharedError) -> Self {
        let transient = credentials::is_retryable(&*error);
        let reason = error.to_string();
        Self::credentials("could not get a token for the request", reason, error)
            .transient(transient)
    }

    pub(crate) fn no_token_within(timeout: std::time::Duration) -> Self {
        let message = format!(
            "could not get a token for the request: the client's credentials did not return one within the request timeout ({timeout:?})"
        );
        Self::Credentials(CredentialsError(Box::new(Failure {
            detail: Detail::new(message),
            transient: true,
            timed_out: true,
            request_id: None,
        })))
    }

    /// Creates the error for a failure in a cloud platform's credential library. The message
    /// includes the last few causes, because the root cause alone may not give the reason.
    #[allow(dead_code, reason = "only optional hosts use it")]
    pub(crate) fn no_host_token(message: &str, error: SharedError) -> Self {
        const SHOWN: usize = 4;
        let on_one_line = |text: String| {
            let lines = text.lines().map(str::trim).filter(|line| !line.is_empty());
            lines.collect::<Vec<_>>().join("; ").replace(":; ", ": ")
        };
        let causes = super::chain(&*error).map(ToString::to_string);
        let mut causes: Vec<_> = causes.map(on_one_line).collect();
        causes.dedup_by(|cause, above| above.contains(cause.as_str()));
        let reason = causes[causes.len().saturating_sub(SHOWN)..].join(": ");
        Self::credentials(message, reason, error)
    }

    fn credentials(message: &str, reason: String, error: SharedError) -> Self {
        let reason = escape_controls_within(reason, EXCERPT_CHARS);
        let message = format!("{message}: {reason}");
        Self::Credentials(CredentialsError(Box::new(Failure {
            transient: false,
            timed_out: credentials::is_timeout(&*error),
            request_id: credentials::request_id(&*error).map(str::to_owned),
            detail: Detail::new(message).caused_by(error),
        })))
    }

    pub(crate) fn transient(mut self, transient: bool) -> Self {
        if let Self::Credentials(error) = &mut self {
            error.set_retryable(transient);
        }
        self
    }

    pub(crate) fn unsupported(message: impl Into<Cow<'static, str>>) -> Self {
        let detail = Detail::new(message);
        Self::Unsupported { detail }
    }

    #[allow(dead_code, reason = "only optional hosts use it")]
    pub(crate) fn missing_setting(message: impl Into<Cow<'static, str>>) -> Self {
        let detail = Detail::new(message);
        Self::MissingSetting { detail }
    }

    pub(crate) fn missing_credentials() -> Self {
        let message = [
            concat!(
                "the request has no credential; set ANTHROPIC_API_KEY for ",
                "Client::from_env, or call ClientBuilder::api_key",
            ),
            crate::credentials::ambient::HINT,
        ]
        .concat();
        let detail = Detail::new(message);
        Self::MissingCredentials { detail }
    }

    pub(crate) fn streaming_required(message: &'static str) -> Self {
        let detail = Detail::new(message);
        Self::StreamingRequired { detail }
    }

    pub(crate) fn invalid_header_value(name: &str) -> Self {
        InvalidHeader::value(name).into()
    }

    pub(crate) fn invalid_path_param(name: &str, segment: &str) -> Self {
        let message = if segment.is_empty() {
            format!("empty path parameter `{name}`: the value is empty or starts with `;`")
        } else {
            format!(
                "path parameter `{name}` is the dot segment `{segment}`, which would change the path"
            )
        };
        Self::InvalidPathParam {
            name: name.to_owned(),
            detail: Detail::new(message),
        }
    }

    pub(crate) fn invalid_url(url: &str, reason: &str) -> Self {
        let detail = Detail::new(invalid_url(url, reason));
        Self::InvalidUrl { detail }
    }

    pub(crate) fn invalid_body(source: serde_json::Error) -> Self {
        let message = format!("could not serialize the request body: {source}");
        let detail = Detail::new(message).caused_by(Arc::new(source));
        Self::InvalidBody { detail }
    }

    pub(crate) fn invalid_media_type(filename: &str) -> Self {
        let message =
            format!("invalid media type for upload {filename:?}: it contains control characters");
        Self::InvalidMediaType {
            filename: filename.to_owned(),
            detail: Detail::new(message),
        }
    }

    pub(crate) fn upload_aborted(aborted: &Aborted) -> Self {
        let detail = Detail::new(aborted.to_string());
        match aborted {
            Aborted::Length(mismatch) => Self::UploadLengthMismatch {
                filename: mismatch.filename.clone(),
                detail,
            },
            Aborted::Read { filename, error } => Self::UploadRead {
                filename: filename.clone(),
                detail: detail.caused_by(error.clone()),
            },
        }
    }

    pub(crate) fn invalid_use(message: impl Into<Cow<'static, str>>) -> Self {
        let detail = Detail::new(message);
        Self::InvalidUse { detail }
    }

    pub(crate) fn too_many_redirects(limit: u32, location: &str) -> Self {
        let location = escape_controls(location.to_owned());
        let plural = if limit == 1 { "" } else { "s" };
        let message = format!(
            "too many redirects: gave up after {limit} redirect{plural}; did not follow the one to {location}"
        );
        let detail = Detail::new(message);
        Self::TooManyRedirects { limit, detail }
    }

    pub(crate) fn insecure_redirect(location: &str) -> Self {
        let location = escape_controls(location.to_owned());
        let message = format!("refused to follow a redirect from https to insecure {location}");
        let detail = Detail::new(message);
        Self::InsecureRedirect { detail }
    }
}

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{error::Error as StdError, fmt, path::PathBuf, sync::Arc};

use http::StatusCode;

use crate::{Error, ErrorType, error::RequestError};

mod code;
mod detail;

pub use code::OAuthErrorCode;
pub(super) use detail::Detail;

/// A failure to obtain an access token from a [profile](super::profiles) or a
/// [workload identity](super::WorkloadIdentity).
///
/// A call that cannot get a token returns [`CallError::Request`](crate::CallError::Request). If
/// a client cannot be built from a profile, `build` returns a [`ConfigError`](crate::ConfigError),
/// which converts into [`Error::Config`]. If the cause is a `SignInError`,
/// [`Error::downcast_ref`] (or
/// [`CallError::downcast_ref`](crate::CallError::downcast_ref)) returns it:
///
/// ```
/// use anthropic::{
///     Error,
///     credentials::{OAuthErrorCode, SignInError},
/// };
///
/// fn refresh_token_was_rejected(error: &Error) -> bool {
///     matches!(
///         error.downcast_ref(),
///         Some(SignInError::ErrorResponse { code: Some(OAuthErrorCode::InvalidGrant), .. })
///     )
/// }
/// ```
#[derive(Clone)]
#[doc(alias("WorkloadIdentityError", "OAuthError"))]
#[non_exhaustive]
pub enum SignInError {
    /// No profile has this name.
    #[non_exhaustive]
    ProfileNotFound {
        /// The name of the profile.
        name: String,
        #[doc(hidden)]
        detail: Detail,
    },
    /// A profile is unreadable or invalid, the base URL is invalid or not https, or an environment
    /// variable is missing or invalid.
    #[non_exhaustive]
    Config {
        #[doc(hidden)]
        detail: Detail,
    },
    /// The identity token of a workload identity is unavailable or empty.
    #[non_exhaustive]
    IdentityToken {
        /// The path of the token's [file](super::IdentityToken::file), if it has one.
        path: Option<PathBuf>,
        #[doc(hidden)]
        detail: Detail,
    },
    /// A credentials file cannot be read or written, or has no valid token.
    #[non_exhaustive]
    CredentialsFile {
        /// The path of the file.
        path: PathBuf,
        #[doc(hidden)]
        detail: Detail,
    },
    /// The OAuth token endpoint, which issues access tokens, responded with an error.
    #[non_exhaustive]
    ErrorResponse {
        /// The HTTP status.
        status: StatusCode,
        /// The type of the error, if the response is an API error, such as
        /// [`ErrorType::Authentication`] for a rejected identity token.
        error_type: Option<ErrorType>,
        /// The code of the error, if the response is an OAuth error, such as
        /// [`OAuthErrorCode::InvalidGrant`] for an invalid refresh token.
        code: Option<OAuthErrorCode>,
        /// The description of the error.
        description: Option<String>,
        /// A link to a page about the error.
        uri: Option<String>,
        #[doc(hidden)]
        detail: Detail,
    },
    /// The token endpoint's response is too large or has no valid access token.
    #[non_exhaustive]
    InvalidResponse {
        #[doc(hidden)]
        detail: Detail,
    },
    /// The token request got no complete response, for example because of a timeout or a
    /// network error.
    #[non_exhaustive]
    NoResponse {
        #[doc(hidden)]
        detail: Detail,
    },
}

impl SignInError {
    /// Returns whether a retry may succeed and is safe.
    ///
    /// These failures are retryable:
    ///
    /// - No connection to the OAuth token endpoint could be made.
    /// - The token endpoint responded with 429.
    /// - Fetching the identity token failed with a retryable [`Error`].
    /// - A refresh failed without being rejected, and the credentials file now has another
    ///   refresh token.
    /// - A refresh token was not sent, because another program was writing the credentials file.
    ///
    /// These failures are retryable for a workload identity but not for an
    /// [OAuth login](super::profiles::UserOAuth), whose single-use refresh token the endpoint may
    /// already have invalidated:
    ///
    /// - The token endpoint responded with 408, 409 or a 5xx status.
    /// - The token request timed out or lost its connection after it was sent.
    #[must_use]
    pub fn is_retryable(&self) -> bool {
        self.parts().1.retryable
    }

    /// Returns whether the token request timed out, or fetching the identity token failed with an
    /// [`Error`] that is a [timeout](Error::is_timeout).
    #[must_use]
    pub fn is_timeout(&self) -> bool {
        self.parts().1.timed_out
    }

    /// Returns the request id of the token endpoint's response, if there was one.
    ///
    /// Returns `None` if the request id contains the identity token.
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        self.parts().1.request_id.as_deref()
    }
}

impl fmt::Display for SignInError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.parts().1.message)
    }
}

impl fmt::Debug for SignInError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (variant, detail) = self.parts();
        f.debug_struct(variant)
            .field("message", &detail.message)
            .finish_non_exhaustive()
    }
}

impl StdError for SignInError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        crate::error::source_after(&self.to_string(), self.cause()?)
    }
}

impl From<SignInError> for Error {
    fn from(error: SignInError) -> Self {
        match error {
            SignInError::ProfileNotFound { .. } | SignInError::Config { .. } => {
                error.into_config_error().into()
            }
            _ => RequestError::no_token(Arc::new(error)).into(),
        }
    }
}

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Cow, error::Error as StdError, fmt, sync::Arc};

use super::{InvalidHeader, invalid_url, repr::Detail};
use crate::transport::BoxError;

/// An error from building a client.
///
/// It is returned, for example, by [`ClientBuilder::build`](crate::ClientBuilder::build) and
/// [`Client::from_env`](crate::Client::from_env), and converts into [`Error`](crate::Error).
#[derive(Clone)]
#[non_exhaustive]
pub enum ConfigError {
    /// More than one credential was set in code. The message names the builder methods.
    ///
    /// To send a second credential in another header, use
    /// [`ClientBuilder::default_header`](crate::ClientBuilder::default_header).
    #[non_exhaustive]
    ConflictingCredentials {
        #[doc(hidden)]
        detail: Detail,
    },
    /// The builder looked up credentials, for example because it was created with
    /// [`ClientBuilder::from_env`](crate::ClientBuilder::from_env), and they cannot be used. The
    /// message says where the builder looked and what is wrong.
    #[non_exhaustive]
    Credentials {
        #[doc(hidden)]
        detail: Detail,
    },
    /// The client is configured for a cloud platform, and the credential cannot be sent to it.
    /// Either the platform does not accept this type of credential, or the credential was set on a
    /// [`ClientBuilder`](crate::ClientBuilder) instead of the platform's builder. The message says
    /// how the platform authenticates.
    /// See [`platforms`](crate::platforms) for the clients that use a cloud platform.
    #[non_exhaustive]
    UnsupportedCredentials {
        #[doc(hidden)]
        detail: Detail,
    },
    /// A required setting was neither set on the builder nor found elsewhere, such as in the
    /// environment. The message says how to set it.
    #[non_exhaustive]
    MissingSetting {
        #[doc(hidden)]
        detail: Detail,
    },
    /// A setting has an invalid value.
    #[non_exhaustive]
    InvalidSetting {
        #[doc(hidden)]
        detail: Detail,
    },
    /// The name of a default header is not allowed in HTTP.
    #[non_exhaustive]
    InvalidHeaderName {
        #[doc(hidden)]
        detail: Detail,
    },
    /// The value of a default header is not allowed in HTTP, such as a value with a line break, or
    /// is not UTF-8.
    #[non_exhaustive]
    InvalidHeaderValue {
        /// The name of the header.
        name: String,
        #[doc(hidden)]
        detail: Detail,
    },
    /// The base URL or the proxy URL is invalid. A base URL must use `http` or `https` and must not
    /// contain `user:password@`.
    #[non_exhaustive]
    InvalidUrl {
        #[doc(hidden)]
        detail: Detail,
    },
    /// Two settings conflict. The message names them.
    #[non_exhaustive]
    ConflictingSettings {
        #[doc(hidden)]
        detail: Detail,
    },
    /// The HTTP client could not be created, for example because the base URL uses `https` and no
    /// TLS Cargo feature is enabled.
    #[non_exhaustive]
    Transport {
        #[doc(hidden)]
        detail: Detail,
    },
}

impl ConfigError {
    /// Returns the first cause of type `T`. See
    /// [`CallError::downcast_ref`](crate::CallError::downcast_ref).
    #[must_use]
    pub fn downcast_ref<T: StdError + 'static>(&self) -> Option<&T> {
        super::Part::Config(self).downcast_ref()
    }

    /// Returns the name of the variant, and the message with the cause.
    fn parts(&self) -> (&'static str, &Detail) {
        match self {
            Self::ConflictingCredentials { detail, .. } => ("ConflictingCredentials", detail),
            Self::Credentials { detail, .. } => ("Credentials", detail),
            Self::UnsupportedCredentials { detail, .. } => ("UnsupportedCredentials", detail),
            Self::MissingSetting { detail, .. } => ("MissingSetting", detail),
            Self::InvalidSetting { detail, .. } => ("InvalidSetting", detail),
            Self::InvalidHeaderName { detail, .. } => ("InvalidHeaderName", detail),
            Self::InvalidHeaderValue { detail, .. } => ("InvalidHeaderValue", detail),
            Self::InvalidUrl { detail, .. } => ("InvalidUrl", detail),
            Self::ConflictingSettings { detail, .. } => ("ConflictingSettings", detail),
            Self::Transport { detail, .. } => ("Transport", detail),
        }
    }

    pub(crate) fn variant(&self) -> &'static str {
        self.parts().0
    }

    pub(super) fn cause(&self) -> Option<&(dyn StdError + 'static)> {
        self.parts().1.cause()
    }
}

impl From<InvalidHeader> for ConfigError {
    fn from(invalid: InvalidHeader) -> Self {
        let (name, detail) = invalid.into_parts();
        match name {
            Some(name) => Self::InvalidHeaderValue { name, detail },
            None => Self::InvalidHeaderName { detail },
        }
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.parts().1.message())
    }
}

impl fmt::Debug for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (variant, detail) = self.parts();
        if let Self::Credentials { .. } = self {
            return detail.debug_as_text(variant, f);
        }
        detail.debug(variant, f)
    }
}

impl StdError for ConfigError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        self.parts().1.source()
    }
}

impl ConfigError {
    pub(crate) fn conflicting_credentials(setters: &[&str]) -> Self {
        let message = format!(
            "more than one credential was set (by ClientBuilder::{}); set only one",
            setters.join(" and ClientBuilder::")
        );
        let detail = Detail::new(message);
        Self::ConflictingCredentials { detail }
    }

    pub(crate) fn credentials(message: String, source: impl Into<BoxError>) -> Self {
        let detail = Detail::new(message).caused_by(Arc::from(source.into()));
        Self::Credentials { detail }
    }

    pub(crate) fn unsupported_credentials(
        setter: &str,
        host: &dyn crate::host::PlatformConfig,
    ) -> Self {
        let message = format!(
            "ClientBuilder::{setter} is not supported with {}, which authenticates with {}",
            host.label(),
            host.authentication()
        );
        let detail = Detail::new(message);
        Self::UnsupportedCredentials { detail }
    }

    #[allow(dead_code, reason = "only optional hosts use it")]
    pub(crate) fn missing_setting(message: impl Into<Cow<'static, str>>) -> Self {
        let detail = Detail::new(message);
        Self::MissingSetting { detail }
    }

    pub(crate) fn invalid_setting(message: impl Into<Cow<'static, str>>) -> Self {
        let detail = Detail::new(message);
        Self::InvalidSetting { detail }
    }

    pub(crate) fn invalid_url(url: &str, reason: &str) -> Self {
        let detail = Detail::new(invalid_url(url, reason));
        Self::InvalidUrl { detail }
    }

    /// The message omits the URL, because an invalid URL cannot be redacted reliably.
    #[cfg(all(feature = "reqwest", not(target_family = "wasm")))]
    pub(crate) fn invalid_proxy() -> Self {
        let message = "invalid proxy URL: ClientBuilder::proxy accepts an http, https, socks4 or socks5 URL with a host, such as http://proxy.example.com:8080";
        let detail = Detail::new(message);
        Self::InvalidUrl { detail }
    }

    pub(crate) fn proxy_unused() -> Self {
        let message = "ClientBuilder::proxy and no_proxy apply only to the default HTTP client; configure the proxy on your custom HTTP client instead";
        let detail = Detail::new(message);
        Self::ConflictingSettings { detail }
    }

    #[cfg(all(feature = "reqwest", not(target_family = "wasm")))]
    pub(crate) fn transport(source: BoxError) -> Self {
        // reqwest's own message is only "builder error".
        let message = format!(
            "could not create the HTTP client: {}",
            super::root_cause(&*source)
        );
        let detail = Detail::new(message).caused_by(Arc::from(source));
        Self::Transport { detail }
    }
}

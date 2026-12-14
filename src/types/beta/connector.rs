// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The organization enabled this connector earlier and has since removed it, and only an owner in claude.ai
/// can enable it again, which approves the Connector Request.
///
/// On the wire: a JSON object with `"error_code": "connector_previously_removed"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "connector_previously_removed"))]
#[non_exhaustive]
pub struct BetaConnectorPreviouslyRemovedErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaConnectorPreviouslyRemovedErrorDetails {
    /// Returns the `error_code` field. It is normally `connector_previously_removed`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// Enabling the connector needs input that only claude.ai's settings can take, so it cannot be enabled
/// through this API. An owner who enables it in claude.ai approves the Connector Request.
///
/// On the wire: a JSON object with `"error_code": "connector_requires_setup"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "connector_requires_setup"))]
#[non_exhaustive]
pub struct BetaConnectorRequiresSetupErrorDetails {
    /// The input the connector needs: `url_choice`, a choice of URL; `organization_url`, an organization-specific
    /// URL; `oauth_client`, the organization's own OAuth client; `install_settings`, a choice of sign-in
    /// method or other install settings; `publisher_confirmation`, an owner's confirmation of its unverified
    /// publisher; `owner_account`, a signed-in owner's account. Values may be added, and any value means
    /// that an owner must enable the connector in claude.ai.
    pub setup: BetaConnectorRequiresSetupErrorDetailsSetup,
    pub(crate) rest: Rest,
}

impl BetaConnectorRequiresSetupErrorDetails {
    /// Returns the `error_code` field. It is normally `connector_requires_setup`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The input the connector needs: `url_choice`, a choice of URL; `organization_url`, an organization-specific
/// URL; `oauth_client`, the organization's own OAuth client; `install_settings`, a choice of sign-in
/// method or other install settings; `publisher_confirmation`, an owner's confirmation of its unverified
/// publisher; `owner_account`, a signed-in owner's account. Values may be added, and any value means
/// that an owner must enable the connector in claude.ai.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaConnectorRequiresSetupErrorDetailsSetup {
    /// Wire value: `install_settings`.
    InstallSettings,
    /// Wire value: `oauth_client`.
    OAuthClient,
    /// Wire value: `organization_url`.
    OrganizationUrl,
    /// Wire value: `owner_account`.
    OwnerAccount,
    /// Wire value: `publisher_confirmation`.
    PublisherConfirmation,
    /// Wire value: `url_choice`.
    UrlChoice,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaConnectorRequiresSetupErrorDetailsSetup {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::InstallSettings => "install_settings",
            Self::OAuthClient => "oauth_client",
            Self::OrganizationUrl => "organization_url",
            Self::OwnerAccount => "owner_account",
            Self::PublisherConfirmation => "publisher_confirmation",
            Self::UrlChoice => "url_choice",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "install_settings",
            "oauth_client",
            "organization_url",
            "owner_account",
            "publisher_confirmation",
            "url_choice",
        ]
    }

    /// Converts any string. One that is not among the [`values`](Self::values), such as a value
    /// that is newer than this version of the SDK, becomes `Unknown` and serializes unchanged.
    #[inline]
    #[must_use]
    pub fn from_raw(text: impl AsRef<str>) -> Self {
        let text = text.as_ref();
        Self::known(text).unwrap_or_else(|| Self::Unknown(UnknownValue::new(text.to_owned())))
    }

    #[inline]
    fn known(text: &str) -> Option<Self> {
        match text {
            "install_settings" => Some(Self::InstallSettings),
            "oauth_client" => Some(Self::OAuthClient),
            "organization_url" => Some(Self::OrganizationUrl),
            "owner_account" => Some(Self::OwnerAccount),
            "publisher_confirmation" => Some(Self::PublisherConfirmation),
            "url_choice" => Some(Self::UrlChoice),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaConnectorRequiresSetupErrorDetailsSetup {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaConnectorRequiresSetupErrorDetailsSetup {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaConnectorRequiresSetupErrorDetailsSetup {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaConnectorRequiresSetupErrorDetailsSetup {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaConnectorRequiresSetupErrorDetailsSetup {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaConnectorRequiresSetupErrorDetailsSetup {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The connector cannot be enabled for the organization, through this API or in claude.ai: for example,
/// the connector directory no longer lists it or does not offer it to the organization. Deny the Connector
/// Request so that the members waiting on it are answered.
///
/// On the wire: a JSON object with `"error_code": "connector_unavailable"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "connector_unavailable"))]
#[non_exhaustive]
pub struct BetaConnectorUnavailableErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaConnectorUnavailableErrorDetails {
    /// Returns the `error_code` field. It is normally `connector_unavailable`, but a newer version of
    /// the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The Connector Request is already approved and no member is waiting on it, so it cannot be denied.
/// Set a Connector Request Block if members should not be able to ask for the connector again.
///
/// On the wire: a JSON object with `"error_code": "connector_request_approved"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "connector_request_approved"))]
#[non_exhaustive]
pub struct BetaConnectorRequestApprovedErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaConnectorRequestApprovedErrorDetails {
    /// Returns the `error_code` field. It is normally `connector_request_approved`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The Connector Request was denied and no member is waiting on it, so it cannot be approved. Enable
/// the connector in claude.ai's settings, or remove any Connector Request Block and approve after a member
/// asks again.
///
/// On the wire: a JSON object with `"error_code": "connector_request_denied"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "connector_request_denied"))]
#[non_exhaustive]
pub struct BetaConnectorRequestDeniedErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaConnectorRequestDeniedErrorDetails {
    /// Returns the `error_code` field. It is normally `connector_request_denied`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

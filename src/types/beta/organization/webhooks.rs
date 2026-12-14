// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, marker::PhantomData};

use serde_json::Value;
use wire_derive::{Object, StringEnum};

use crate::{
    IntoParams, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{UnknownValue, beta::AnthropicBeta},
    wire::{Rest, Wire},
};

/// A deleted organization webhook endpoint.
///
/// On the wire: a JSON object with `"type": "webhook_endpoint_deleted"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "webhook_endpoint_deleted")]
#[non_exhaustive]
pub struct BetaDeletedOrganizationWebhookEndpoint {
    /// ID of the deleted webhook endpoint.
    #[deprecated(note = "Use `webhook_endpoint_id` instead; `id` always has the same value.")]
    pub id: String,
    /// ID of the deleted webhook endpoint.
    pub webhook_endpoint_id: String,
    pub(crate) rest: Rest,
}

impl BetaDeletedOrganizationWebhookEndpoint {
    /// Returns the id of the request that produced this value. Include it when you report a
    /// problem with the request.
    ///
    /// Returns `None` if the response had no request id, or if the value is not the result of an
    /// API method. Examples are a value that you built or deserialized yourself, the result of a
    /// custom request, and a value nested inside a response.
    #[inline]
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?.request_id.as_deref()
    }

    /// Returns the `anthropic-workspace-id` header of the response that this value came from.
    #[doc(alias = "workspace_id")]
    #[inline]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?
            .request_workspace_id
            .as_deref()
    }
}

/// A new organization webhook endpoint, with its signing secret.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaNewOrganizationWebhookEndpoint {
    /// ID of the webhook endpoint.
    pub id: String,
    /// When the endpoint was created, in RFC 3339 format.
    pub created_at: Timestamp,
    /// Notes about the endpoint. An empty string when none were given.
    pub description: String,
    /// Why Anthropic disabled the endpoint automatically. An empty string when the endpoint is enabled,
    /// or when you disabled it.
    pub disabled_reason: String,
    /// The event types delivered to the endpoint.
    pub enabled_events: Vec<BetaNewOrganizationWebhookEndpointEnabledEvent>,
    /// A short label for the endpoint. An empty string when none was given.
    pub name: String,
    /// The secret Anthropic signs deliveries to the endpoint with (prefix `whsec_`). No other response
    /// returns it, so store it now. To replace it, regenerate the signing secret.
    #[wire(secret)]
    pub signing_secret: String,
    /// Whether deliveries are sent to the endpoint.
    pub state: BetaOrganizationWebhookEndpointState,
    /// When the endpoint was last changed, in RFC 3339 format.
    pub updated_at: Timestamp,
    /// The HTTPS URL that deliveries are sent to.
    #[wire(secret)]
    pub url: String,
    pub(crate) rest: Rest,
}

impl BetaNewOrganizationWebhookEndpoint {
    /// Returns the id of the request that produced this value. Include it when you report a
    /// problem with the request.
    ///
    /// Returns `None` if the response had no request id, or if the value is not the result of an
    /// API method. Examples are a value that you built or deserialized yourself, the result of a
    /// custom request, and a value nested inside a response.
    #[inline]
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?.request_id.as_deref()
    }

    /// Returns the `anthropic-workspace-id` header of the response that this value came from.
    #[doc(alias = "workspace_id")]
    #[inline]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?
            .request_workspace_id
            .as_deref()
    }
}

/// The element type of the [`BetaNewOrganizationWebhookEndpoint::enabled_events`] field.
///
/// [`BetaNewOrganizationWebhookEndpoint::enabled_events`]: field@crate::types::beta::organization::webhooks::BetaNewOrganizationWebhookEndpoint::enabled_events
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaNewOrganizationWebhookEndpointEnabledEvent {
    /// Wire value: `external_key.failed`.
    ExternalKeyFailed,
    /// Wire value: `external_key.recovered`.
    ExternalKeyRecovered,
    /// Wire value: `external_storage.failed`.
    ExternalStorageFailed,
    /// Wire value: `external_storage.recovered`.
    ExternalStorageRecovered,
    /// Wire value: `user_profile.enforcement_action_opened`.
    UserProfileEnforcementActionOpened,
    /// Wire value: `user_profile.enforcement_action_resolved`.
    UserProfileEnforcementActionResolved,
    /// Wire value: `user_profile.program_status_updated`.
    UserProfileProgramStatusUpdated,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaNewOrganizationWebhookEndpointEnabledEvent {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::ExternalKeyFailed => "external_key.failed",
            Self::ExternalKeyRecovered => "external_key.recovered",
            Self::ExternalStorageFailed => "external_storage.failed",
            Self::ExternalStorageRecovered => "external_storage.recovered",
            Self::UserProfileEnforcementActionOpened => "user_profile.enforcement_action_opened",
            Self::UserProfileEnforcementActionResolved => {
                "user_profile.enforcement_action_resolved"
            }
            Self::UserProfileProgramStatusUpdated => "user_profile.program_status_updated",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "external_key.failed",
            "external_key.recovered",
            "external_storage.failed",
            "external_storage.recovered",
            "user_profile.enforcement_action_opened",
            "user_profile.enforcement_action_resolved",
            "user_profile.program_status_updated",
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
            "external_key.failed" => Some(Self::ExternalKeyFailed),
            "external_key.recovered" => Some(Self::ExternalKeyRecovered),
            "external_storage.failed" => Some(Self::ExternalStorageFailed),
            "external_storage.recovered" => Some(Self::ExternalStorageRecovered),
            "user_profile.enforcement_action_opened" => {
                Some(Self::UserProfileEnforcementActionOpened)
            }
            "user_profile.enforcement_action_resolved" => {
                Some(Self::UserProfileEnforcementActionResolved)
            }
            "user_profile.program_status_updated" => Some(Self::UserProfileProgramStatusUpdated),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaNewOrganizationWebhookEndpointEnabledEvent {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaNewOrganizationWebhookEndpointEnabledEvent {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaNewOrganizationWebhookEndpointEnabledEvent {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaNewOrganizationWebhookEndpointEnabledEvent {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaNewOrganizationWebhookEndpointEnabledEvent {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaNewOrganizationWebhookEndpointEnabledEvent {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// A webhook endpoint that belongs to the organization rather than to one of its workspaces.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaOrganizationWebhookEndpoint {
    /// ID of the webhook endpoint.
    pub id: String,
    /// When the endpoint was created, in RFC 3339 format.
    pub created_at: Timestamp,
    /// Notes about the endpoint. An empty string when none were given.
    pub description: String,
    /// Why Anthropic disabled the endpoint automatically. An empty string when the endpoint is enabled,
    /// or when you disabled it.
    pub disabled_reason: String,
    /// The event types delivered to the endpoint.
    pub enabled_events: Vec<BetaOrganizationWebhookEndpointEnabledEvent>,
    /// A short label for the endpoint. An empty string when none was given.
    pub name: String,
    /// Whether deliveries are sent to the endpoint.
    pub state: BetaOrganizationWebhookEndpointState,
    /// When the endpoint was last changed, in RFC 3339 format.
    pub updated_at: Timestamp,
    /// The HTTPS URL that deliveries are sent to.
    #[wire(secret)]
    pub url: String,
    pub(crate) rest: Rest,
}

impl BetaOrganizationWebhookEndpoint {
    /// Returns the id of the request that produced this value. Include it when you report a
    /// problem with the request.
    ///
    /// Returns `None` if the response had no request id, or if the value is not the result of an
    /// API method. Examples are a value that you built or deserialized yourself, the result of a
    /// custom request, and a value nested inside a response.
    #[inline]
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?.request_id.as_deref()
    }

    /// Returns the `anthropic-workspace-id` header of the response that this value came from.
    #[doc(alias = "workspace_id")]
    #[inline]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?
            .request_workspace_id
            .as_deref()
    }
}

/// The element type of the [`BetaOrganizationWebhookEndpoint::enabled_events`] field.
///
/// [`BetaOrganizationWebhookEndpoint::enabled_events`]: field@crate::types::beta::organization::webhooks::BetaOrganizationWebhookEndpoint::enabled_events
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaOrganizationWebhookEndpointEnabledEvent {
    /// Wire value: `external_key.failed`.
    ExternalKeyFailed,
    /// Wire value: `external_key.recovered`.
    ExternalKeyRecovered,
    /// Wire value: `external_storage.failed`.
    ExternalStorageFailed,
    /// Wire value: `external_storage.recovered`.
    ExternalStorageRecovered,
    /// Wire value: `user_profile.enforcement_action_opened`.
    UserProfileEnforcementActionOpened,
    /// Wire value: `user_profile.enforcement_action_resolved`.
    UserProfileEnforcementActionResolved,
    /// Wire value: `user_profile.program_status_updated`.
    UserProfileProgramStatusUpdated,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaOrganizationWebhookEndpointEnabledEvent {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::ExternalKeyFailed => "external_key.failed",
            Self::ExternalKeyRecovered => "external_key.recovered",
            Self::ExternalStorageFailed => "external_storage.failed",
            Self::ExternalStorageRecovered => "external_storage.recovered",
            Self::UserProfileEnforcementActionOpened => "user_profile.enforcement_action_opened",
            Self::UserProfileEnforcementActionResolved => {
                "user_profile.enforcement_action_resolved"
            }
            Self::UserProfileProgramStatusUpdated => "user_profile.program_status_updated",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "external_key.failed",
            "external_key.recovered",
            "external_storage.failed",
            "external_storage.recovered",
            "user_profile.enforcement_action_opened",
            "user_profile.enforcement_action_resolved",
            "user_profile.program_status_updated",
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
            "external_key.failed" => Some(Self::ExternalKeyFailed),
            "external_key.recovered" => Some(Self::ExternalKeyRecovered),
            "external_storage.failed" => Some(Self::ExternalStorageFailed),
            "external_storage.recovered" => Some(Self::ExternalStorageRecovered),
            "user_profile.enforcement_action_opened" => {
                Some(Self::UserProfileEnforcementActionOpened)
            }
            "user_profile.enforcement_action_resolved" => {
                Some(Self::UserProfileEnforcementActionResolved)
            }
            "user_profile.program_status_updated" => Some(Self::UserProfileProgramStatusUpdated),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaOrganizationWebhookEndpointEnabledEvent {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaOrganizationWebhookEndpointEnabledEvent {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaOrganizationWebhookEndpointEnabledEvent {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaOrganizationWebhookEndpointEnabledEvent {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaOrganizationWebhookEndpointEnabledEvent {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaOrganizationWebhookEndpointEnabledEvent {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// An organization webhook endpoint's new signing secret.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaOrganizationWebhookEndpointSigningSecret {
    /// The new signing secret. Deliveries are signed with it from now on, and no other response returns it.
    #[wire(secret)]
    pub signing_secret: String,
    pub(crate) rest: Rest,
}

impl BetaOrganizationWebhookEndpointSigningSecret {
    /// Returns the id of the request that produced this value. Include it when you report a
    /// problem with the request.
    ///
    /// Returns `None` if the response had no request id, or if the value is not the result of an
    /// API method. Examples are a value that you built or deserialized yourself, the result of a
    /// custom request, and a value nested inside a response.
    #[inline]
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?.request_id.as_deref()
    }

    /// Returns the `anthropic-workspace-id` header of the response that this value came from.
    #[doc(alias = "workspace_id")]
    #[inline]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?
            .request_workspace_id
            .as_deref()
    }
}

/// Whether deliveries are sent to an organization webhook endpoint.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaOrganizationWebhookEndpointState {
    /// Wire value: `disabled`.
    Disabled,
    /// Wire value: `enabled`.
    Enabled,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaOrganizationWebhookEndpointState {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Disabled => "disabled",
            Self::Enabled => "enabled",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["disabled", "enabled"]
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
            "disabled" => Some(Self::Disabled),
            "enabled" => Some(Self::Enabled),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaOrganizationWebhookEndpointState {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaOrganizationWebhookEndpointState {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaOrganizationWebhookEndpointState {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaOrganizationWebhookEndpointState {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaOrganizationWebhookEndpointState {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaOrganizationWebhookEndpointState {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The element type of the `enabled_events` parameter of [`WebhookCreateParams`].
///
/// [`WebhookCreateParams`]: crate::types::beta::organization::webhooks::WebhookCreateParams
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum WebhookCreateEnabledEvent {
    /// Wire value: `external_key.failed`.
    ExternalKeyFailed,
    /// Wire value: `external_key.recovered`.
    ExternalKeyRecovered,
    /// Wire value: `external_storage.failed`.
    ExternalStorageFailed,
    /// Wire value: `external_storage.recovered`.
    ExternalStorageRecovered,
    /// Wire value: `user_profile.enforcement_action_opened`.
    UserProfileEnforcementActionOpened,
    /// Wire value: `user_profile.enforcement_action_resolved`.
    UserProfileEnforcementActionResolved,
    /// Wire value: `user_profile.program_status_updated`.
    UserProfileProgramStatusUpdated,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl WebhookCreateEnabledEvent {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::ExternalKeyFailed => "external_key.failed",
            Self::ExternalKeyRecovered => "external_key.recovered",
            Self::ExternalStorageFailed => "external_storage.failed",
            Self::ExternalStorageRecovered => "external_storage.recovered",
            Self::UserProfileEnforcementActionOpened => "user_profile.enforcement_action_opened",
            Self::UserProfileEnforcementActionResolved => {
                "user_profile.enforcement_action_resolved"
            }
            Self::UserProfileProgramStatusUpdated => "user_profile.program_status_updated",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "external_key.failed",
            "external_key.recovered",
            "external_storage.failed",
            "external_storage.recovered",
            "user_profile.enforcement_action_opened",
            "user_profile.enforcement_action_resolved",
            "user_profile.program_status_updated",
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
            "external_key.failed" => Some(Self::ExternalKeyFailed),
            "external_key.recovered" => Some(Self::ExternalKeyRecovered),
            "external_storage.failed" => Some(Self::ExternalStorageFailed),
            "external_storage.recovered" => Some(Self::ExternalStorageRecovered),
            "user_profile.enforcement_action_opened" => {
                Some(Self::UserProfileEnforcementActionOpened)
            }
            "user_profile.enforcement_action_resolved" => {
                Some(Self::UserProfileEnforcementActionResolved)
            }
            "user_profile.program_status_updated" => Some(Self::UserProfileProgramStatusUpdated),
            _ => None,
        }
    }
}

impl TryFrom<&str> for WebhookCreateEnabledEvent {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for WebhookCreateEnabledEvent {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for WebhookCreateEnabledEvent {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for WebhookCreateEnabledEvent {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for WebhookCreateEnabledEvent {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for WebhookCreateEnabledEvent {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Parameters for [`Webhooks::create`](crate::resources::beta::organization::webhooks::Webhooks::create).
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. Unknown keys in deserialized JSON are kept and sent
/// with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct WebhookCreateParams {
    /// The event types to deliver to the endpoint. Must list at least one.
    pub enabled_events: Vec<WebhookCreateEnabledEvent>,
    /// The HTTPS URL that deliveries are sent to.
    #[wire(secret)]
    pub url: String,
    /// Notes about the endpoint.
    pub description: Option<String>,
    /// A short label for the endpoint.
    pub name: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `webhooks-2026-10-07`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl WebhookCreateParams {
    /// The event types to deliver to the endpoint. Must list at least one.
    #[must_use]
    pub fn enabled_events(
        mut self,
        value: impl IntoIterator<Item = impl Into<WebhookCreateEnabledEvent>>,
    ) -> Self {
        self.enabled_events = value.into_iter().map(Into::into).collect();
        self.rest.reset(Self::SHAPE, "enabled_events");
        self
    }

    /// The HTTPS URL that deliveries are sent to.
    #[must_use]
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = value.into();
        self.rest.reset(Self::SHAPE, "url");
        self
    }

    /// Notes about the endpoint.
    #[must_use]
    pub fn description(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.description = value.into_option();
        self
    }

    /// A short label for the endpoint.
    #[must_use]
    pub fn name(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.name = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `webhooks-2026-10-07`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`enabled_events`](field@Self::enabled_events).
    #[must_use]
    pub fn add_enabled_event(mut self, value: impl Into<WebhookCreateEnabledEvent>) -> Self {
        self.enabled_events.push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// A builder for [`WebhookCreateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `enabled_events`
/// - `url`
#[must_use]
pub struct WebhookCreateParamsBuilder<_S>(WebhookCreateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum enabled_events {}

    #[derive(Debug)]
    pub enum url {}

    impl WebhookCreateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](WebhookCreateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> WebhookCreateParamsBuilder<(Unset<enabled_events>, Unset<url>)> {
            let blank = Self {
                enabled_events: Wire::empty(),
                url: Wire::empty(),
                description: Wire::empty(),
                name: Wire::empty(),
                betas: Wire::empty(),
                rest: Rest::NONE,
            };
            WebhookCreateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> WebhookCreateParamsBuilder<(_S1, _S2)> {
    /// The event types to deliver to the endpoint. Must list at least one.
    #[inline]
    pub fn enabled_events(
        mut self,
        value: impl IntoIterator<Item = impl Into<WebhookCreateEnabledEvent>>,
    ) -> WebhookCreateParamsBuilder<(Set, _S2)> {
        self.0 = self.0.enabled_events(value);
        WebhookCreateParamsBuilder(self.0, PhantomData)
    }

    /// The HTTPS URL that deliveries are sent to.
    #[inline]
    pub fn url(mut self, value: impl Into<String>) -> WebhookCreateParamsBuilder<(_S1, Set)> {
        self.0 = self.0.url(value);
        WebhookCreateParamsBuilder(self.0, PhantomData)
    }

    /// Appends to [`enabled_events`](field@WebhookCreateParams::enabled_events).
    #[inline]
    pub fn add_enabled_event(
        mut self,
        value: impl Into<WebhookCreateEnabledEvent>,
    ) -> WebhookCreateParamsBuilder<(Set, _S2)> {
        self.0 = self.0.add_enabled_event(value);
        WebhookCreateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> WebhookCreateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> WebhookCreateParamsBuilder<_S> {
    /// Notes about the endpoint.
    #[inline]
    pub fn description(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.description(value);
        self
    }

    /// A short label for the endpoint.
    #[inline]
    pub fn name(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.name(value);
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `webhooks-2026-10-07`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@WebhookCreateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`WebhookCreateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for WebhookCreateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for WebhookCreateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("WebhookCreateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Webhooks::retrieve`](crate::resources::beta::organization::webhooks::Webhooks::retrieve).
///
/// `webhook_endpoint_id` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WebhookRetrieveParams {
    /// ID of the webhook endpoint.
    pub webhook_endpoint_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `webhooks-2026-10-07`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl WebhookRetrieveParams {
    /// Creates the params from the required `webhook_endpoint_id`.
    #[must_use]
    pub fn new(webhook_endpoint_id: impl Into<String>) -> Self {
        Self {
            webhook_endpoint_id: webhook_endpoint_id.into(),
            betas: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `webhooks-2026-10-07`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<WebhookRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<WebhookRetrieveParams> {
        WebhookRetrieveParams::new(self)
    }
}

impl IntoParams<WebhookRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<WebhookRetrieveParams> {
        WebhookRetrieveParams::new(self)
    }
}

impl IntoParams<WebhookRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<WebhookRetrieveParams> {
        WebhookRetrieveParams::new(self)
    }
}

/// The element type of the `enabled_events` parameter of [`WebhookUpdateParams`].
///
/// [`WebhookUpdateParams`]: crate::types::beta::organization::webhooks::WebhookUpdateParams
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum WebhookUpdateEnabledEvent {
    /// Wire value: `external_key.failed`.
    ExternalKeyFailed,
    /// Wire value: `external_key.recovered`.
    ExternalKeyRecovered,
    /// Wire value: `external_storage.failed`.
    ExternalStorageFailed,
    /// Wire value: `external_storage.recovered`.
    ExternalStorageRecovered,
    /// Wire value: `user_profile.enforcement_action_opened`.
    UserProfileEnforcementActionOpened,
    /// Wire value: `user_profile.enforcement_action_resolved`.
    UserProfileEnforcementActionResolved,
    /// Wire value: `user_profile.program_status_updated`.
    UserProfileProgramStatusUpdated,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl WebhookUpdateEnabledEvent {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::ExternalKeyFailed => "external_key.failed",
            Self::ExternalKeyRecovered => "external_key.recovered",
            Self::ExternalStorageFailed => "external_storage.failed",
            Self::ExternalStorageRecovered => "external_storage.recovered",
            Self::UserProfileEnforcementActionOpened => "user_profile.enforcement_action_opened",
            Self::UserProfileEnforcementActionResolved => {
                "user_profile.enforcement_action_resolved"
            }
            Self::UserProfileProgramStatusUpdated => "user_profile.program_status_updated",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "external_key.failed",
            "external_key.recovered",
            "external_storage.failed",
            "external_storage.recovered",
            "user_profile.enforcement_action_opened",
            "user_profile.enforcement_action_resolved",
            "user_profile.program_status_updated",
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
            "external_key.failed" => Some(Self::ExternalKeyFailed),
            "external_key.recovered" => Some(Self::ExternalKeyRecovered),
            "external_storage.failed" => Some(Self::ExternalStorageFailed),
            "external_storage.recovered" => Some(Self::ExternalStorageRecovered),
            "user_profile.enforcement_action_opened" => {
                Some(Self::UserProfileEnforcementActionOpened)
            }
            "user_profile.enforcement_action_resolved" => {
                Some(Self::UserProfileEnforcementActionResolved)
            }
            "user_profile.program_status_updated" => Some(Self::UserProfileProgramStatusUpdated),
            _ => None,
        }
    }
}

impl TryFrom<&str> for WebhookUpdateEnabledEvent {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for WebhookUpdateEnabledEvent {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for WebhookUpdateEnabledEvent {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for WebhookUpdateEnabledEvent {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for WebhookUpdateEnabledEvent {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for WebhookUpdateEnabledEvent {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// `disabled` stops deliveries. `enabled` resumes them and clears `disabled_reason`. Events that happen
/// while the endpoint is disabled are never delivered.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum WebhookUpdateState {
    /// Wire value: `disabled`.
    Disabled,
    /// Wire value: `enabled`.
    Enabled,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl WebhookUpdateState {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Disabled => "disabled",
            Self::Enabled => "enabled",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["disabled", "enabled"]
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
            "disabled" => Some(Self::Disabled),
            "enabled" => Some(Self::Enabled),
            _ => None,
        }
    }
}

impl TryFrom<&str> for WebhookUpdateState {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for WebhookUpdateState {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for WebhookUpdateState {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for WebhookUpdateState {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for WebhookUpdateState {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for WebhookUpdateState {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(WebhookUpdateState);

/// Parameters for [`Webhooks::update`](crate::resources::beta::organization::webhooks::Webhooks::update).
///
/// `webhook_endpoint_id` is the only required value, so the method also accepts it alone: `update("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct WebhookUpdateParams {
    /// ID of the webhook endpoint.
    #[wire(beside)]
    pub webhook_endpoint_id: String,
    /// Notes about the endpoint.
    pub description: Option<String>,
    /// The event types to deliver to the endpoint. Replaces the whole set; an empty list leaves it unchanged.
    pub enabled_events: Option<Vec<WebhookUpdateEnabledEvent>>,
    /// A short label for the endpoint.
    pub name: Option<String>,
    /// `disabled` stops deliveries. `enabled` resumes them and clears `disabled_reason`. Events that
    /// happen while the endpoint is disabled are never delivered.
    pub state: Option<WebhookUpdateState>,
    /// The HTTPS URL that deliveries are sent to.
    #[wire(secret)]
    pub url: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `webhooks-2026-10-07`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl WebhookUpdateParams {
    /// Creates the params from the required `webhook_endpoint_id`.
    #[must_use]
    pub fn new(webhook_endpoint_id: impl Into<String>) -> Self {
        Self {
            webhook_endpoint_id: webhook_endpoint_id.into(),
            description: None,
            enabled_events: None,
            name: None,
            state: None,
            url: None,
            betas: None,
            rest: Rest::NONE,
        }
    }

    /// Notes about the endpoint.
    #[must_use]
    pub fn description(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.description = value.into_option();
        self
    }

    /// The event types to deliver to the endpoint. Replaces the whole set; an empty list leaves it unchanged.
    #[must_use]
    pub fn enabled_events(
        mut self,
        value: impl crate::IntoOption<Vec<WebhookUpdateEnabledEvent>>,
    ) -> Self {
        self.enabled_events = value.into_option();
        self
    }

    /// A short label for the endpoint.
    #[must_use]
    pub fn name(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.name = value.into_option();
        self
    }

    /// `disabled` stops deliveries. `enabled` resumes them and clears `disabled_reason`. Events that
    /// happen while the endpoint is disabled are never delivered.
    #[must_use]
    pub fn state(mut self, value: impl crate::IntoOption<WebhookUpdateState>) -> Self {
        self.state = value.into_option();
        self
    }

    /// The HTTPS URL that deliveries are sent to.
    #[must_use]
    pub fn url(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.url = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `webhooks-2026-10-07`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`enabled_events`](field@Self::enabled_events) in this request.
    ///
    /// The event types to deliver to the endpoint. Replaces the whole set; an empty list leaves it unchanged.
    #[must_use]
    pub fn add_enabled_event(mut self, value: impl Into<WebhookUpdateEnabledEvent>) -> Self {
        self.enabled_events
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<WebhookUpdateParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<WebhookUpdateParams> {
        WebhookUpdateParams::new(self)
    }
}

impl IntoParams<WebhookUpdateParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<WebhookUpdateParams> {
        WebhookUpdateParams::new(self)
    }
}

impl IntoParams<WebhookUpdateParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<WebhookUpdateParams> {
        WebhookUpdateParams::new(self)
    }
}

/// Sort order by `created_at`. Defaults to `desc`, newest first.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum WebhookListOrder {
    /// Wire value: `asc`.
    Asc,
    /// Wire value: `desc`.
    Desc,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl WebhookListOrder {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Asc => "asc",
            Self::Desc => "desc",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["asc", "desc"]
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
            "asc" => Some(Self::Asc),
            "desc" => Some(Self::Desc),
            _ => None,
        }
    }
}

impl TryFrom<&str> for WebhookListOrder {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for WebhookListOrder {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for WebhookListOrder {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for WebhookListOrder {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for WebhookListOrder {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for WebhookListOrder {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(WebhookListOrder);

/// Parameters for [`Webhooks::list`](crate::resources::beta::organization::webhooks::Webhooks::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct WebhookListParams {
    /// ID of the object to use as a cursor for pagination. When provided, returns the page of results
    /// immediately after this object.
    ///
    /// Sent as the `after_id` query parameter.
    pub after_id: Option<String>,
    /// ID of a webhook endpoint to use as a cursor. Returns the first `limit` endpoints that come before
    /// it in list order, not the `limit` endpoints just before it.
    ///
    /// Sent as the `before_id` query parameter.
    pub before_id: Option<String>,
    /// Number of items to return per page, up to `100`. The default, `0`, means `20`.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Sort order by `created_at`. Defaults to `desc`, newest first.
    ///
    /// Sent as the `order` query parameter.
    pub order: Option<WebhookListOrder>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `webhooks-2026-10-07`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl WebhookListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// ID of the object to use as a cursor for pagination. When provided, returns the page of results
    /// immediately after this object.
    #[must_use]
    pub fn after_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.after_id = value.into_option();
        self
    }

    /// ID of a webhook endpoint to use as a cursor. Returns the first `limit` endpoints that come before
    /// it in list order, not the `limit` endpoints just before it.
    #[must_use]
    pub fn before_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.before_id = value.into_option();
        self
    }

    /// Number of items to return per page, up to `100`. The default, `0`, means `20`.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Sort order by `created_at`. Defaults to `desc`, newest first.
    #[must_use]
    pub fn order(mut self, value: impl crate::IntoOption<WebhookListOrder>) -> Self {
        self.order = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `webhooks-2026-10-07`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// Parameters for [`Webhooks::delete`](crate::resources::beta::organization::webhooks::Webhooks::delete).
///
/// `webhook_endpoint_id` is the only required value, so the method also accepts it alone: `delete("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WebhookDeleteParams {
    /// ID of the webhook endpoint.
    pub webhook_endpoint_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `webhooks-2026-10-07`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl WebhookDeleteParams {
    /// Creates the params from the required `webhook_endpoint_id`.
    #[must_use]
    pub fn new(webhook_endpoint_id: impl Into<String>) -> Self {
        Self {
            webhook_endpoint_id: webhook_endpoint_id.into(),
            betas: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `webhooks-2026-10-07`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<WebhookDeleteParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<WebhookDeleteParams> {
        WebhookDeleteParams::new(self)
    }
}

impl IntoParams<WebhookDeleteParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<WebhookDeleteParams> {
        WebhookDeleteParams::new(self)
    }
}

impl IntoParams<WebhookDeleteParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<WebhookDeleteParams> {
        WebhookDeleteParams::new(self)
    }
}

/// Parameters for [`Webhooks::regenerate_signing_secret`](crate::resources::beta::organization::webhooks::Webhooks::regenerate_signing_secret).
///
/// `webhook_endpoint_id` is the only required value, so the method also accepts it alone: `regenerate_signing_secret("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WebhookRegenerateSigningSecretParams {
    /// ID of the webhook endpoint.
    pub webhook_endpoint_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `webhooks-2026-10-07`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl WebhookRegenerateSigningSecretParams {
    /// Creates the params from the required `webhook_endpoint_id`.
    #[must_use]
    pub fn new(webhook_endpoint_id: impl Into<String>) -> Self {
        Self {
            webhook_endpoint_id: webhook_endpoint_id.into(),
            betas: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `webhooks-2026-10-07`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<WebhookRegenerateSigningSecretParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<WebhookRegenerateSigningSecretParams> {
        WebhookRegenerateSigningSecretParams::new(self)
    }
}

impl IntoParams<WebhookRegenerateSigningSecretParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<WebhookRegenerateSigningSecretParams> {
        WebhookRegenerateSigningSecretParams::new(self)
    }
}

impl IntoParams<WebhookRegenerateSigningSecretParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<WebhookRegenerateSigningSecretParams> {
        WebhookRegenerateSigningSecretParams::new(self)
    }
}

impl WebhookCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.webhooks.create",
                    "/v1/organizations/webhooks",
                )
                .created_id("anthropic.organization.webhook.id", "id")
            },
            http::Method::POST,
            "/v1/organizations/webhooks",
        )
        .list_header("anthropic-beta", &self.betas, "webhooks-2026-10-07")
        .qualifiers(&[("beta", "true")])
        .non_idempotent()
        .json(self)
    }
}

impl WebhookRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/webhooks/{}",
            crate::dispatch::path_segment("webhook_endpoint_id", &self.webhook_endpoint_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.webhooks.retrieve",
                    "/v1/organizations/webhooks/{webhook_endpoint_id}",
                )
                .path_ids(&["anthropic.organization.webhook.id"])
            },
            http::Method::GET,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "webhooks-2026-10-07")
        .qualifiers(&[("beta", "true")]))
    }
}

impl WebhookUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/webhooks/{}",
            crate::dispatch::path_segment("webhook_endpoint_id", &self.webhook_endpoint_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.webhooks.update",
                    "/v1/organizations/webhooks/{webhook_endpoint_id}",
                )
                .path_ids(&["anthropic.organization.webhook.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "webhooks-2026-10-07")
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl WebhookListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.webhooks.list",
                    "/v1/organizations/webhooks",
                )
                .query(&["after_id", "before_id", "limit", "order"])
            },
            http::Method::GET,
            "/v1/organizations/webhooks",
        )
        .query("after_id", &self.after_id)
        .query("before_id", &self.before_id)
        .query("limit", &self.limit)
        .query("order", &self.order)
        .list_header("anthropic-beta", &self.betas, "webhooks-2026-10-07")
        .qualifiers(&[("beta", "true")])
    }
}

impl WebhookDeleteParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/webhooks/{}",
            crate::dispatch::path_segment("webhook_endpoint_id", &self.webhook_endpoint_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.webhooks.delete",
                    "/v1/organizations/webhooks/{webhook_endpoint_id}",
                )
                .path_ids(&["anthropic.organization.webhook.id"])
            },
            http::Method::DELETE,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "webhooks-2026-10-07")
        .qualifiers(&[("beta", "true")]))
    }
}

impl WebhookRegenerateSigningSecretParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/webhooks/{}/regenerate_signing_secret",
            crate::dispatch::path_segment("webhook_endpoint_id", &self.webhook_endpoint_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.webhooks.regenerate_signing_secret",
                    "/v1/organizations/webhooks/{webhook_endpoint_id}/regenerate_signing_secret",
                )
                .path_ids(&["anthropic.organization.webhook.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "webhooks-2026-10-07")
        .qualifiers(&[("beta", "true")]))
    }
}

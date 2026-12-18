// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{
    borrow::{Borrow, Cow},
    collections::BTreeMap,
    marker::PhantomData,
};

use serde_json::Value;
use wire_derive::{Object, StringEnum, Union};

use crate::{
    IntoParams, Nullable, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{UnknownValue, UnknownVariant},
    wire::{Rest, Wire},
};

/// Params and responses of `client.organization().telemetry_destinations().workspaces()`.
///
/// - [`list`](crate::resources::organization::telemetry_destinations::workspaces::Workspaces::list) takes [`WorkspaceListParams`](crate::types::organization::telemetry_destinations::workspaces::WorkspaceListParams) and returns pages of [`TelemetryDestinationWorkspace`](crate::types::organization::telemetry_destinations::workspaces::TelemetryDestinationWorkspace).
/// - [`add`](crate::resources::organization::telemetry_destinations::workspaces::Workspaces::add) takes [`WorkspaceAddParams`](crate::types::organization::telemetry_destinations::workspaces::WorkspaceAddParams) and returns [`TelemetryDestinationWorkspace`](crate::types::organization::telemetry_destinations::workspaces::TelemetryDestinationWorkspace).
/// - [`remove`](crate::resources::organization::telemetry_destinations::workspaces::Workspaces::remove) takes [`WorkspaceRemoveParams`](crate::types::organization::telemetry_destinations::workspaces::WorkspaceRemoveParams) and returns [`DeletedTelemetryDestinationWorkspace`](crate::types::organization::telemetry_destinations::workspaces::DeletedTelemetryDestinationWorkspace).
pub mod workspaces;

/// Confirmation that a destination was deleted.
///
/// On the wire: a JSON object with `"type": "telemetry_destination_deleted"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "telemetry_destination_deleted")]
#[non_exhaustive]
pub struct DeletedTelemetryDestination {
    /// ID of the deleted destination (`tdst_...`).
    pub telemetry_destination_id: String,
    pub(crate) rest: Rest,
}

impl DeletedTelemetryDestination {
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

/// An OpenTelemetry destination: an OTLP/HTTP endpoint, the request headers sent with every delivery
/// to it, what the exported spans contain, and which workspaces it covers. A destination belongs to an
/// organization. A workspace's spans go to every enabled destination that covers it.
///
/// On the wire: a JSON object with `"type": "telemetry_destination"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "telemetry_destination")]
#[non_exhaustive]
pub struct TelemetryDestination {
    /// The unique ID of the destination (`tdst_...`).
    pub id: String,
    /// Time the destination was created.
    pub created_at: Timestamp,
    /// The most recent delivery results for this destination.
    #[wire(lazy)]
    pub delivery_health: TelemetryDestinationDeliveryHealth,
    /// Human-readable name for the destination. Null when none was set.
    #[wire(required)]
    pub display_name: Option<String>,
    /// The base URL of the destination's OTLP/HTTP endpoint, exactly as registered.
    ///
    /// The API appends the per-signal path, such as `/v1/traces`, on delivery, unless `traces.endpoint_url`
    /// is set.
    pub endpoint_url: String,
    /// Names of the registered request headers. Header values are write-only and are never returned.
    pub header_names: Vec<String>,
    /// Whether the destination receives deliveries.
    #[wire(lazy)]
    pub state: TelemetryDestinationState,
    /// The destination's settings for the traces it receives.
    #[wire(lazy)]
    pub traces: TelemetryDestinationTraces,
    /// Time of the last change to the destination's configuration or state. Changes to `delivery_health`
    /// don't change it.
    ///
    /// An update that sets a header value always changes it, even when the value is the same as before.
    /// Adding or removing a single workspace on the destination's list doesn't change it. An update
    /// that changes the list does.
    pub updated_at: Timestamp,
    /// Which of the organization's workspaces the destination covers.
    #[wire(lazy)]
    pub workspaces: TelemetryDestinationWorkspaces,
    pub(crate) rest: Rest,
}

impl TelemetryDestination {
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

/// What the spans that the API exports to a telemetry destination contain.
///
/// See the [OpenTelemetry export guide](https://platform.claude.com/docs/en/manage-claude/opentelemetry#choose-a-content-mode)
/// to learn what the spans contain in each content mode.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum TelemetryDestinationContentMode {
    /// The spans contain identifiers, timing, status, token counts, and similar metadata. They don't
    /// contain prompt text, completion text, or tool inputs and outputs.
    ///
    /// Wire value: `metadata_only`.
    MetadataOnly,
    /// The spans contain the same metadata as `metadata_only`, plus message and tool content.
    ///
    /// An organization with a data-handling restriction, such as under HIPAA, can't choose this mode.
    /// The API exports only metadata for such an organization, even to a destination that already has `content`.
    ///
    /// Wire value: `content`.
    Content,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl TelemetryDestinationContentMode {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::MetadataOnly => "metadata_only",
            Self::Content => "content",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["metadata_only", "content"]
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
            "metadata_only" => Some(Self::MetadataOnly),
            "content" => Some(Self::Content),
            _ => None,
        }
    }
}

impl TryFrom<&str> for TelemetryDestinationContentMode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for TelemetryDestinationContentMode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for TelemetryDestinationContentMode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for TelemetryDestinationContentMode {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for TelemetryDestinationContentMode {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for TelemetryDestinationContentMode {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

impl<T: Into<TelemetryDestinationContentMode>> From<T>
    for Nullable<TelemetryDestinationContentMode>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// The most recent delivery results that the API records for a telemetry destination.
///
/// Changes to the destination's configuration or state don't reset these fields. Changes to these fields
/// don't change `updated_at`. The values can lag behind the latest deliveries.
///
/// See the [OpenTelemetry export guide](https://platform.claude.com/docs/en/manage-claude/opentelemetry/api#delivery-and-health)
/// to learn how the API delivers spans and when it disables a destination.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct TelemetryDestinationDeliveryHealth {
    /// The most recent results of the deliveries of spans to this destination.
    #[wire(lazy)]
    pub traces: TelemetryDestinationSignalDeliveryHealth,
    pub(crate) rest: Rest,
}

/// Why the destination is disabled: `caller` when a caller disabled it, or the reason the API disabled
/// it automatically (`sustained_failure`, `invalid_address`, or `redirect`). Every automatic disable
/// is reversible with an update that sets `state` to `enabled`. An update that sets `disabled` on a destination
/// that is already disabled keeps its reason.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum TelemetryDestinationDisabledReason {
    /// A caller disabled the destination with an update that set `state` to `disabled`.
    ///
    /// `"type": "caller"`
    #[wire("caller")]
    Caller(TelemetryDestinationDisabledReasonCaller),
    /// The API disabled the destination because deliveries to it failed, with no successful delivery
    /// in between, for longer than a threshold that Anthropic configures and that is not part of this
    /// contract. The reason is `invalid_address` instead when the most recent failed delivery failed
    /// with an invalid address.
    ///
    /// `"type": "sustained_failure"`
    #[wire("sustained_failure")]
    SustainedFailure(TelemetryDestinationDisabledReasonSustainedFailure),
    /// The API disabled the destination because deliveries to it failed for longer than the same threshold
    /// as for `sustained_failure`, and the most recent failed delivery failed with an invalid address:
    /// the DNS answer says that the endpoint's hostname doesn't exist or doesn't have an address, or
    /// the address that the API would connect to isn't publicly routable or is reserved, for example
    /// a loopback, link-local, private-network, or cloud-metadata address. The API doesn't connect to
    /// such an address, and retries the delivery a bounded number of times as it does after a timeout.
    /// A timeout or a server failure of the DNS lookup is a temporary DNS failure instead, not an invalid address.
    ///
    /// `"type": "invalid_address"`
    #[wire("invalid_address")]
    InvalidAddress(TelemetryDestinationDisabledReasonInvalidAddress),
    /// The API disabled the destination because the endpoint answered a delivery with a 3xx status. Redirects
    /// are never followed, and one such answer disables the destination at once.
    ///
    /// `"type": "redirect"`
    #[wire("redirect")]
    Redirect(TelemetryDestinationDisabledReasonRedirect),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl TelemetryDestinationDisabledReason {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Caller(_) => "caller",
            Self::SustainedFailure(_) => "sustained_failure",
            Self::InvalidAddress(_) => "invalid_address",
            Self::Redirect(_) => "redirect",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<TelemetryDestinationDisabledReasonCaller> for TelemetryDestinationDisabledReason {
    #[inline]
    fn from(value: TelemetryDestinationDisabledReasonCaller) -> Self {
        Self::Caller(value)
    }
}

impl From<TelemetryDestinationDisabledReasonSustainedFailure>
    for TelemetryDestinationDisabledReason
{
    #[inline]
    fn from(value: TelemetryDestinationDisabledReasonSustainedFailure) -> Self {
        Self::SustainedFailure(value)
    }
}

impl From<TelemetryDestinationDisabledReasonInvalidAddress> for TelemetryDestinationDisabledReason {
    #[inline]
    fn from(value: TelemetryDestinationDisabledReasonInvalidAddress) -> Self {
        Self::InvalidAddress(value)
    }
}

impl From<TelemetryDestinationDisabledReasonRedirect> for TelemetryDestinationDisabledReason {
    #[inline]
    fn from(value: TelemetryDestinationDisabledReasonRedirect) -> Self {
        Self::Redirect(value)
    }
}

/// A caller disabled the destination with an update that set `state` to `disabled`.
///
/// On the wire: a JSON object with `"type": "caller"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "caller")]
#[non_exhaustive]
pub struct TelemetryDestinationDisabledReasonCaller {
    pub(crate) rest: Rest,
}

/// The API disabled the destination because deliveries to it failed for longer than the same threshold
/// as for `sustained_failure`, and the most recent failed delivery failed with an invalid address: the
/// DNS answer says that the endpoint's hostname doesn't exist or doesn't have an address, or the address
/// that the API would connect to isn't publicly routable or is reserved, for example a loopback, link-local,
/// private-network, or cloud-metadata address. The API doesn't connect to such an address, and retries
/// the delivery a bounded number of times as it does after a timeout. A timeout or a server failure
/// of the DNS lookup is a temporary DNS failure instead, not an invalid address.
///
/// On the wire: a JSON object with `"type": "invalid_address"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "invalid_address")]
#[non_exhaustive]
pub struct TelemetryDestinationDisabledReasonInvalidAddress {
    pub(crate) rest: Rest,
}

/// The API disabled the destination because the endpoint answered a delivery with a 3xx status. Redirects
/// are never followed, and one such answer disables the destination at once.
///
/// On the wire: a JSON object with `"type": "redirect"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "redirect")]
#[non_exhaustive]
pub struct TelemetryDestinationDisabledReasonRedirect {
    pub(crate) rest: Rest,
}

/// The API disabled the destination because deliveries to it failed, with no successful delivery in between,
/// for longer than a threshold that Anthropic configures and that is not part of this contract. The reason
/// is `invalid_address` instead when the most recent failed delivery failed with an invalid address.
///
/// On the wire: a JSON object with `"type": "sustained_failure"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "sustained_failure")]
#[non_exhaustive]
pub struct TelemetryDestinationDisabledReasonSustainedFailure {
    pub(crate) rest: Rest,
}

/// The most recent delivery results that the API records for one signal of a telemetry destination.
///
/// Changes to the destination's configuration or state don't reset these fields. Changes to these fields
/// don't change `updated_at`. The values can lag behind the latest deliveries.
///
/// See the [OpenTelemetry export guide](https://platform.claude.com/docs/en/manage-claude/opentelemetry/api#delivery-and-health)
/// to learn how the API delivers data and when it disables a destination.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct TelemetryDestinationSignalDeliveryHealth {
    /// A message that describes the most recent failed delivery to the destination, or `null` if no
    /// delivery has failed yet.
    ///
    /// Examples are `temporary DNS failure`, `TLS failure`, `timeout`, `connection failure`, `invalid address`,
    /// `HTTP error (status 503)`, and `redirect (status 301)`. The message is `invalid address` both
    /// for a hostname that doesn't exist and for an address that isn't publicly routable. It never contains
    /// the endpoint's response body, a header value, a network address, or TLS details.
    ///
    /// `last_error` and `last_error_at` always change together. A later successful delivery doesn't clear
    /// them. If `last_success_at` is later than `last_error_at`, a delivery has succeeded since this failure.
    ///
    /// See the [OpenTelemetry export guide](https://platform.claude.com/docs/en/manage-claude/opentelemetry/api#delivery-errors)
    /// to learn the likely cause of each error.
    #[wire(required)]
    pub last_error: Option<String>,
    /// Time of the failure that `last_error` describes. Changes together with `last_error`. Null until
    /// a delivery first fails.
    #[wire(required)]
    pub last_error_at: Option<Timestamp>,
    /// Time of the most recent successful delivery to the destination, or `null` if no delivery has
    /// succeeded yet.
    #[wire(required)]
    pub last_success_at: Option<Timestamp>,
    pub(crate) rest: Rest,
}

/// Whether a telemetry destination receives deliveries.
///
/// A caller can set either state. The API also disables an enabled destination on its own in some cases.
/// The `reason` of the disabled state says whether a caller or the API disabled the destination and,
/// when the API did, why.
///
/// See the [OpenTelemetry export guide](https://platform.claude.com/docs/en/manage-claude/opentelemetry/api#delivery-and-health)
/// to learn when the API disables a destination.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum TelemetryDestinationState {
    /// The telemetry destination receives the spans of the workspaces that it covers.
    ///
    /// `"type": "enabled"`
    #[wire("enabled")]
    Enabled(TelemetryDestinationStateEnabled),
    /// The API doesn't deliver anything to the telemetry destination.
    ///
    /// `"type": "disabled"`
    #[wire("disabled")]
    Disabled(TelemetryDestinationStateDisabled),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl TelemetryDestinationState {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Enabled(_) => "enabled",
            Self::Disabled(_) => "disabled",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<TelemetryDestinationStateEnabled> for TelemetryDestinationState {
    #[inline]
    fn from(value: TelemetryDestinationStateEnabled) -> Self {
        Self::Enabled(value)
    }
}

impl From<TelemetryDestinationStateDisabled> for TelemetryDestinationState {
    #[inline]
    fn from(value: TelemetryDestinationStateDisabled) -> Self {
        Self::Disabled(value)
    }
}

/// The API doesn't deliver anything to the telemetry destination.
///
/// Spans produced while it is disabled aren't delivered later.
///
/// On the wire: a JSON object with `"type": "disabled"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "disabled")]
#[non_exhaustive]
pub struct TelemetryDestinationStateDisabled {
    /// Whether a caller or the API disabled the destination and, when the API did, why. Read-only.
    #[wire(lazy)]
    pub reason: TelemetryDestinationDisabledReason,
    pub(crate) rest: Rest,
}

/// Stop deliveries to the telemetry destination.
///
/// Spans produced while it is disabled aren't delivered later. A destination that is already disabled
/// keeps its `reason`.
///
/// On the wire: a JSON object with `"type": "disabled"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "disabled")]
#[non_exhaustive]
pub struct TelemetryDestinationStateDisabledParams {
    pub(crate) rest: Rest,
}

impl TelemetryDestinationStateDisabledParams {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The telemetry destination receives the spans of the workspaces that it covers.
///
/// On the wire: a JSON object with `"type": "enabled"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "enabled")]
#[non_exhaustive]
pub struct TelemetryDestinationStateEnabled {
    pub(crate) rest: Rest,
}

/// Start deliveries to the telemetry destination again.
///
/// This doesn't reset `delivery_health`.
///
/// On the wire: a JSON object with `"type": "enabled"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "enabled")]
#[non_exhaustive]
pub struct TelemetryDestinationStateEnabledParams {
    pub(crate) rest: Rest,
}

impl TelemetryDestinationStateEnabledParams {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The state to set on a telemetry destination, by `type` alone.
///
/// A caller can't set the `reason` of a disabled state. Only the API sets it.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum TelemetryDestinationStateParams {
    /// Start deliveries to the telemetry destination again.
    ///
    /// `"type": "enabled"`
    #[wire("enabled")]
    Enabled(TelemetryDestinationStateEnabledParams),
    /// Stop deliveries to the telemetry destination.
    ///
    /// `"type": "disabled"`
    #[wire("disabled")]
    Disabled(TelemetryDestinationStateDisabledParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl TelemetryDestinationStateParams {
    /// Creates a value whose `type` field is `enabled`.
    ///
    /// Start deliveries to the telemetry destination again.
    #[must_use]
    #[inline]
    pub fn enabled() -> Self {
        Self::Enabled(TelemetryDestinationStateEnabledParams::new())
    }

    /// Creates a value whose `type` field is `disabled`.
    ///
    /// Stop deliveries to the telemetry destination.
    #[must_use]
    #[inline]
    pub fn disabled() -> Self {
        Self::Disabled(TelemetryDestinationStateDisabledParams::new())
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Enabled(_) => "enabled",
            Self::Disabled(_) => "disabled",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<TelemetryDestinationStateEnabledParams> for TelemetryDestinationStateParams {
    #[inline]
    fn from(value: TelemetryDestinationStateEnabledParams) -> Self {
        Self::Enabled(value)
    }
}

impl From<TelemetryDestinationStateDisabledParams> for TelemetryDestinationStateParams {
    #[inline]
    fn from(value: TelemetryDestinationStateDisabledParams) -> Self {
        Self::Disabled(value)
    }
}

impl TryFrom<Value> for TelemetryDestinationStateParams {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

crate::optional::values!(TelemetryDestinationStateParams);

/// The test span was not delivered.
///
/// On the wire: a JSON object with `"type": "failure"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "failure")]
#[non_exhaustive]
pub struct TelemetryDestinationTestFailure {
    /// A message that describes why the test span was not delivered, including the HTTP status code
    /// when the destination returned one. Examples: `HTTP error (status 403)`, `timeout`, `TLS failure`.
    /// It has the same form as the destination's `delivery_health.last_error` and never contains the
    /// destination's response body, any header value, a network address, or TLS details.
    pub error: String,
    pub(crate) rest: Rest,
}

/// The result of one test span sent to a destination.
///
/// On the wire: a JSON object with `"type": "telemetry_destination_test"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "telemetry_destination_test")]
#[non_exhaustive]
pub struct TelemetryDestinationTestResponse {
    /// How the test went: `success` when the destination answered with a 2xx status, else `failure` with
    /// the reason.
    #[wire(lazy)]
    pub result: TelemetryDestinationTestResult,
    pub(crate) rest: Rest,
}

impl TelemetryDestinationTestResponse {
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

/// The outcome of a test: `success`, or `failure` with the reason.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum TelemetryDestinationTestResult {
    /// The destination answered the test span with a 2xx status.
    ///
    /// `"type": "success"`
    #[wire("success")]
    Success(TelemetryDestinationTestSuccess),
    /// The test span was not delivered.
    ///
    /// `"type": "failure"`
    #[wire("failure")]
    Failure(TelemetryDestinationTestFailure),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl TelemetryDestinationTestResult {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Success(_) => "success",
            Self::Failure(_) => "failure",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<TelemetryDestinationTestSuccess> for TelemetryDestinationTestResult {
    #[inline]
    fn from(value: TelemetryDestinationTestSuccess) -> Self {
        Self::Success(value)
    }
}

impl From<TelemetryDestinationTestFailure> for TelemetryDestinationTestResult {
    #[inline]
    fn from(value: TelemetryDestinationTestFailure) -> Self {
        Self::Failure(value)
    }
}

/// The destination answered the test span with a 2xx status.
///
/// On the wire: a JSON object with `"type": "success"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "success")]
#[non_exhaustive]
pub struct TelemetryDestinationTestSuccess {
    pub(crate) rest: Rest,
}

/// A telemetry destination's settings for the traces it receives.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct TelemetryDestinationTraces {
    /// What the exported spans contain.
    pub content_mode: TelemetryDestinationContentMode,
    /// Whether the destination receives traces. A destination whose `enabled` is false keeps its other settings.
    pub enabled: bool,
    /// The full URL that the API posts traces to, exactly as registered, or `null` if the destination
    /// doesn't have one.
    ///
    /// When it is `null`, the API posts traces to the destination's `endpoint_url` with `/v1/traces` appended.
    #[wire(required)]
    pub endpoint_url: Option<String>,
    /// The most bytes of content that one exported span can contain, or `null` if only the API's maximum applies.
    ///
    /// Content means model prompts and responses, and tool inputs and outputs. The API shortens longer
    /// content to this size before it delivers the span. A destination whose `content_mode` is `metadata_only`
    /// keeps this value. It applies once `content_mode` is `content`.
    #[wire(required)]
    pub max_content_bytes: Option<i32>,
    pub(crate) rest: Rest,
}

/// The settings for the traces that a telemetry destination receives, as a create or update request
/// sets them. An omitted field takes its default on create and keeps its stored value on update.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct TelemetryDestinationTracesParams {
    /// What the exported spans contain. Defaults to `metadata_only` on create.
    ///
    /// On update, `null` sets `metadata_only`.
    pub content_mode: Nullable<TelemetryDestinationContentMode>,
    /// Whether the destination receives traces. Defaults to true on create. It cannot be null.
    pub enabled: Option<bool>,
    /// The full URL of your collector's traces endpoint, for a collector that takes traces on a path
    /// other than `/v1/traces`. The API posts traces to it exactly as given and appends nothing.
    ///
    /// The same rules as for the destination's `endpoint_url` apply, except that any path is allowed.
    /// It must have the same scheme, host, and port as the destination's `endpoint_url`. At most 2,048 characters.
    ///
    /// On create, `null` is the same as leaving it out. On update, `null` removes it. The API then posts
    /// traces to the destination's `endpoint_url` with `/v1/traces` appended. A change of this URL alone
    /// keeps the registered headers.
    pub endpoint_url: Nullable<String>,
    /// The most bytes of content that one exported span can contain, from 1 up to the API's maximum.
    /// `null` sets no bound, so only the API's maximum applies.
    ///
    /// On create, leaving it out is the same as `null`. The error for a value above the maximum states
    /// the maximum.
    pub max_content_bytes: Nullable<i32>,
    pub(crate) rest: Rest,
}

impl TelemetryDestinationTracesParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// What the exported spans contain. Defaults to `metadata_only` on create.
    ///
    /// See the [`content_mode`](field@Self::content_mode) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn content_mode(
        mut self,
        value: impl crate::IntoNullable<TelemetryDestinationContentMode>,
    ) -> Self {
        self.content_mode = value.into();
        self
    }

    /// Whether the destination receives traces. Defaults to true on create. It cannot be null.
    #[must_use]
    pub fn enabled(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.enabled = value.into_option();
        self
    }

    /// The full URL of your collector's traces endpoint, for a collector that takes traces on a path
    /// other than `/v1/traces`. The API posts traces to it exactly as given and appends nothing.
    ///
    /// See the [`endpoint_url`](field@Self::endpoint_url) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn endpoint_url(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.endpoint_url = value.into();
        self
    }

    /// The most bytes of content that one exported span can contain, from 1 up to the API's maximum.
    /// `null` sets no bound, so only the API's maximum applies.
    ///
    /// See the [`max_content_bytes`](field@Self::max_content_bytes) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn max_content_bytes(mut self, value: impl crate::IntoNullable<i32>) -> Self {
        self.max_content_bytes = value.into();
        self
    }
}

impl<T: Into<TelemetryDestinationTracesParams>> From<T>
    for Nullable<TelemetryDestinationTracesParams>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Which of the organization's workspaces a telemetry destination covers.
///
/// Several destinations can cover the same workspace. Each of them receives the workspace's spans while
/// it is enabled.
///
/// The workspace list of an `include` or `exclude` destination isn't part of the destination object.
/// List the destination's workspaces to read it. Add or remove one workspace at a time, or replace the
/// whole list with an update. A list holds at most 1,000 workspaces.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum TelemetryDestinationWorkspaces {
    /// The destination covers every workspace of the organization, including the default workspace,
    /// archived workspaces, and workspaces created later. It doesn't have a list.
    ///
    /// `"type": "all"`
    #[wire("all")]
    All(TelemetryDestinationWorkspacesAll),
    /// The destination covers the workspaces on its list, and no others.
    ///
    /// `"type": "include"`
    #[wire("include")]
    Include(TelemetryDestinationWorkspacesInclude),
    /// The destination covers every workspace of the organization except the workspaces on its list.
    /// A workspace created later is covered until it is added to the list.
    ///
    /// `"type": "exclude"`
    #[wire("exclude")]
    Exclude(TelemetryDestinationWorkspacesExclude),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl TelemetryDestinationWorkspaces {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::All(_) => "all",
            Self::Include(_) => "include",
            Self::Exclude(_) => "exclude",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<TelemetryDestinationWorkspacesAll> for TelemetryDestinationWorkspaces {
    #[inline]
    fn from(value: TelemetryDestinationWorkspacesAll) -> Self {
        Self::All(value)
    }
}

impl From<TelemetryDestinationWorkspacesInclude> for TelemetryDestinationWorkspaces {
    #[inline]
    fn from(value: TelemetryDestinationWorkspacesInclude) -> Self {
        Self::Include(value)
    }
}

impl From<TelemetryDestinationWorkspacesExclude> for TelemetryDestinationWorkspaces {
    #[inline]
    fn from(value: TelemetryDestinationWorkspacesExclude) -> Self {
        Self::Exclude(value)
    }
}

/// The destination covers every workspace of the organization, including the default workspace, archived
/// workspaces, and workspaces created later. It doesn't have a list.
///
/// On the wire: a JSON object with `"type": "all"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "all")]
#[non_exhaustive]
pub struct TelemetryDestinationWorkspacesAll {
    pub(crate) rest: Rest,
}

/// Cover every workspace of the organization. Doesn't take `workspace_ids`.
///
/// An update that sets `all` empties the destination's workspace list.
///
/// On the wire: a JSON object with `"type": "all"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "all")]
#[non_exhaustive]
pub struct TelemetryDestinationWorkspacesAllParams {
    pub(crate) rest: Rest,
}

impl TelemetryDestinationWorkspacesAllParams {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The destination covers every workspace of the organization except the workspaces on its list. A workspace
/// created later is covered until it is added to the list.
///
/// On the wire: a JSON object with `"type": "exclude"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "exclude")]
#[non_exhaustive]
pub struct TelemetryDestinationWorkspacesExclude {
    pub(crate) rest: Rest,
}

/// Cover every workspace of the organization except the workspaces on the list.
///
/// On the wire: a JSON object with `"type": "exclude"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "exclude")]
#[non_exhaustive]
pub struct TelemetryDestinationWorkspacesExcludeParams {
    /// The IDs of the workspaces on the destination's list (`wrkspc_...`). At most 100 per request.
    ///
    /// On create, these workspaces become the destination's list. If you leave `workspace_ids` out, the
    /// list starts empty. If the API refuses one of the IDs, it doesn't create the destination.
    ///
    /// On update, `workspace_ids` replaces the whole list. A workspace that stays on the list keeps its
    /// entry and its `created_at`. An empty array empties the list. If you leave `workspace_ids` out
    /// and the type stays the same, the list doesn't change. If you leave it out and the type changes,
    /// the new list starts empty. After a change to `include` without `workspace_ids`, the destination
    /// doesn't cover any workspace until one is added. After a change to `exclude` without `workspace_ids`,
    /// it covers every workspace.
    ///
    /// An ID sent more than once is added once. An archived workspace can't be added to a list. An update
    /// can keep an archived workspace that is already on the list.
    pub workspace_ids: Option<Vec<String>>,
    pub(crate) rest: Rest,
}

impl TelemetryDestinationWorkspacesExcludeParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// The IDs of the workspaces on the destination's list (`wrkspc_...`). At most 100 per request.
    ///
    /// See the [`workspace_ids`](field@Self::workspace_ids) field for details.
    #[must_use]
    pub fn workspace_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.workspace_ids = value.into_option();
        self
    }
}

/// The destination covers the workspaces on its list, and no others.
///
/// On the wire: a JSON object with `"type": "include"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "include")]
#[non_exhaustive]
pub struct TelemetryDestinationWorkspacesInclude {
    pub(crate) rest: Rest,
}

/// Cover only the workspaces on the list.
///
/// On the wire: a JSON object with `"type": "include"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "include")]
#[non_exhaustive]
pub struct TelemetryDestinationWorkspacesIncludeParams {
    /// The IDs of the workspaces on the destination's list (`wrkspc_...`). At most 100 per request.
    ///
    /// On create, these workspaces become the destination's list. If you leave `workspace_ids` out, the
    /// list starts empty. If the API refuses one of the IDs, it doesn't create the destination.
    ///
    /// On update, `workspace_ids` replaces the whole list. A workspace that stays on the list keeps its
    /// entry and its `created_at`. An empty array empties the list. If you leave `workspace_ids` out
    /// and the type stays the same, the list doesn't change. If you leave it out and the type changes,
    /// the new list starts empty. After a change to `include` without `workspace_ids`, the destination
    /// doesn't cover any workspace until one is added. After a change to `exclude` without `workspace_ids`,
    /// it covers every workspace.
    ///
    /// An ID sent more than once is added once. An archived workspace can't be added to a list. An update
    /// can keep an archived workspace that is already on the list.
    pub workspace_ids: Option<Vec<String>>,
    pub(crate) rest: Rest,
}

impl TelemetryDestinationWorkspacesIncludeParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// The IDs of the workspaces on the destination's list (`wrkspc_...`). At most 100 per request.
    ///
    /// See the [`workspace_ids`](field@Self::workspace_ids) field for details.
    #[must_use]
    pub fn workspace_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.workspace_ids = value.into_option();
        self
    }
}

/// Which of the organization's workspaces a telemetry destination covers, as a create or update request
/// sets it.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum TelemetryDestinationWorkspacesParams {
    /// Cover every workspace of the organization. Doesn't take `workspace_ids`.
    ///
    /// `"type": "all"`
    #[wire("all")]
    All(TelemetryDestinationWorkspacesAllParams),
    /// Cover only the workspaces on the list.
    ///
    /// `"type": "include"`
    #[wire("include")]
    Include(TelemetryDestinationWorkspacesIncludeParams),
    /// Cover every workspace of the organization except the workspaces on the list.
    ///
    /// `"type": "exclude"`
    #[wire("exclude")]
    Exclude(TelemetryDestinationWorkspacesExcludeParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl TelemetryDestinationWorkspacesParams {
    /// Creates a value whose `type` field is `all`.
    ///
    /// Cover every workspace of the organization. Doesn't take `workspace_ids`.
    #[must_use]
    #[inline]
    pub fn all() -> Self {
        Self::All(TelemetryDestinationWorkspacesAllParams::new())
    }

    /// Creates a value whose `type` field is `include`.
    ///
    /// Cover only the workspaces on the list.
    #[must_use]
    #[inline]
    pub fn include() -> Self {
        Self::Include(TelemetryDestinationWorkspacesIncludeParams::new())
    }

    /// Creates a value whose `type` field is `exclude`.
    ///
    /// Cover every workspace of the organization except the workspaces on the list.
    #[must_use]
    #[inline]
    pub fn exclude() -> Self {
        Self::Exclude(TelemetryDestinationWorkspacesExcludeParams::new())
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::All(_) => "all",
            Self::Include(_) => "include",
            Self::Exclude(_) => "exclude",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `workspace_ids` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn workspace_ids(&self) -> Option<Cow<'_, [String]>> {
        match self {
            Self::Include(value) => value.workspace_ids.as_deref().map(Cow::Borrowed),
            Self::Exclude(value) => value.workspace_ids.as_deref().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["workspace_ids"]).map(Cow::Owned)
            }
            _ => None,
        }
    }
}

impl From<TelemetryDestinationWorkspacesAllParams> for TelemetryDestinationWorkspacesParams {
    #[inline]
    fn from(value: TelemetryDestinationWorkspacesAllParams) -> Self {
        Self::All(value)
    }
}

impl From<TelemetryDestinationWorkspacesIncludeParams> for TelemetryDestinationWorkspacesParams {
    #[inline]
    fn from(value: TelemetryDestinationWorkspacesIncludeParams) -> Self {
        Self::Include(value)
    }
}

impl From<TelemetryDestinationWorkspacesExcludeParams> for TelemetryDestinationWorkspacesParams {
    #[inline]
    fn from(value: TelemetryDestinationWorkspacesExcludeParams) -> Self {
        Self::Exclude(value)
    }
}

impl TryFrom<Value> for TelemetryDestinationWorkspacesParams {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

crate::optional::values!(TelemetryDestinationWorkspacesParams);

/// Parameters for [`TelemetryDestinations::create`](crate::resources::organization::telemetry_destinations::TelemetryDestinations::create).
///
/// These params serialize to the request's JSON body and deserialize from it. Unknown keys in deserialized
/// JSON are kept and sent with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct TelemetryDestinationCreateParams {
    /// The base URL of your collector's OTLP/HTTP endpoint, for example `https://gateway.example.com`.
    ///
    /// The URL must use `https` and a hostname, not an IP address. The port, if given, must be 443\.
    /// The URL must not contain a query string, a fragment, or a username and password. At most 2,048 characters.
    ///
    /// A path prefix, such as `/otlp`, is allowed. Don't include the per-signal path (`/v1/traces`),
    /// because the API appends it on delivery. If your collector takes traces on another path, also
    /// set `traces.endpoint_url`.
    pub endpoint_url: String,
    /// Which of the organization's workspaces the destination covers.
    pub workspaces: TelemetryDestinationWorkspacesParams,
    /// Human-readable name for the destination. Optional. 1 to 255 characters.
    pub display_name: Nullable<String>,
    /// Request headers that the API sends with every delivery, typically your collector's authentication
    /// header (for example `authorization`).
    ///
    /// The API never returns the values. Reads show only `header_names`.
    ///
    /// At most 20 headers. Names are at most 128 characters. Two names can't differ only in case. Values
    /// are printable ASCII, at most 4,096 characters, and can't begin or end with a space. Names and
    /// values together are at most 16,384 bytes.
    ///
    /// Reserved names are rejected, for example `host`, `cookie`, `user-agent`, and names that start
    /// with `content-`, `proxy-`, `x-forwarded-`, or `anthropic-`. For this check, `_` in a name counts
    /// as `-`.
    #[wire(secret)]
    pub headers: Option<BTreeMap<String, String>>,
    /// The settings for the traces that the destination receives. If you leave it out, every setting
    /// takes its default.
    pub traces: Nullable<TelemetryDestinationTracesParams>,
    pub(crate) rest: Rest,
}

impl TelemetryDestinationCreateParams {
    /// The base URL of your collector's OTLP/HTTP endpoint, for example `https://gateway.example.com`.
    ///
    /// See the [`endpoint_url`](field@Self::endpoint_url) field for details.
    #[must_use]
    pub fn endpoint_url(mut self, value: impl Into<String>) -> Self {
        self.endpoint_url = value.into();
        self.rest.reset(Self::SHAPE, "endpoint_url");
        self
    }

    /// Which of the organization's workspaces the destination covers.
    #[must_use]
    pub fn workspaces(mut self, value: impl Into<TelemetryDestinationWorkspacesParams>) -> Self {
        self.workspaces = value.into();
        self.rest.reset(Self::SHAPE, "workspaces");
        self
    }

    /// Human-readable name for the destination. Optional. 1 to 255 characters.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn display_name(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.display_name = value.into();
        self
    }

    /// Request headers that the API sends with every delivery, typically your collector's authentication
    /// header (for example `authorization`).
    ///
    /// See the [`headers`](field@Self::headers) field for details.
    #[must_use]
    pub fn headers(mut self, value: impl crate::IntoOption<BTreeMap<String, String>>) -> Self {
        self.headers = value.into_option();
        self
    }

    /// The settings for the traces that the destination receives. If you leave it out, every setting
    /// takes its default.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn traces(
        mut self,
        value: impl crate::IntoNullable<TelemetryDestinationTracesParams>,
    ) -> Self {
        self.traces = value.into();
        self
    }
}

/// A builder for [`TelemetryDestinationCreateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `endpoint_url`
/// - `workspaces`
#[must_use]
pub struct TelemetryDestinationCreateParamsBuilder<_S>(
    TelemetryDestinationCreateParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum endpoint_url {}

    #[derive(Debug)]
    pub enum workspaces {}

    impl TelemetryDestinationCreateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](TelemetryDestinationCreateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> TelemetryDestinationCreateParamsBuilder<(Unset<endpoint_url>, Unset<workspaces>)>
        {
            let blank = Self {
                endpoint_url: Wire::empty(),
                workspaces: Wire::empty(),
                display_name: Wire::empty(),
                headers: Wire::empty(),
                traces: Wire::empty(),
                rest: Rest::NONE,
            };
            TelemetryDestinationCreateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> TelemetryDestinationCreateParamsBuilder<(_S1, _S2)> {
    /// The base URL of your collector's OTLP/HTTP endpoint, for example `https://gateway.example.com`.
    #[inline]
    pub fn endpoint_url(
        mut self,
        value: impl Into<String>,
    ) -> TelemetryDestinationCreateParamsBuilder<(Set, _S2)> {
        self.0 = self.0.endpoint_url(value);
        TelemetryDestinationCreateParamsBuilder(self.0, PhantomData)
    }

    /// Which of the organization's workspaces the destination covers.
    #[inline]
    pub fn workspaces(
        mut self,
        value: impl Into<TelemetryDestinationWorkspacesParams>,
    ) -> TelemetryDestinationCreateParamsBuilder<(_S1, Set)> {
        self.0 = self.0.workspaces(value);
        TelemetryDestinationCreateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> TelemetryDestinationCreateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> TelemetryDestinationCreateParamsBuilder<_S> {
    /// Human-readable name for the destination. Optional. 1 to 255 characters.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn display_name(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.display_name(value);
        self
    }

    /// Request headers that the API sends with every delivery, typically your collector's authentication
    /// header (for example `authorization`).
    #[inline]
    pub fn headers(mut self, value: impl crate::IntoOption<BTreeMap<String, String>>) -> Self {
        self.0 = self.0.headers(value);
        self
    }

    /// The settings for the traces that the destination receives. If you leave it out, every setting
    /// takes its default.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn traces(
        mut self,
        value: impl crate::IntoNullable<TelemetryDestinationTracesParams>,
    ) -> Self {
        self.0 = self.0.traces(value);
        self
    }

    /// Sets a field by its JSON name, as [`TelemetryDestinationCreateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for TelemetryDestinationCreateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for TelemetryDestinationCreateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("TelemetryDestinationCreateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`TelemetryDestinations::retrieve`](crate::resources::organization::telemetry_destinations::TelemetryDestinations::retrieve).
///
/// `destination_id` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// This struct exists so that the API can add optional parameters later.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TelemetryDestinationRetrieveParams {
    /// ID of the destination (`tdst_...`).
    pub destination_id: String,
}

impl TelemetryDestinationRetrieveParams {
    /// Creates the params from the required `destination_id`.
    #[must_use]
    pub fn new(destination_id: impl Into<String>) -> Self {
        Self {
            destination_id: destination_id.into(),
        }
    }
}

impl IntoParams<TelemetryDestinationRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<TelemetryDestinationRetrieveParams> {
        TelemetryDestinationRetrieveParams::new(self)
    }
}

impl IntoParams<TelemetryDestinationRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<TelemetryDestinationRetrieveParams> {
        TelemetryDestinationRetrieveParams::new(self)
    }
}

impl IntoParams<TelemetryDestinationRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<TelemetryDestinationRetrieveParams> {
        TelemetryDestinationRetrieveParams::new(self)
    }
}

/// Parameters for [`TelemetryDestinations::update`](crate::resources::organization::telemetry_destinations::TelemetryDestinations::update).
///
/// `destination_id` is the only required value, so the method also accepts it alone: `update("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct TelemetryDestinationUpdateParams {
    /// ID of the destination (`tdst_...`).
    #[wire(beside)]
    pub destination_id: String,
    /// New human-readable name, 1 to 255 characters. Null clears it.
    pub display_name: Nullable<String>,
    /// The new base URL of the destination's OTLP/HTTP endpoint. The same rules as on create apply.
    ///
    /// A change of hostname or port first removes every registered header, so send the headers for the
    /// new endpoint in the same request. When the destination has a `traces.endpoint_url`, such a change
    /// must also set `traces.endpoint_url` to a URL with the new hostname and port, or to `null`. A change
    /// of the path alone keeps the headers.
    pub endpoint_url: Option<String>,
    /// Headers to set or remove. The API merges them into the destination's headers by name.
    ///
    /// Names compare case-insensitively. A string value sets or replaces that header. A `null` value
    /// removes it. Headers that you omit don't change. The field itself can't be `null`.
    ///
    /// A request that sets a header value must also include `endpoint_url`. The current URL is accepted.
    ///
    /// The resulting set must stay within the same limits as on create. When the request sets a value,
    /// each stored value that it doesn't set counts as 4,096 bytes toward the 16,384-byte limit, because
    /// you can't read its real length. So to change one header of a destination that has four or more
    /// other headers, send the values of the others again in the same request.
    #[wire(secret)]
    pub headers: Nullable<BTreeMap<String, Option<String>>>,
    /// Whether the destination receives deliveries after the update. The field can't be `null`.
    pub state: Option<TelemetryDestinationStateParams>,
    /// The traces settings to change. Omitted settings keep their stored values.
    ///
    /// `null` sets every traces setting to its create default.
    pub traces: Nullable<TelemetryDestinationTracesParams>,
    /// The new workspace scope, in the same form as on create. The field can't be `null`.
    ///
    /// The API refuses an update that changes the type or sends `workspace_ids` while the destination's
    /// list has more than 750 workspaces.
    pub workspaces: Option<TelemetryDestinationWorkspacesParams>,
    pub(crate) rest: Rest,
}

impl TelemetryDestinationUpdateParams {
    /// Creates the params from the required `destination_id`.
    #[must_use]
    pub fn new(destination_id: impl Into<String>) -> Self {
        Self {
            destination_id: destination_id.into(),
            display_name: Nullable::Unset,
            endpoint_url: None,
            headers: Nullable::Unset,
            state: None,
            traces: Nullable::Unset,
            workspaces: None,
            rest: Rest::NONE,
        }
    }

    /// New human-readable name, 1 to 255 characters. Null clears it.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn display_name(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.display_name = value.into();
        self
    }

    /// The new base URL of the destination's OTLP/HTTP endpoint. The same rules as on create apply.
    ///
    /// See the [`endpoint_url`](field@Self::endpoint_url) field for details.
    #[must_use]
    pub fn endpoint_url(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.endpoint_url = value.into_option();
        self
    }

    /// Headers to set or remove. The API merges them into the destination's headers by name.
    ///
    /// See the [`headers`](field@Self::headers) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn headers(
        mut self,
        value: impl crate::IntoNullable<BTreeMap<String, Option<String>>>,
    ) -> Self {
        self.headers = value.into();
        self
    }

    /// Whether the destination receives deliveries after the update. The field can't be `null`.
    #[must_use]
    pub fn state(mut self, value: impl crate::IntoOption<TelemetryDestinationStateParams>) -> Self {
        self.state = value.into_option();
        self
    }

    /// The traces settings to change. Omitted settings keep their stored values.
    ///
    /// See the [`traces`](field@Self::traces) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn traces(
        mut self,
        value: impl crate::IntoNullable<TelemetryDestinationTracesParams>,
    ) -> Self {
        self.traces = value.into();
        self
    }

    /// The new workspace scope, in the same form as on create. The field can't be `null`.
    ///
    /// See the [`workspaces`](field@Self::workspaces) field for details.
    #[must_use]
    pub fn workspaces(
        mut self,
        value: impl crate::IntoOption<TelemetryDestinationWorkspacesParams>,
    ) -> Self {
        self.workspaces = value.into_option();
        self
    }
}

impl IntoParams<TelemetryDestinationUpdateParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<TelemetryDestinationUpdateParams> {
        TelemetryDestinationUpdateParams::new(self)
    }
}

impl IntoParams<TelemetryDestinationUpdateParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<TelemetryDestinationUpdateParams> {
        TelemetryDestinationUpdateParams::new(self)
    }
}

impl IntoParams<TelemetryDestinationUpdateParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<TelemetryDestinationUpdateParams> {
        TelemetryDestinationUpdateParams::new(self)
    }
}

/// Parameters for [`TelemetryDestinations::list`](crate::resources::organization::telemetry_destinations::TelemetryDestinations::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct TelemetryDestinationListParams {
    /// Number of destinations to return per page, between 1 and 1,000. Defaults to 20\.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// Opaque cursor from a previous response's `next_page`. Leave it out to get the first page.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Return only the destinations that cover at least one of these workspaces (`wrkspc_...`).
    ///
    /// Send at most 100 IDs, as `workspace_ids[]`. A destination covers a workspace when its `workspaces.type`
    /// is `all`, when its `include` list has the workspace, or when its `exclude` list doesn't have it.
    /// Destinations in either state can match. An ID that isn't the ID of one of the organization's workspaces
    /// doesn't match any destination, not even one whose type is `all`.
    ///
    /// Sent as the `workspace_ids[]` query parameter, once for each item.
    pub workspace_ids: Option<Vec<String>>,
}

impl TelemetryDestinationListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of destinations to return per page, between 1 and 1,000. Defaults to 20\.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Opaque cursor from a previous response's `next_page`. Leave it out to get the first page.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Return only the destinations that cover at least one of these workspaces (`wrkspc_...`).
    ///
    /// See the [`workspace_ids`](field@Self::workspace_ids) field for details.
    #[must_use]
    pub fn workspace_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.workspace_ids = value.into_option();
        self
    }

    /// Appends to [`workspace_ids`](field@Self::workspace_ids).
    #[must_use]
    pub fn add_workspace_id(mut self, value: impl Into<String>) -> Self {
        self.workspace_ids
            .get_or_insert_default()
            .push(value.into());
        self
    }
}

/// Parameters for [`TelemetryDestinations::delete`](crate::resources::organization::telemetry_destinations::TelemetryDestinations::delete).
///
/// `destination_id` is the only required value, so the method also accepts it alone: `delete("…")`.
/// This struct exists so that the API can add optional parameters later.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TelemetryDestinationDeleteParams {
    /// ID of the destination (`tdst_...`).
    pub destination_id: String,
}

impl TelemetryDestinationDeleteParams {
    /// Creates the params from the required `destination_id`.
    #[must_use]
    pub fn new(destination_id: impl Into<String>) -> Self {
        Self {
            destination_id: destination_id.into(),
        }
    }
}

impl IntoParams<TelemetryDestinationDeleteParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<TelemetryDestinationDeleteParams> {
        TelemetryDestinationDeleteParams::new(self)
    }
}

impl IntoParams<TelemetryDestinationDeleteParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<TelemetryDestinationDeleteParams> {
        TelemetryDestinationDeleteParams::new(self)
    }
}

impl IntoParams<TelemetryDestinationDeleteParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<TelemetryDestinationDeleteParams> {
        TelemetryDestinationDeleteParams::new(self)
    }
}

/// Parameters for [`TelemetryDestinations::test`](crate::resources::organization::telemetry_destinations::TelemetryDestinations::test).
///
/// `destination_id` is the only required value, so the method also accepts it alone: `test("…")`. This
/// struct exists so that the API can add optional parameters later.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TelemetryDestinationTestParams {
    /// ID of the destination to test (starts with `tdst_`).
    pub destination_id: String,
}

impl TelemetryDestinationTestParams {
    /// Creates the params from the required `destination_id`.
    #[must_use]
    pub fn new(destination_id: impl Into<String>) -> Self {
        Self {
            destination_id: destination_id.into(),
        }
    }
}

impl IntoParams<TelemetryDestinationTestParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<TelemetryDestinationTestParams> {
        TelemetryDestinationTestParams::new(self)
    }
}

impl IntoParams<TelemetryDestinationTestParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<TelemetryDestinationTestParams> {
        TelemetryDestinationTestParams::new(self)
    }
}

impl IntoParams<TelemetryDestinationTestParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<TelemetryDestinationTestParams> {
        TelemetryDestinationTestParams::new(self)
    }
}

impl TelemetryDestinationCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.telemetry_destinations.create",
                    "/v1/organizations/telemetry_destinations",
                )
                .created_id("anthropic.organization.telemetry_destination.id", "id")
            },
            http::Method::POST,
            "/v1/organizations/telemetry_destinations",
        )
        .non_idempotent()
        .json(self)
    }
}

impl TelemetryDestinationRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/telemetry_destinations/{}",
            crate::dispatch::path_segment("destination_id", &self.destination_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.telemetry_destinations.retrieve",
                    "/v1/organizations/telemetry_destinations/{destination_id}",
                )
                .path_ids(&["anthropic.organization.telemetry_destination.id"])
            },
            http::Method::GET,
            path,
        ))
    }
}

impl TelemetryDestinationUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/telemetry_destinations/{}",
            crate::dispatch::path_segment("destination_id", &self.destination_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.telemetry_destinations.update",
                    "/v1/organizations/telemetry_destinations/{destination_id}",
                )
                .path_ids(&["anthropic.organization.telemetry_destination.id"])
            },
            http::Method::POST,
            path,
        )
        .json(self))
    }
}

impl TelemetryDestinationListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.telemetry_destinations.list",
                    "/v1/organizations/telemetry_destinations",
                )
                .query(&["limit", "page", "workspace_ids"])
            },
            http::Method::GET,
            "/v1/organizations/telemetry_destinations",
        )
        .query("limit", &self.limit)
        .query("page", &self.page)
        .query("workspace_ids", &self.workspace_ids)
    }
}

impl TelemetryDestinationDeleteParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/telemetry_destinations/{}",
            crate::dispatch::path_segment("destination_id", &self.destination_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.telemetry_destinations.delete",
                    "/v1/organizations/telemetry_destinations/{destination_id}",
                )
                .path_ids(&["anthropic.organization.telemetry_destination.id"])
            },
            http::Method::DELETE,
            path,
        ))
    }
}

impl TelemetryDestinationTestParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/telemetry_destinations/{}/test",
            crate::dispatch::path_segment("destination_id", &self.destination_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.telemetry_destinations.test",
                    "/v1/organizations/telemetry_destinations/{destination_id}/test",
                )
                .path_ids(&["anthropic.organization.telemetry_destination.id"])
            },
            http::Method::POST,
            path,
        ))
    }
}

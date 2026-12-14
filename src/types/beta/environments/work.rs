// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, collections::BTreeMap, marker::PhantomData};

use serde_json::Value;
use wire_derive::{Object, StringEnum};

use crate::{
    IntoParams,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{UnknownValue, beta::AnthropicBeta},
    wire::{Rest, Wire},
};

/// Work resource representing a unit of work in a self-hosted environment.
///
/// Work items are queued when sessions are created or when long-dormant sessions receive new messages.
/// The environment worker polls for work to execute in a self-hosted sandbox.
///
/// On the wire: a JSON object with `"type": "work"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "work")]
#[non_exhaustive]
pub struct BetaSelfHostedWork {
    /// Work identifier (e.g., 'work_...')
    pub id: String,
    /// RFC 3339 timestamp when the work item was acknowledged and assigned to a self-hosted sandbox
    #[wire(required)]
    pub acknowledged_at: Option<String>,
    /// RFC 3339 timestamp when work was created
    pub created_at: String,
    /// The actual work to be performed
    #[wire(lazy)]
    pub data: Option<BetaSessionWorkData>,
    /// Environment identifier this work belongs to (e.g., `env_...`)
    pub environment_id: String,
    /// RFC 3339 timestamp of the most recent heartbeat
    #[wire(required)]
    pub latest_heartbeat_at: Option<String>,
    /// User-provided metadata key-value pairs associated with this work item
    pub metadata: BTreeMap<String, String>,
    /// Credential payload used by the environment worker to execute this work item. May be populated
    /// when polling for work; null on all other retrieval paths.
    #[wire(required, secret)]
    pub secret: Option<String>,
    /// RFC 3339 timestamp when work execution started
    #[wire(required)]
    pub started_at: Option<String>,
    /// Current state of the work item
    pub state: BetaSelfHostedWorkState,
    /// RFC 3339 timestamp when stop was requested
    #[wire(required)]
    pub stop_requested_at: Option<String>,
    /// RFC 3339 timestamp when work execution stopped
    #[wire(required)]
    pub stopped_at: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaSelfHostedWork {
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

/// Current state of the work item
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaSelfHostedWorkState {
    /// Wire value: `queued`.
    Queued,
    /// Wire value: `starting`.
    Starting,
    /// Wire value: `active`.
    Active,
    /// Wire value: `stopping`.
    Stopping,
    /// Wire value: `stopped`.
    Stopped,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaSelfHostedWorkState {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Queued => "queued",
            Self::Starting => "starting",
            Self::Active => "active",
            Self::Stopping => "stopping",
            Self::Stopped => "stopped",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["queued", "starting", "active", "stopping", "stopped"]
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
            "queued" => Some(Self::Queued),
            "starting" => Some(Self::Starting),
            "active" => Some(Self::Active),
            "stopping" => Some(Self::Stopping),
            "stopped" => Some(Self::Stopped),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaSelfHostedWorkState {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaSelfHostedWorkState {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaSelfHostedWorkState {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaSelfHostedWorkState {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaSelfHostedWorkState {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaSelfHostedWorkState {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Response after recording a heartbeat for a work item.
///
/// On the wire: a JSON object with `"type": "work_heartbeat"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "work_heartbeat")]
#[non_exhaustive]
pub struct BetaSelfHostedWorkHeartbeatResponse {
    /// RFC 3339 timestamp of the most recent heartbeat recorded for this work item, or an empty string
    /// if none has been recorded
    pub last_heartbeat: String,
    /// Whether the heartbeat succeeded in extending the lease
    pub lease_extended: bool,
    /// Current state of the work item (active/stopping/stopped)
    pub state: BetaSelfHostedWorkHeartbeatResponseState,
    /// Effective TTL applied to the lease
    pub ttl_seconds: i64,
    pub(crate) rest: Rest,
}

impl BetaSelfHostedWorkHeartbeatResponse {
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

/// Current state of the work item (active/stopping/stopped)
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaSelfHostedWorkHeartbeatResponseState {
    /// Wire value: `queued`.
    Queued,
    /// Wire value: `starting`.
    Starting,
    /// Wire value: `active`.
    Active,
    /// Wire value: `stopping`.
    Stopping,
    /// Wire value: `stopped`.
    Stopped,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaSelfHostedWorkHeartbeatResponseState {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Queued => "queued",
            Self::Starting => "starting",
            Self::Active => "active",
            Self::Stopping => "stopping",
            Self::Stopped => "stopped",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["queued", "starting", "active", "stopping", "stopped"]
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
            "queued" => Some(Self::Queued),
            "starting" => Some(Self::Starting),
            "active" => Some(Self::Active),
            "stopping" => Some(Self::Stopping),
            "stopped" => Some(Self::Stopped),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaSelfHostedWorkHeartbeatResponseState {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaSelfHostedWorkHeartbeatResponseState {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaSelfHostedWorkHeartbeatResponseState {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaSelfHostedWorkHeartbeatResponseState {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaSelfHostedWorkHeartbeatResponseState {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaSelfHostedWorkHeartbeatResponseState {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Response when listing work items with cursor-based pagination.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaSelfHostedWorkListResponse {
    /// List of work items
    #[wire(lazy)]
    pub data: Vec<BetaSelfHostedWork>,
    /// Opaque cursor for fetching the next page of results
    #[wire(required)]
    pub next_page: Option<String>,
    pub(crate) rest: Rest,
}

/// Statistics about the work queue for an environment.
///
/// On the wire: a JSON object with `"type": "work_queue_stats"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "work_queue_stats")]
#[non_exhaustive]
pub struct BetaSelfHostedWorkQueueStats {
    /// Number of work items waiting to be picked up
    pub depth: i64,
    /// RFC 3339 timestamp of oldest item in the work stream (includes both queued and pending items),
    /// null if stream empty
    #[wire(required)]
    pub oldest_queued_at: Option<String>,
    /// Number of work items being processed (polled but not acknowledged)
    #[wire(default = "0")]
    pub pending: i64,
    /// Number of workers that have polled for work in the last 30 seconds. Requires worker_id to be sent
    /// with poll requests.
    #[wire(required)]
    pub workers_polling: Option<i64>,
    pub(crate) rest: Rest,
}

impl BetaSelfHostedWorkQueueStats {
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

/// Request to stop a work item.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaSelfHostedWorkStopRequest {
    /// If true, immediately stop work without graceful shutdown
    pub force: Option<bool>,
    pub(crate) rest: Rest,
}

/// Request to update work item metadata.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaSelfHostedWorkUpdateRequest {
    /// Metadata patch. Set a key to a string to upsert it, or to null to delete it. Omit the field to
    /// preserve existing metadata.
    pub metadata: BTreeMap<String, Option<String>>,
    pub(crate) rest: Rest,
}

/// Work data for session work items.
///
/// This resource type is used when work represents a session that needs to be executed in a self-hosted environment.
///
/// On the wire: a JSON object with `"type": "session"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "session")]
#[non_exhaustive]
pub struct BetaSessionWorkData {
    /// Session identifier (e.g., 'session_...')
    pub id: String,
    pub(crate) rest: Rest,
}

/// Parameters for [`Work::retrieve`](crate::resources::beta::environments::work::Work::retrieve).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WorkRetrieveParams {
    /// The `environment_id` field.
    pub environment_id: String,
    /// The `work_id` field.
    pub work_id: String,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    pub workspace_id: Option<String>,
}

impl WorkRetrieveParams {
    /// Optional header to specify the beta version(s) you want to use.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// A builder for [`WorkRetrieveParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `environment_id`
/// - `work_id`
#[must_use]
pub struct WorkRetrieveParamsBuilder<_S>(WorkRetrieveParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum environment_id {}

    #[derive(Debug)]
    pub enum work_id {}

    impl WorkRetrieveParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](WorkRetrieveParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> WorkRetrieveParamsBuilder<(Unset<environment_id>, Unset<work_id>)> {
            let blank = Self {
                environment_id: Wire::empty(),
                work_id: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
            };
            WorkRetrieveParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> WorkRetrieveParamsBuilder<(_S1, _S2)> {
    /// Sets [`environment_id`](field@WorkRetrieveParams::environment_id).
    #[inline]
    pub fn environment_id(
        mut self,
        value: impl Into<String>,
    ) -> WorkRetrieveParamsBuilder<(Set, _S2)> {
        self.0.environment_id = value.into();
        WorkRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`work_id`](field@WorkRetrieveParams::work_id).
    #[inline]
    pub fn work_id(mut self, value: impl Into<String>) -> WorkRetrieveParamsBuilder<(_S1, Set)> {
        self.0.work_id = value.into();
        WorkRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> WorkRetrieveParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> WorkRetrieveParamsBuilder<_S> {
    /// Optional header to specify the beta version(s) you want to use.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    #[inline]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.workspace_id(value);
        self
    }

    /// Appends to [`betas`](field@WorkRetrieveParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for WorkRetrieveParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for WorkRetrieveParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("WorkRetrieveParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Work::update`](crate::resources::beta::environments::work::Work::update).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct WorkUpdateParams {
    /// The `environment_id` field.
    #[wire(beside)]
    pub environment_id: String,
    /// The `work_id` field.
    #[wire(beside)]
    pub work_id: String,
    /// Metadata patch. Set a key to a string to upsert it, or to null to delete it. Omit the field to
    /// preserve existing metadata.
    pub metadata: BTreeMap<String, Option<String>>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    #[wire(beside)]
    pub workspace_id: Option<String>,
    pub(crate) rest: Rest,
}

impl WorkUpdateParams {
    /// Metadata patch. Set a key to a string to upsert it, or to null to delete it. Omit the field to
    /// preserve existing metadata.
    #[must_use]
    pub fn metadata(
        mut self,
        value: impl IntoIterator<Item = (impl Into<String>, impl crate::types::TextOrNull)>,
    ) -> Self {
        self.metadata = value
            .into_iter()
            .map(|(key, value)| (key.into(), value.into_option()))
            .collect();
        self.rest.reset(Self::SHAPE, "metadata");
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// A builder for [`WorkUpdateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `environment_id`
/// - `work_id`
/// - `metadata`
#[must_use]
pub struct WorkUpdateParamsBuilder<_S>(WorkUpdateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum environment_id {}

    #[derive(Debug)]
    pub enum work_id {}

    #[derive(Debug)]
    pub enum metadata {}

    impl WorkUpdateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](WorkUpdateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> WorkUpdateParamsBuilder<(Unset<environment_id>, Unset<work_id>, Unset<metadata>)>
        {
            let blank = Self {
                environment_id: Wire::empty(),
                work_id: Wire::empty(),
                metadata: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
                rest: Rest::NONE,
            };
            WorkUpdateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3> WorkUpdateParamsBuilder<(_S1, _S2, _S3)> {
    /// Sets [`environment_id`](field@WorkUpdateParams::environment_id).
    #[inline]
    pub fn environment_id(
        mut self,
        value: impl Into<String>,
    ) -> WorkUpdateParamsBuilder<(Set, _S2, _S3)> {
        self.0.environment_id = value.into();
        WorkUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`work_id`](field@WorkUpdateParams::work_id).
    #[inline]
    pub fn work_id(mut self, value: impl Into<String>) -> WorkUpdateParamsBuilder<(_S1, Set, _S3)> {
        self.0.work_id = value.into();
        WorkUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Metadata patch. Set a key to a string to upsert it, or to null to delete it. Omit the field to
    /// preserve existing metadata.
    #[inline]
    pub fn metadata(
        mut self,
        value: impl IntoIterator<Item = (impl Into<String>, impl crate::types::TextOrNull)>,
    ) -> WorkUpdateParamsBuilder<(_S1, _S2, Set)> {
        self.0 = self.0.metadata(value);
        WorkUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> WorkUpdateParams
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
    {
        self.0
    }
}

impl<_S> WorkUpdateParamsBuilder<_S> {
    /// Optional header to specify the beta version(s) you want to use.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    #[inline]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.workspace_id(value);
        self
    }

    /// Appends to [`betas`](field@WorkUpdateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`WorkUpdateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for WorkUpdateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for WorkUpdateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("WorkUpdateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Work::list`](crate::resources::beta::environments::work::Work::list).
///
/// `environment_id` is the only required value, so the method also accepts it alone: `list("…")`. Use
/// this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WorkListParams {
    /// The `environment_id` field.
    pub environment_id: String,
    /// Maximum number of work items to return
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Opaque cursor from previous response for pagination
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl WorkListParams {
    /// Creates the params from the required `environment_id`.
    #[must_use]
    pub fn new(environment_id: impl Into<String>) -> Self {
        Self {
            environment_id: environment_id.into(),
            limit: None,
            page: None,
            betas: None,
        }
    }

    /// Maximum number of work items to return
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Opaque cursor from previous response for pagination
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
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

impl IntoParams<WorkListParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<WorkListParams> {
        WorkListParams::new(self)
    }
}

impl IntoParams<WorkListParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<WorkListParams> {
        WorkListParams::new(self)
    }
}

impl IntoParams<WorkListParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<WorkListParams> {
        WorkListParams::new(self)
    }
}

/// Parameters for [`Work::ack`](crate::resources::beta::environments::work::Work::ack).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WorkAckParams {
    /// The `environment_id` field.
    pub environment_id: String,
    /// The `work_id` field.
    pub work_id: String,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl WorkAckParams {
    /// Optional header to specify the beta version(s) you want to use.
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

/// A builder for [`WorkAckParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `environment_id`
/// - `work_id`
#[must_use]
pub struct WorkAckParamsBuilder<_S>(WorkAckParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum environment_id {}

    #[derive(Debug)]
    pub enum work_id {}

    impl WorkAckParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](WorkAckParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> WorkAckParamsBuilder<(Unset<environment_id>, Unset<work_id>)> {
            let blank = Self {
                environment_id: Wire::empty(),
                work_id: Wire::empty(),
                betas: Wire::empty(),
            };
            WorkAckParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> WorkAckParamsBuilder<(_S1, _S2)> {
    /// Sets [`environment_id`](field@WorkAckParams::environment_id).
    #[inline]
    pub fn environment_id(mut self, value: impl Into<String>) -> WorkAckParamsBuilder<(Set, _S2)> {
        self.0.environment_id = value.into();
        WorkAckParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`work_id`](field@WorkAckParams::work_id).
    #[inline]
    pub fn work_id(mut self, value: impl Into<String>) -> WorkAckParamsBuilder<(_S1, Set)> {
        self.0.work_id = value.into();
        WorkAckParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> WorkAckParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> WorkAckParamsBuilder<_S> {
    /// Optional header to specify the beta version(s) you want to use.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@WorkAckParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for WorkAckParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for WorkAckParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("WorkAckParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Work::heartbeat`](crate::resources::beta::environments::work::Work::heartbeat).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WorkHeartbeatParams {
    /// The `environment_id` field.
    pub environment_id: String,
    /// The `work_id` field.
    pub work_id: String,
    /// Desired TTL in seconds
    ///
    /// Sent as the `desired_ttl_seconds` query parameter.
    pub desired_ttl_seconds: Option<i64>,
    /// Expected last_heartbeat for conditional update (optimistic concurrency). Use literal 'NO_HEARTBEAT'
    /// to claim an unclaimed lease (first heartbeat). For subsequent heartbeats, echo the server's previous
    /// last_heartbeat value exactly. Returns 412 Precondition Failed if the actual value doesn't match.
    /// The server does not compare the value when the work item is 'stopping' or 'stopped'.
    ///
    /// Sent as the `expected_last_heartbeat` query parameter.
    pub expected_last_heartbeat: Option<String>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl WorkHeartbeatParams {
    /// Desired TTL in seconds
    #[must_use]
    pub fn desired_ttl_seconds(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.desired_ttl_seconds = value.into_option();
        self
    }

    /// Expected last_heartbeat for conditional update (optimistic concurrency). Use literal 'NO_HEARTBEAT'
    /// to claim an unclaimed lease (first heartbeat). For subsequent heartbeats, echo the server's previous
    /// last_heartbeat value exactly. Returns 412 Precondition Failed if the actual value doesn't match.
    /// The server does not compare the value when the work item is 'stopping' or 'stopped'.
    #[must_use]
    pub fn expected_last_heartbeat(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.expected_last_heartbeat = value.into_option();
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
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

/// A builder for [`WorkHeartbeatParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `environment_id`
/// - `work_id`
#[must_use]
pub struct WorkHeartbeatParamsBuilder<_S>(WorkHeartbeatParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum environment_id {}

    #[derive(Debug)]
    pub enum work_id {}

    impl WorkHeartbeatParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](WorkHeartbeatParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> WorkHeartbeatParamsBuilder<(Unset<environment_id>, Unset<work_id>)> {
            let blank = Self {
                environment_id: Wire::empty(),
                work_id: Wire::empty(),
                desired_ttl_seconds: Wire::empty(),
                expected_last_heartbeat: Wire::empty(),
                betas: Wire::empty(),
            };
            WorkHeartbeatParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> WorkHeartbeatParamsBuilder<(_S1, _S2)> {
    /// Sets [`environment_id`](field@WorkHeartbeatParams::environment_id).
    #[inline]
    pub fn environment_id(
        mut self,
        value: impl Into<String>,
    ) -> WorkHeartbeatParamsBuilder<(Set, _S2)> {
        self.0.environment_id = value.into();
        WorkHeartbeatParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`work_id`](field@WorkHeartbeatParams::work_id).
    #[inline]
    pub fn work_id(mut self, value: impl Into<String>) -> WorkHeartbeatParamsBuilder<(_S1, Set)> {
        self.0.work_id = value.into();
        WorkHeartbeatParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> WorkHeartbeatParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> WorkHeartbeatParamsBuilder<_S> {
    /// Desired TTL in seconds
    #[inline]
    pub fn desired_ttl_seconds(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.0 = self.0.desired_ttl_seconds(value);
        self
    }

    /// Expected last_heartbeat for conditional update (optimistic concurrency). Use literal 'NO_HEARTBEAT'
    /// to claim an unclaimed lease (first heartbeat). For subsequent heartbeats, echo the server's previous
    /// last_heartbeat value exactly. Returns 412 Precondition Failed if the actual value doesn't match.
    /// The server does not compare the value when the work item is 'stopping' or 'stopped'.
    #[inline]
    pub fn expected_last_heartbeat(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.expected_last_heartbeat(value);
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@WorkHeartbeatParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for WorkHeartbeatParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for WorkHeartbeatParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("WorkHeartbeatParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Work::poll`](crate::resources::beta::environments::work::Work::poll).
///
/// `environment_id` is the only required value, so the method also accepts it alone: `poll("…")`. Use
/// this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WorkPollParams {
    /// The `environment_id` field.
    pub environment_id: String,
    /// How long to wait for work to arrive before returning. Must be 1-999 in milliseconds. Defaults
    /// to non-blocking (returns immediately if no work is available).
    ///
    /// Sent as the `block_ms` query parameter.
    pub block_ms: Option<i64>,
    /// Reclaim unacknowledged work items older than this many milliseconds. If omitted, uses the default (5000ms).
    ///
    /// Sent as the `reclaim_older_than_ms` query parameter.
    pub reclaim_older_than_ms: Option<i64>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Unique identifier for the specific worker polling, used to track aggregated environment-level
    /// work metrics in Console
    ///
    /// Sent in the `Anthropic-Worker-ID` header.
    pub anthropic_worker_id: Option<String>,
}

impl WorkPollParams {
    /// Creates the params from the required `environment_id`.
    #[must_use]
    pub fn new(environment_id: impl Into<String>) -> Self {
        Self {
            environment_id: environment_id.into(),
            block_ms: None,
            reclaim_older_than_ms: None,
            betas: None,
            anthropic_worker_id: None,
        }
    }

    /// How long to wait for work to arrive before returning. Must be 1-999 in milliseconds. Defaults
    /// to non-blocking (returns immediately if no work is available).
    #[must_use]
    pub fn block_ms(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.block_ms = value.into_option();
        self
    }

    /// Reclaim unacknowledged work items older than this many milliseconds. If omitted, uses the default (5000ms).
    #[must_use]
    pub fn reclaim_older_than_ms(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.reclaim_older_than_ms = value.into_option();
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Unique identifier for the specific worker polling, used to track aggregated environment-level
    /// work metrics in Console
    #[must_use]
    pub fn anthropic_worker_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.anthropic_worker_id = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<WorkPollParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<WorkPollParams> {
        WorkPollParams::new(self)
    }
}

impl IntoParams<WorkPollParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<WorkPollParams> {
        WorkPollParams::new(self)
    }
}

impl IntoParams<WorkPollParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<WorkPollParams> {
        WorkPollParams::new(self)
    }
}

/// Parameters for [`Work::stats`](crate::resources::beta::environments::work::Work::stats).
///
/// `environment_id` is the only required value, so the method also accepts it alone: `stats("…")`. Use
/// this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WorkStatsParams {
    /// The `environment_id` field.
    pub environment_id: String,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    pub workspace_id: Option<String>,
}

impl WorkStatsParams {
    /// Creates the params from the required `environment_id`.
    #[must_use]
    pub fn new(environment_id: impl Into<String>) -> Self {
        Self {
            environment_id: environment_id.into(),
            betas: None,
            workspace_id: None,
        }
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<WorkStatsParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<WorkStatsParams> {
        WorkStatsParams::new(self)
    }
}

impl IntoParams<WorkStatsParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<WorkStatsParams> {
        WorkStatsParams::new(self)
    }
}

impl IntoParams<WorkStatsParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<WorkStatsParams> {
        WorkStatsParams::new(self)
    }
}

/// Parameters for [`Work::stop`](crate::resources::beta::environments::work::Work::stop).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct WorkStopParams {
    /// The `environment_id` field.
    #[wire(beside)]
    pub environment_id: String,
    /// The `work_id` field.
    #[wire(beside)]
    pub work_id: String,
    /// If true, immediately stop work without graceful shutdown
    pub force: Option<bool>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    #[wire(beside)]
    pub workspace_id: Option<String>,
    pub(crate) rest: Rest,
}

impl WorkStopParams {
    /// If true, immediately stop work without graceful shutdown
    #[must_use]
    pub fn force(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.force = value.into_option();
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// A builder for [`WorkStopParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `environment_id`
/// - `work_id`
#[must_use]
pub struct WorkStopParamsBuilder<_S>(WorkStopParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum environment_id {}

    #[derive(Debug)]
    pub enum work_id {}

    impl WorkStopParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](WorkStopParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> WorkStopParamsBuilder<(Unset<environment_id>, Unset<work_id>)> {
            let blank = Self {
                environment_id: Wire::empty(),
                work_id: Wire::empty(),
                force: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
                rest: Rest::NONE,
            };
            WorkStopParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> WorkStopParamsBuilder<(_S1, _S2)> {
    /// Sets [`environment_id`](field@WorkStopParams::environment_id).
    #[inline]
    pub fn environment_id(mut self, value: impl Into<String>) -> WorkStopParamsBuilder<(Set, _S2)> {
        self.0.environment_id = value.into();
        WorkStopParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`work_id`](field@WorkStopParams::work_id).
    #[inline]
    pub fn work_id(mut self, value: impl Into<String>) -> WorkStopParamsBuilder<(_S1, Set)> {
        self.0.work_id = value.into();
        WorkStopParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> WorkStopParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> WorkStopParamsBuilder<_S> {
    /// If true, immediately stop work without graceful shutdown
    #[inline]
    pub fn force(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.0 = self.0.force(value);
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    #[inline]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.workspace_id(value);
        self
    }

    /// Appends to [`betas`](field@WorkStopParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`WorkStopParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for WorkStopParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for WorkStopParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("WorkStopParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl WorkRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/environments/{}/work/{}",
            crate::dispatch::path_segment("environment_id", &self.environment_id)?,
            crate::dispatch::path_segment("work_id", &self.work_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.environments.work.retrieve",
                    "/v1/environments/{environment_id}/work/{work_id}",
                )
                .path_ids(&["anthropic.environment.id", "anthropic.environment.work.id"])
            },
            http::Method::GET,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl WorkUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/environments/{}/work/{}",
            crate::dispatch::path_segment("environment_id", &self.environment_id)?,
            crate::dispatch::path_segment("work_id", &self.work_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.environments.work.update",
                    "/v1/environments/{environment_id}/work/{work_id}",
                )
                .path_ids(&["anthropic.environment.id", "anthropic.environment.work.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl WorkListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/environments/{}/work",
            crate::dispatch::path_segment("environment_id", &self.environment_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.environments.work.list",
                    "/v1/environments/{environment_id}/work",
                )
                .query(&["limit", "page"])
                .path_ids(&["anthropic.environment.id"])
            },
            http::Method::GET,
            path,
        )
        .query("limit", &self.limit)
        .query("page", &self.page)
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .qualifiers(&[("beta", "true")]))
    }
}

impl WorkAckParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/environments/{}/work/{}/ack",
            crate::dispatch::path_segment("environment_id", &self.environment_id)?,
            crate::dispatch::path_segment("work_id", &self.work_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.environments.work.ack",
                    "/v1/environments/{environment_id}/work/{work_id}/ack",
                )
                .path_ids(&["anthropic.environment.id", "anthropic.environment.work.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .qualifiers(&[("beta", "true")]))
    }
}

impl WorkHeartbeatParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/environments/{}/work/{}/heartbeat",
            crate::dispatch::path_segment("environment_id", &self.environment_id)?,
            crate::dispatch::path_segment("work_id", &self.work_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.environments.work.heartbeat",
                    "/v1/environments/{environment_id}/work/{work_id}/heartbeat",
                )
                .query(&["desired_ttl_seconds", "expected_last_heartbeat"])
                .path_ids(&["anthropic.environment.id", "anthropic.environment.work.id"])
            },
            http::Method::POST,
            path,
        )
        .query("desired_ttl_seconds", &self.desired_ttl_seconds)
        .query("expected_last_heartbeat", &self.expected_last_heartbeat)
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .qualifiers(&[("beta", "true")]))
    }
}

impl WorkPollParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/environments/{}/work/poll",
            crate::dispatch::path_segment("environment_id", &self.environment_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.environments.work.poll",
                    "/v1/environments/{environment_id}/work/poll",
                )
                .query(&["block_ms", "reclaim_older_than_ms"])
                .path_ids(&["anthropic.environment.id"])
            },
            http::Method::GET,
            path,
        )
        .query("block_ms", &self.block_ms)
        .query("reclaim_older_than_ms", &self.reclaim_older_than_ms)
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("Anthropic-Worker-ID", &self.anthropic_worker_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl WorkStatsParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/environments/{}/work/stats",
            crate::dispatch::path_segment("environment_id", &self.environment_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.environments.work.stats",
                    "/v1/environments/{environment_id}/work/stats",
                )
                .path_ids(&["anthropic.environment.id"])
            },
            http::Method::GET,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl WorkStopParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/environments/{}/work/{}/stop",
            crate::dispatch::path_segment("environment_id", &self.environment_id)?,
            crate::dispatch::path_segment("work_id", &self.work_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.environments.work.stop",
                    "/v1/environments/{environment_id}/work/{work_id}/stop",
                )
                .path_ids(&["anthropic.environment.id", "anthropic.environment.work.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

#[doc(no_inline)]
pub use crate::types::beta::BetaHeartbeatPreconditionFailedErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaWorkLeaseState;

#[doc(no_inline)]
pub use crate::types::beta::BetaWorkLeaseStateState;

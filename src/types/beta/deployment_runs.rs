// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use wire_derive::{Object, StringEnum, Union};

use crate::{
    IntoParams, Timestamp,
    dispatch::RequestParts,
    types::{
        UnknownValue, UnknownVariant,
        beta::{AnthropicBeta, agents::BetaManagedAgentsAgentReference},
    },
    wire::Rest,
};

/// The deployment's agent was archived.
///
/// On the wire: a JSON object with `"type": "agent_archived_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "agent_archived_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentArchivedRunErrorObject {
    /// Human-readable error description.
    pub message: String,
    pub(crate) rest: Rest,
}

/// A persistent, append-only record of a single deployment execution. Records session creation success
/// or failure — no session lifecycle tracking.
///
/// On the wire: a JSON object with `"type": "deployment_run"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "deployment_run")]
#[non_exhaustive]
pub struct BetaManagedAgentsDeploymentRun {
    /// Unique identifier for this run (`drun_...`).
    pub id: String,
    /// Snapshot of the agent at fire time. Always fully resolved — deployments pin agent \+ version.
    #[wire(lazy)]
    pub agent: BetaManagedAgentsAgentReference,
    /// Time this run record was persisted.
    pub created_at: Timestamp,
    /// ID of the deployment that produced this run.
    pub deployment_id: String,
    /// Populated on creation failure. Null on success. Exactly one of `session_id` or `error` is non-null.
    #[wire(required, lazy)]
    pub error: Option<BetaManagedAgentsRunError>,
    /// Populated on success. Null on creation failure. Exactly one of `session_id` or `error` is non-null.
    #[wire(required)]
    pub session_id: Option<String>,
    /// What triggered this run and trigger-specific metadata.
    #[wire(lazy)]
    pub trigger_context: BetaManagedAgentsTriggerContext,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsDeploymentRun {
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

/// The deployment's environment was archived.
///
/// On the wire: a JSON object with `"type": "environment_archived_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "environment_archived_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsEnvironmentArchivedRunErrorObject {
    /// Human-readable error description.
    pub message: String,
    pub(crate) rest: Rest,
}

/// The deployment's environment no longer exists.
///
/// On the wire: a JSON object with `"type": "environment_not_found_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "environment_not_found_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsEnvironmentNotFoundRunErrorObject {
    /// Human-readable error description.
    pub message: String,
    pub(crate) rest: Rest,
}

/// A file resource referenced by the deployment no longer exists.
///
/// On the wire: a JSON object with `"type": "file_not_found_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "file_not_found_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsFileNotFoundRunErrorObject {
    /// Human-readable error description.
    pub message: String,
    pub(crate) rest: Rest,
}

/// The run was started manually by creating a session directly against the deployment.
///
/// On the wire: a JSON object with `"type": "manual"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "manual")]
#[non_exhaustive]
pub struct BetaManagedAgentsManualTriggerContext {
    pub(crate) rest: Rest,
}

/// An MCP server host used by the deployment's agent is blocked by the environment's network policy.
///
/// On the wire: a JSON object with `"type": "mcp_egress_blocked_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "mcp_egress_blocked_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpEgressBlockedRunErrorObject {
    /// Human-readable error description.
    pub message: String,
    pub(crate) rest: Rest,
}

/// A memory store referenced by the deployment is archived.
///
/// On the wire: a JSON object with `"type": "memory_store_archived_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "memory_store_archived_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsMemoryStoreArchivedRunErrorObject {
    /// Human-readable error description.
    pub message: String,
    pub(crate) rest: Rest,
}

/// The deployment's organization is disabled.
///
/// On the wire: a JSON object with `"type": "organization_disabled_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "organization_disabled_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsOrganizationDisabledRunErrorObject {
    /// Human-readable error description.
    pub message: String,
    pub(crate) rest: Rest,
}

/// Why the run failed to create a session. The type identifies the failure; message is human-readable detail.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsRunError {
    /// The deployment's environment was archived.
    ///
    /// `"type": "environment_archived_error"`
    #[doc(alias = "environment_archived_error")]
    #[wire("environment_archived_error")]
    EnvironmentArchived(BetaManagedAgentsEnvironmentArchivedRunErrorObject),
    /// The deployment's agent was archived.
    ///
    /// `"type": "agent_archived_error"`
    #[doc(alias = "agent_archived_error")]
    #[wire("agent_archived_error")]
    AgentArchived(BetaManagedAgentsAgentArchivedRunErrorObject),
    /// The deployment's environment no longer exists.
    ///
    /// `"type": "environment_not_found_error"`
    #[doc(alias = "environment_not_found_error")]
    #[wire("environment_not_found_error")]
    EnvironmentNotFound(BetaManagedAgentsEnvironmentNotFoundRunErrorObject),
    /// A vault referenced by the deployment no longer exists.
    ///
    /// `"type": "vault_not_found_error"`
    #[doc(alias = "vault_not_found_error")]
    #[wire("vault_not_found_error")]
    VaultNotFound(BetaManagedAgentsVaultNotFoundRunErrorObject),
    /// A vault referenced by the deployment is archived.
    ///
    /// `"type": "vault_archived_error"`
    #[doc(alias = "vault_archived_error")]
    #[wire("vault_archived_error")]
    VaultArchived(BetaManagedAgentsVaultArchivedRunErrorObject),
    /// A file resource referenced by the deployment no longer exists.
    ///
    /// `"type": "file_not_found_error"`
    #[doc(alias = "file_not_found_error")]
    #[wire("file_not_found_error")]
    FileNotFound(BetaManagedAgentsFileNotFoundRunErrorObject),
    /// A memory store referenced by the deployment is archived.
    ///
    /// `"type": "memory_store_archived_error"`
    #[doc(alias = "memory_store_archived_error")]
    #[wire("memory_store_archived_error")]
    MemoryStoreArchived(BetaManagedAgentsMemoryStoreArchivedRunErrorObject),
    /// A skill referenced by the deployment's agent no longer exists.
    ///
    /// `"type": "skill_not_found_error"`
    #[doc(alias = "skill_not_found_error")]
    #[wire("skill_not_found_error")]
    SkillNotFound(BetaManagedAgentsSkillNotFoundRunErrorObject),
    /// A referenced resource no longer exists and its kind was not reported.
    ///
    /// `"type": "session_resource_not_found_error"`
    #[doc(alias = "session_resource_not_found_error")]
    #[wire("session_resource_not_found_error")]
    SessionResourceNotFound(BetaManagedAgentsSessionResourceNotFoundRunErrorObject),
    /// The deployment's workspace was archived.
    ///
    /// `"type": "workspace_archived_error"`
    #[doc(alias = "workspace_archived_error")]
    #[wire("workspace_archived_error")]
    WorkspaceArchived(BetaManagedAgentsWorkspaceArchivedRunErrorObject),
    /// The deployment's organization is disabled.
    ///
    /// `"type": "organization_disabled_error"`
    #[doc(alias = "organization_disabled_error")]
    #[wire("organization_disabled_error")]
    OrganizationDisabled(BetaManagedAgentsOrganizationDisabledRunErrorObject),
    /// Session creation was rejected due to rate limiting. The schedule keeps firing; subsequent runs
    /// may succeed.
    ///
    /// `"type": "session_rate_limited_error"`
    #[doc(alias = "session_rate_limited_error")]
    #[wire("session_rate_limited_error")]
    SessionRateLimited(BetaManagedAgentsSessionRateLimitedRunErrorObject),
    /// The session create request was rejected with a non-retryable validation error.
    ///
    /// `"type": "session_creation_rejected_error"`
    #[doc(alias = "session_creation_rejected_error")]
    #[wire("session_creation_rejected_error")]
    SessionCreationRejected(BetaManagedAgentsSessionCreationRejectedRunErrorObject),
    /// An unknown or unexpected error caused the run to fail. A fallback variant; clients that do not
    /// recognize a new error type can match on message alone.
    ///
    /// `"type": "unknown_error"`
    #[wire("unknown_error")]
    UnknownError(BetaManagedAgentsUnknownRunErrorObject),
    /// The deployment configures resources, but its environment is self-hosted and cannot mount them.
    ///
    /// `"type": "self_hosted_resources_unsupported_error"`
    #[doc(alias = "self_hosted_resources_unsupported_error")]
    #[wire("self_hosted_resources_unsupported_error")]
    SelfHostedResourcesUnsupported(BetaManagedAgentsSelfHostedResourcesUnsupportedRunErrorObject),
    /// An MCP server host used by the deployment's agent is blocked by the environment's network policy.
    ///
    /// `"type": "mcp_egress_blocked_error"`
    #[doc(alias = "mcp_egress_blocked_error")]
    #[wire("mcp_egress_blocked_error")]
    McpEgressBlocked(BetaManagedAgentsMcpEgressBlockedRunErrorObject),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsRunError {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::EnvironmentArchived(_) => "environment_archived_error",
            Self::AgentArchived(_) => "agent_archived_error",
            Self::EnvironmentNotFound(_) => "environment_not_found_error",
            Self::VaultNotFound(_) => "vault_not_found_error",
            Self::VaultArchived(_) => "vault_archived_error",
            Self::FileNotFound(_) => "file_not_found_error",
            Self::MemoryStoreArchived(_) => "memory_store_archived_error",
            Self::SkillNotFound(_) => "skill_not_found_error",
            Self::SessionResourceNotFound(_) => "session_resource_not_found_error",
            Self::WorkspaceArchived(_) => "workspace_archived_error",
            Self::OrganizationDisabled(_) => "organization_disabled_error",
            Self::SessionRateLimited(_) => "session_rate_limited_error",
            Self::SessionCreationRejected(_) => "session_creation_rejected_error",
            Self::UnknownError(_) => "unknown_error",
            Self::SelfHostedResourcesUnsupported(_) => "self_hosted_resources_unsupported_error",
            Self::McpEgressBlocked(_) => "mcp_egress_blocked_error",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `message` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn message(&self) -> Option<&str> {
        match self {
            Self::EnvironmentArchived(value) => Some(value.message.as_str()),
            Self::AgentArchived(value) => Some(value.message.as_str()),
            Self::EnvironmentNotFound(value) => Some(value.message.as_str()),
            Self::VaultNotFound(value) => Some(value.message.as_str()),
            Self::VaultArchived(value) => Some(value.message.as_str()),
            Self::FileNotFound(value) => Some(value.message.as_str()),
            Self::MemoryStoreArchived(value) => Some(value.message.as_str()),
            Self::SkillNotFound(value) => Some(value.message.as_str()),
            Self::SessionResourceNotFound(value) => Some(value.message.as_str()),
            Self::WorkspaceArchived(value) => Some(value.message.as_str()),
            Self::OrganizationDisabled(value) => Some(value.message.as_str()),
            Self::SessionRateLimited(value) => Some(value.message.as_str()),
            Self::SessionCreationRejected(value) => Some(value.message.as_str()),
            Self::UnknownError(value) => Some(value.message.as_str()),
            Self::SelfHostedResourcesUnsupported(value) => Some(value.message.as_str()),
            Self::McpEgressBlocked(value) => Some(value.message.as_str()),
            Self::Unknown(value) => value.as_json()["message"].as_str(),
        }
    }
}

impl From<BetaManagedAgentsEnvironmentArchivedRunErrorObject> for BetaManagedAgentsRunError {
    #[inline]
    fn from(value: BetaManagedAgentsEnvironmentArchivedRunErrorObject) -> Self {
        Self::EnvironmentArchived(value)
    }
}

impl From<BetaManagedAgentsAgentArchivedRunErrorObject> for BetaManagedAgentsRunError {
    #[inline]
    fn from(value: BetaManagedAgentsAgentArchivedRunErrorObject) -> Self {
        Self::AgentArchived(value)
    }
}

impl From<BetaManagedAgentsEnvironmentNotFoundRunErrorObject> for BetaManagedAgentsRunError {
    #[inline]
    fn from(value: BetaManagedAgentsEnvironmentNotFoundRunErrorObject) -> Self {
        Self::EnvironmentNotFound(value)
    }
}

impl From<BetaManagedAgentsVaultNotFoundRunErrorObject> for BetaManagedAgentsRunError {
    #[inline]
    fn from(value: BetaManagedAgentsVaultNotFoundRunErrorObject) -> Self {
        Self::VaultNotFound(value)
    }
}

impl From<BetaManagedAgentsVaultArchivedRunErrorObject> for BetaManagedAgentsRunError {
    #[inline]
    fn from(value: BetaManagedAgentsVaultArchivedRunErrorObject) -> Self {
        Self::VaultArchived(value)
    }
}

impl From<BetaManagedAgentsFileNotFoundRunErrorObject> for BetaManagedAgentsRunError {
    #[inline]
    fn from(value: BetaManagedAgentsFileNotFoundRunErrorObject) -> Self {
        Self::FileNotFound(value)
    }
}

impl From<BetaManagedAgentsMemoryStoreArchivedRunErrorObject> for BetaManagedAgentsRunError {
    #[inline]
    fn from(value: BetaManagedAgentsMemoryStoreArchivedRunErrorObject) -> Self {
        Self::MemoryStoreArchived(value)
    }
}

impl From<BetaManagedAgentsSkillNotFoundRunErrorObject> for BetaManagedAgentsRunError {
    #[inline]
    fn from(value: BetaManagedAgentsSkillNotFoundRunErrorObject) -> Self {
        Self::SkillNotFound(value)
    }
}

impl From<BetaManagedAgentsSessionResourceNotFoundRunErrorObject> for BetaManagedAgentsRunError {
    #[inline]
    fn from(value: BetaManagedAgentsSessionResourceNotFoundRunErrorObject) -> Self {
        Self::SessionResourceNotFound(value)
    }
}

impl From<BetaManagedAgentsWorkspaceArchivedRunErrorObject> for BetaManagedAgentsRunError {
    #[inline]
    fn from(value: BetaManagedAgentsWorkspaceArchivedRunErrorObject) -> Self {
        Self::WorkspaceArchived(value)
    }
}

impl From<BetaManagedAgentsOrganizationDisabledRunErrorObject> for BetaManagedAgentsRunError {
    #[inline]
    fn from(value: BetaManagedAgentsOrganizationDisabledRunErrorObject) -> Self {
        Self::OrganizationDisabled(value)
    }
}

impl From<BetaManagedAgentsSessionRateLimitedRunErrorObject> for BetaManagedAgentsRunError {
    #[inline]
    fn from(value: BetaManagedAgentsSessionRateLimitedRunErrorObject) -> Self {
        Self::SessionRateLimited(value)
    }
}

impl From<BetaManagedAgentsSessionCreationRejectedRunErrorObject> for BetaManagedAgentsRunError {
    #[inline]
    fn from(value: BetaManagedAgentsSessionCreationRejectedRunErrorObject) -> Self {
        Self::SessionCreationRejected(value)
    }
}

impl From<BetaManagedAgentsUnknownRunErrorObject> for BetaManagedAgentsRunError {
    #[inline]
    fn from(value: BetaManagedAgentsUnknownRunErrorObject) -> Self {
        Self::UnknownError(value)
    }
}

impl From<BetaManagedAgentsSelfHostedResourcesUnsupportedRunErrorObject>
    for BetaManagedAgentsRunError
{
    #[inline]
    fn from(value: BetaManagedAgentsSelfHostedResourcesUnsupportedRunErrorObject) -> Self {
        Self::SelfHostedResourcesUnsupported(value)
    }
}

impl From<BetaManagedAgentsMcpEgressBlockedRunErrorObject> for BetaManagedAgentsRunError {
    #[inline]
    fn from(value: BetaManagedAgentsMcpEgressBlockedRunErrorObject) -> Self {
        Self::McpEgressBlocked(value)
    }
}

/// The run was fired by the deployment's cron schedule.
///
/// On the wire: a JSON object with `"type": "schedule"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "schedule")]
#[non_exhaustive]
pub struct BetaManagedAgentsScheduleTriggerContext {
    /// The UTC instant at which the cron expression matched in the configured timezone, before jitter
    /// is applied. At most one run is recorded per (`deployment_id`, `scheduled_at`) pair.
    pub scheduled_at: Timestamp,
    pub(crate) rest: Rest,
}

/// The deployment configures resources, but its environment is self-hosted and cannot mount them.
///
/// On the wire: a JSON object with `"type": "self_hosted_resources_unsupported_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "self_hosted_resources_unsupported_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsSelfHostedResourcesUnsupportedRunErrorObject {
    /// Human-readable error description.
    pub message: String,
    pub(crate) rest: Rest,
}

/// The session create request was rejected with a non-retryable validation error.
///
/// On the wire: a JSON object with `"type": "session_creation_rejected_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "session_creation_rejected_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionCreationRejectedRunErrorObject {
    /// Human-readable error description.
    pub message: String,
    pub(crate) rest: Rest,
}

/// Session creation was rejected due to rate limiting. The schedule keeps firing; subsequent runs may succeed.
///
/// On the wire: a JSON object with `"type": "session_rate_limited_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "session_rate_limited_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionRateLimitedRunErrorObject {
    /// Human-readable error description.
    pub message: String,
    pub(crate) rest: Rest,
}

/// A referenced resource no longer exists and its kind was not reported.
///
/// On the wire: a JSON object with `"type": "session_resource_not_found_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "session_resource_not_found_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionResourceNotFoundRunErrorObject {
    /// Human-readable error description.
    pub message: String,
    pub(crate) rest: Rest,
}

/// A skill referenced by the deployment's agent no longer exists.
///
/// On the wire: a JSON object with `"type": "skill_not_found_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "skill_not_found_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsSkillNotFoundRunErrorObject {
    /// Human-readable error description.
    pub message: String,
    pub(crate) rest: Rest,
}

/// Describes what triggered a deployment run, with trigger-specific metadata.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsTriggerContext {
    /// The run was fired by the deployment's cron schedule.
    ///
    /// `"type": "schedule"`
    #[wire("schedule")]
    Schedule(BetaManagedAgentsScheduleTriggerContext),
    /// The run was started manually by creating a session directly against the deployment.
    ///
    /// `"type": "manual"`
    #[wire("manual")]
    Manual(BetaManagedAgentsManualTriggerContext),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsTriggerContext {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Schedule(_) => "schedule",
            Self::Manual(_) => "manual",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsScheduleTriggerContext> for BetaManagedAgentsTriggerContext {
    #[inline]
    fn from(value: BetaManagedAgentsScheduleTriggerContext) -> Self {
        Self::Schedule(value)
    }
}

impl From<BetaManagedAgentsManualTriggerContext> for BetaManagedAgentsTriggerContext {
    #[inline]
    fn from(value: BetaManagedAgentsManualTriggerContext) -> Self {
        Self::Manual(value)
    }
}

/// What triggered a deployment run.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaManagedAgentsTriggerType {
    /// The run was fired by the deployment's cron schedule.
    ///
    /// Wire value: `schedule`.
    Schedule,
    /// The run was started manually by creating a session directly against the deployment.
    ///
    /// Wire value: `manual`.
    Manual,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaManagedAgentsTriggerType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Schedule => "schedule",
            Self::Manual => "manual",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["schedule", "manual"]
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
            "schedule" => Some(Self::Schedule),
            "manual" => Some(Self::Manual),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaManagedAgentsTriggerType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaManagedAgentsTriggerType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaManagedAgentsTriggerType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaManagedAgentsTriggerType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaManagedAgentsTriggerType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaManagedAgentsTriggerType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(BetaManagedAgentsTriggerType);

/// An unknown or unexpected error caused the run to fail. A fallback variant; clients that do not recognize
/// a new error type can match on message alone.
///
/// On the wire: a JSON object with `"type": "unknown_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "unknown_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsUnknownRunErrorObject {
    /// Human-readable error description.
    pub message: String,
    pub(crate) rest: Rest,
}

/// A vault referenced by the deployment is archived.
///
/// On the wire: a JSON object with `"type": "vault_archived_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "vault_archived_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsVaultArchivedRunErrorObject {
    /// Human-readable error description.
    pub message: String,
    pub(crate) rest: Rest,
}

/// A vault referenced by the deployment no longer exists.
///
/// On the wire: a JSON object with `"type": "vault_not_found_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "vault_not_found_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsVaultNotFoundRunErrorObject {
    /// Human-readable error description.
    pub message: String,
    pub(crate) rest: Rest,
}

/// The deployment's workspace was archived.
///
/// On the wire: a JSON object with `"type": "workspace_archived_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "workspace_archived_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsWorkspaceArchivedRunErrorObject {
    /// Human-readable error description.
    pub message: String,
    pub(crate) rest: Rest,
}

/// Parameters for [`DeploymentRuns::retrieve`](crate::resources::beta::deployment_runs::DeploymentRuns::retrieve).
///
/// `deployment_run_id` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DeploymentRunRetrieveParams {
    /// Unique identifier of the deployment run.
    pub deployment_run_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

impl DeploymentRunRetrieveParams {
    /// Creates the params from the required `deployment_run_id`.
    #[must_use]
    pub fn new(deployment_run_id: impl Into<String>) -> Self {
        Self {
            deployment_run_id: deployment_run_id.into(),
            betas: None,
            workspace_id: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

impl IntoParams<DeploymentRunRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<DeploymentRunRetrieveParams> {
        DeploymentRunRetrieveParams::new(self)
    }
}

impl IntoParams<DeploymentRunRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<DeploymentRunRetrieveParams> {
        DeploymentRunRetrieveParams::new(self)
    }
}

impl IntoParams<DeploymentRunRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<DeploymentRunRetrieveParams> {
        DeploymentRunRetrieveParams::new(self)
    }
}

/// Parameters for [`DeploymentRuns::list`](crate::resources::beta::deployment_runs::DeploymentRuns::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct DeploymentRunListParams {
    /// Return runs created strictly after this time (exclusive).
    ///
    /// Sent as the `created_at[gt]` query parameter.
    pub created_at_gt: Option<Timestamp>,
    /// Return runs created at or after this time (inclusive).
    ///
    /// Sent as the `created_at[gte]` query parameter.
    pub created_at_gte: Option<Timestamp>,
    /// Return runs created strictly before this time (exclusive).
    ///
    /// Sent as the `created_at[lt]` query parameter.
    pub created_at_lt: Option<Timestamp>,
    /// Return runs created at or before this time (inclusive).
    ///
    /// Sent as the `created_at[lte]` query parameter.
    pub created_at_lte: Option<Timestamp>,
    /// Filter to a specific deployment. Omit to list across all deployments in the workspace. Filtering
    /// by a non-existent `deployment_id` returns 200 with empty data.
    ///
    /// Sent as the `deployment_id` query parameter.
    pub deployment_id: Option<String>,
    /// Filter: true for runs with non-null `error`, false for runs with non-null `session_id`. Omit
    /// for all.
    ///
    /// Sent as the `has_error` query parameter.
    pub has_error: Option<bool>,
    /// Maximum results per page. Default 20, maximum 1000\.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// Opaque pagination cursor. Pass `next_page` from the previous response. Invalid or expired cursors
    /// return 400\.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Filter runs by what triggered them. Omit to return all runs.
    ///
    /// Sent as the `trigger_type` query parameter.
    pub trigger_type: Option<BetaManagedAgentsTriggerType>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

impl DeploymentRunListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Return runs created strictly after this time (exclusive).
    #[must_use]
    pub fn created_at_gt(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_gt = value.into_option();
        self
    }

    /// Return runs created at or after this time (inclusive).
    #[must_use]
    pub fn created_at_gte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_gte = value.into_option();
        self
    }

    /// Return runs created strictly before this time (exclusive).
    #[must_use]
    pub fn created_at_lt(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_lt = value.into_option();
        self
    }

    /// Return runs created at or before this time (inclusive).
    #[must_use]
    pub fn created_at_lte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_lte = value.into_option();
        self
    }

    /// Filter to a specific deployment. Omit to list across all deployments in the workspace. Filtering
    /// by a non-existent `deployment_id` returns 200 with empty data.
    #[must_use]
    pub fn deployment_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.deployment_id = value.into_option();
        self
    }

    /// Filter: true for runs with non-null `error`, false for runs with non-null `session_id`. Omit
    /// for all.
    #[must_use]
    pub fn has_error(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.has_error = value.into_option();
        self
    }

    /// Maximum results per page. Default 20, maximum 1000\.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Opaque pagination cursor. Pass `next_page` from the previous response. Invalid or expired cursors
    /// return 400\.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Filter runs by what triggered them. Omit to return all runs.
    #[must_use]
    pub fn trigger_type(
        mut self,
        value: impl crate::IntoOption<BetaManagedAgentsTriggerType>,
    ) -> Self {
        self.trigger_type = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

impl DeploymentRunRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/deployment_runs/{}",
            crate::dispatch::path_segment("deployment_run_id", &self.deployment_run_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.deployment_runs.retrieve",
                    "/v1/deployment_runs/{deployment_run_id}",
                )
                .path_ids(&["anthropic.deployment_run.id"])
            },
            http::Method::GET,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl DeploymentRunListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.deployment_runs.list",
                    "/v1/deployment_runs",
                )
                .query(&[
                    "created_at[gt]",
                    "created_at[gte]",
                    "created_at[lt]",
                    "created_at[lte]",
                    "deployment_id",
                    "has_error",
                    "limit",
                    "page",
                    "trigger_type",
                ])
            },
            http::Method::GET,
            "/v1/deployment_runs",
        )
        .query("created_at[gt]", &self.created_at_gt)
        .query("created_at[gte]", &self.created_at_gte)
        .query("created_at[lt]", &self.created_at_lt)
        .query("created_at[lte]", &self.created_at_lte)
        .query("deployment_id", &self.deployment_id)
        .query("has_error", &self.has_error)
        .query("limit", &self.limit)
        .query("page", &self.page)
        .query("trigger_type", &self.trigger_type)
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
    }
}

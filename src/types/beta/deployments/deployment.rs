// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// A deployment is a configured instance of an agent — it binds the agent to everything needed to run
/// it autonomously: an environment, credentials, initial events, and an optional schedule.
///
/// On the wire: a JSON object with `"type": "deployment"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "deployment")]
#[non_exhaustive]
pub struct BetaManagedAgentsDeployment {
    /// Unique identifier for this deployment.
    pub id: String,
    /// Reference to the agent this deployment runs, resolved to a concrete version.
    #[wire(lazy)]
    pub agent: BetaManagedAgentsAgentReference,
    /// Time the deployment was archived. Null if not archived.
    #[wire(required)]
    pub archived_at: Option<Timestamp>,
    /// Whether the agent can keep working and respond to messages while its tool calls run. Applies
    /// to each session created from this deployment.
    #[wire(lazy)]
    pub async_tools: Option<BetaManagedAgentsSessionAsyncTools>,
    /// Time the deployment was created.
    pub created_at: Timestamp,
    /// Description of what the deployment does.
    #[wire(required)]
    pub description: Option<String>,
    /// ID of the `environment` where sessions run.
    pub environment_id: String,
    /// Events sent to each session immediately after creation.
    #[wire(lazy)]
    pub initial_events: Vec<BetaManagedAgentsDeploymentInitialEvent>,
    /// Arbitrary key-value metadata. Maximum 16 pairs.
    pub metadata: BTreeMap<String, String>,
    /// Human-readable name.
    pub name: String,
    /// Why the deployment is `paused`. Non-null exactly when `status` is `paused`; null otherwise.
    #[wire(required, lazy)]
    pub paused_reason: Option<BetaManagedAgentsDeploymentPausedReason>,
    /// Resources attached to sessions created from this deployment. Echoes the input minus write-only credentials.
    #[wire(lazy)]
    pub resources: Vec<BetaManagedAgentsSessionResourceConfig>,
    /// Recurring cron schedule. Presence enables scheduled execution; null means manual-only. Includes
    /// computed timestamps (next fire times, last run) on the cron variant.
    #[wire(required, lazy)]
    pub schedule: Option<BetaManagedAgentsSchedule>,
    /// Computed status of the deployment: `active` or `paused`. Archived deployments report `active`
    /// with `archived_at` set.
    pub status: BetaManagedAgentsDeploymentStatus,
    /// Time the deployment was last updated.
    pub updated_at: Timestamp,
    /// Vault IDs supplying stored credentials for sessions created from this deployment.
    pub vault_ids: Vec<String>,
    /// Spend ceiling stamped onto each session created from this deployment. Absent when no budget is set.
    #[wire(lazy)]
    pub budget: Option<BetaManagedAgentsBudget>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsDeployment {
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

/// An event sent to a session immediately after it is created. Supports `user.message`, `user.define_outcome`,
/// and `system.message`.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsDeploymentInitialEvent {
    /// A user message sent to the session.
    ///
    /// `"type": "user.message"`
    #[doc(alias = "user.message")]
    #[wire("user.message")]
    UserMessage(BetaManagedAgentsDeploymentUserMessageEvent),
    /// An outcome the agent should work toward. The agent begins work on receipt.
    ///
    /// `"type": "user.define_outcome"`
    #[doc(alias = "user.define_outcome")]
    #[wire("user.define_outcome")]
    UserDefineOutcome(BetaManagedAgentsDeploymentUserDefineOutcomeEvent),
    /// Privileged context for the accompanying turn and all subsequent turns, appended to the session's
    /// system context as a `role: "system"` turn rather than replacing the top-level system prompt.
    ///
    /// `"type": "system.message"`
    #[doc(alias = "system.message")]
    #[wire("system.message")]
    SystemMessage(BetaManagedAgentsDeploymentSystemMessageEvent),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsDeploymentInitialEvent {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::UserMessage(_) => "user.message",
            Self::UserDefineOutcome(_) => "user.define_outcome",
            Self::SystemMessage(_) => "system.message",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsDeploymentUserMessageEvent> for BetaManagedAgentsDeploymentInitialEvent {
    #[inline]
    fn from(value: BetaManagedAgentsDeploymentUserMessageEvent) -> Self {
        Self::UserMessage(value)
    }
}

impl From<BetaManagedAgentsDeploymentUserDefineOutcomeEvent>
    for BetaManagedAgentsDeploymentInitialEvent
{
    #[inline]
    fn from(value: BetaManagedAgentsDeploymentUserDefineOutcomeEvent) -> Self {
        Self::UserDefineOutcome(value)
    }
}

impl From<BetaManagedAgentsDeploymentSystemMessageEvent>
    for BetaManagedAgentsDeploymentInitialEvent
{
    #[inline]
    fn from(value: BetaManagedAgentsDeploymentSystemMessageEvent) -> Self {
        Self::SystemMessage(value)
    }
}

/// An event sent to a session immediately after it is created. Supports `user.message`, `user.define_outcome`,
/// and `system.message`.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsDeploymentInitialEventParams {
    /// Parameters for sending a user message to the session.
    ///
    /// `"type": "user.message"`
    #[doc(alias = "user.message")]
    #[wire("user.message")]
    UserMessage(BetaManagedAgentsUserMessageEventParams),
    /// Parameters for defining an outcome the agent should work toward. The agent begins work on receipt.
    ///
    /// `"type": "user.define_outcome"`
    #[doc(alias = "user.define_outcome")]
    #[wire("user.define_outcome")]
    UserDefineOutcome(BetaManagedAgentsUserDefineOutcomeEventParams),
    /// Privileged context for the accompanying turn and all subsequent turns, appended to the session's
    /// system context as a `role: "system"` turn rather than replacing the top-level system prompt. At
    /// most one per request: it must be the final event and immediately follow the `user.message`, `user.tool_result`,
    /// or `user.custom_tool_result` it accompanies. Only supported on models that accept mid-conversation
    /// system messages.
    ///
    /// `"type": "system.message"`
    #[doc(alias = "system.message")]
    #[wire("system.message")]
    SystemMessage(BetaManagedAgentsSystemMessageEventParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsDeploymentInitialEventParams {
    /// Creates a value whose `type` field is `user.message`.
    ///
    /// Parameters for sending a user message to the session.
    #[must_use]
    pub fn user_message(
        content: impl crate::types::TextOrList<BetaManagedAgentsUserContentBlock>,
    ) -> Self {
        Self::UserMessage(BetaManagedAgentsUserMessageEventParams::new(content))
    }

    /// Creates a value whose `type` field is `user.define_outcome`.
    ///
    /// Parameters for defining an outcome the agent should work toward. The agent begins work on receipt.
    #[must_use]
    pub fn user_define_outcome(
        description: impl Into<String>,
        rubric: impl Into<BetaManagedAgentsRubricParams>,
    ) -> Self {
        Self::UserDefineOutcome(
            BetaManagedAgentsUserDefineOutcomeEventParams::builder()
                .description(description)
                .rubric(rubric)
                .build(),
        )
    }

    /// Creates a value whose `type` field is `system.message`.
    ///
    /// Privileged context for the accompanying turn and all subsequent turns, appended to the session's
    /// system context as a `role: "system"` turn rather than replacing the top-level system prompt. At
    /// most one per request: it must be the final event and immediately follow the `user.message`, `user.tool_result`,
    /// or `user.custom_tool_result` it accompanies. Only supported on models that accept mid-conversation
    /// system messages.
    #[must_use]
    pub fn system_message(
        content: impl crate::types::TextOrList<BetaManagedAgentsSystemContentBlock>,
    ) -> Self {
        Self::SystemMessage(BetaManagedAgentsSystemMessageEventParams::new(content))
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::UserMessage(_) => "user.message",
            Self::UserDefineOutcome(_) => "user.define_outcome",
            Self::SystemMessage(_) => "system.message",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsUserMessageEventParams>
    for BetaManagedAgentsDeploymentInitialEventParams
{
    #[inline]
    fn from(value: BetaManagedAgentsUserMessageEventParams) -> Self {
        Self::UserMessage(value)
    }
}

impl From<BetaManagedAgentsUserDefineOutcomeEventParams>
    for BetaManagedAgentsDeploymentInitialEventParams
{
    #[inline]
    fn from(value: BetaManagedAgentsUserDefineOutcomeEventParams) -> Self {
        Self::UserDefineOutcome(value)
    }
}

impl From<BetaManagedAgentsSystemMessageEventParams>
    for BetaManagedAgentsDeploymentInitialEventParams
{
    #[inline]
    fn from(value: BetaManagedAgentsSystemMessageEventParams) -> Self {
        Self::SystemMessage(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsDeploymentInitialEventParams {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: serde_json::Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

/// Why a deployment is paused. Non-null exactly when `status` is `paused`.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsDeploymentPausedReason {
    /// The caller invoked the pause endpoint on the deployment.
    ///
    /// `"type": "manual"`
    #[wire("manual")]
    Manual(BetaManagedAgentsManualDeploymentPausedReason),
    /// A scheduled fire recorded a failed run whose error auto-pauses the deployment.
    ///
    /// `"type": "error"`
    #[wire("error")]
    Error(BetaManagedAgentsErrorDeploymentPausedReason),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsDeploymentPausedReason {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Manual(_) => "manual",
            Self::Error(_) => "error",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsManualDeploymentPausedReason>
    for BetaManagedAgentsDeploymentPausedReason
{
    #[inline]
    fn from(value: BetaManagedAgentsManualDeploymentPausedReason) -> Self {
        Self::Manual(value)
    }
}

impl From<BetaManagedAgentsErrorDeploymentPausedReason>
    for BetaManagedAgentsDeploymentPausedReason
{
    #[inline]
    fn from(value: BetaManagedAgentsErrorDeploymentPausedReason) -> Self {
        Self::Error(value)
    }
}

/// The error that triggered an auto-pause. Matches the failed run's `error.type`.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsDeploymentPausedReasonErrorObject {
    /// The deployment's environment was archived.
    ///
    /// `"type": "environment_archived_error"`
    #[doc(alias = "environment_archived_error")]
    #[wire("environment_archived_error")]
    EnvironmentArchived(BetaManagedAgentsEnvironmentArchivedDeploymentPausedReasonErrorObject),
    /// The deployment's agent was archived.
    ///
    /// `"type": "agent_archived_error"`
    #[doc(alias = "agent_archived_error")]
    #[wire("agent_archived_error")]
    AgentArchived(BetaManagedAgentsAgentArchivedDeploymentPausedReasonErrorObject),
    /// The deployment's environment no longer exists.
    ///
    /// `"type": "environment_not_found_error"`
    #[doc(alias = "environment_not_found_error")]
    #[wire("environment_not_found_error")]
    EnvironmentNotFound(BetaManagedAgentsEnvironmentNotFoundDeploymentPausedReasonErrorObject),
    /// A vault referenced by the deployment no longer exists.
    ///
    /// `"type": "vault_not_found_error"`
    #[doc(alias = "vault_not_found_error")]
    #[wire("vault_not_found_error")]
    VaultNotFound(BetaManagedAgentsVaultNotFoundDeploymentPausedReasonErrorObject),
    /// A file resource referenced by the deployment no longer exists.
    ///
    /// `"type": "file_not_found_error"`
    #[doc(alias = "file_not_found_error")]
    #[wire("file_not_found_error")]
    FileNotFound(BetaManagedAgentsFileNotFoundDeploymentPausedReasonErrorObject),
    /// A referenced resource no longer exists and its kind was not reported.
    ///
    /// `"type": "session_resource_not_found_error"`
    #[doc(alias = "session_resource_not_found_error")]
    #[wire("session_resource_not_found_error")]
    SessionResourceNotFound(
        BetaManagedAgentsSessionResourceNotFoundDeploymentPausedReasonErrorObject,
    ),
    /// The deployment's workspace was archived.
    ///
    /// `"type": "workspace_archived_error"`
    #[doc(alias = "workspace_archived_error")]
    #[wire("workspace_archived_error")]
    WorkspaceArchived(BetaManagedAgentsWorkspaceArchivedDeploymentPausedReasonErrorObject),
    /// The deployment's organization is disabled.
    ///
    /// `"type": "organization_disabled_error"`
    #[doc(alias = "organization_disabled_error")]
    #[wire("organization_disabled_error")]
    OrganizationDisabled(BetaManagedAgentsOrganizationDisabledDeploymentPausedReasonErrorObject),
    /// A memory store referenced by the deployment is archived.
    ///
    /// `"type": "memory_store_archived_error"`
    #[doc(alias = "memory_store_archived_error")]
    #[wire("memory_store_archived_error")]
    MemoryStoreArchived(BetaManagedAgentsMemoryStoreArchivedDeploymentPausedReasonErrorObject),
    /// A skill referenced by the deployment's agent no longer exists.
    ///
    /// `"type": "skill_not_found_error"`
    #[doc(alias = "skill_not_found_error")]
    #[wire("skill_not_found_error")]
    SkillNotFound(BetaManagedAgentsSkillNotFoundDeploymentPausedReasonErrorObject),
    /// A vault referenced by the deployment is archived.
    ///
    /// `"type": "vault_archived_error"`
    #[doc(alias = "vault_archived_error")]
    #[wire("vault_archived_error")]
    VaultArchived(BetaManagedAgentsVaultArchivedDeploymentPausedReasonErrorObject),
    /// An unrecognized error auto-paused the deployment. A fallback variant; matches a run whose `error.type`
    /// is `unknown_error`.
    ///
    /// `"type": "unknown_error"`
    #[wire("unknown_error")]
    UnknownError(BetaManagedAgentsUnknownDeploymentPausedReasonErrorObject),
    /// The deployment configures resources, but its environment is self-hosted and cannot mount them.
    ///
    /// `"type": "self_hosted_resources_unsupported_error"`
    #[doc(alias = "self_hosted_resources_unsupported_error")]
    #[wire("self_hosted_resources_unsupported_error")]
    SelfHostedResourcesUnsupported(
        BetaManagedAgentsSelfHostedResourcesUnsupportedDeploymentPausedReasonErrorObject,
    ),
    /// An MCP server host used by the deployment's agent is blocked by the environment's network policy.
    ///
    /// `"type": "mcp_egress_blocked_error"`
    #[doc(alias = "mcp_egress_blocked_error")]
    #[wire("mcp_egress_blocked_error")]
    McpEgressBlocked(BetaManagedAgentsMcpEgressBlockedDeploymentPausedReasonErrorObject),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsDeploymentPausedReasonErrorObject {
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
            Self::FileNotFound(_) => "file_not_found_error",
            Self::SessionResourceNotFound(_) => "session_resource_not_found_error",
            Self::WorkspaceArchived(_) => "workspace_archived_error",
            Self::OrganizationDisabled(_) => "organization_disabled_error",
            Self::MemoryStoreArchived(_) => "memory_store_archived_error",
            Self::SkillNotFound(_) => "skill_not_found_error",
            Self::VaultArchived(_) => "vault_archived_error",
            Self::UnknownError(_) => "unknown_error",
            Self::SelfHostedResourcesUnsupported(_) => "self_hosted_resources_unsupported_error",
            Self::McpEgressBlocked(_) => "mcp_egress_blocked_error",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsEnvironmentArchivedDeploymentPausedReasonErrorObject>
    for BetaManagedAgentsDeploymentPausedReasonErrorObject
{
    #[inline]
    fn from(value: BetaManagedAgentsEnvironmentArchivedDeploymentPausedReasonErrorObject) -> Self {
        Self::EnvironmentArchived(value)
    }
}

impl From<BetaManagedAgentsAgentArchivedDeploymentPausedReasonErrorObject>
    for BetaManagedAgentsDeploymentPausedReasonErrorObject
{
    #[inline]
    fn from(value: BetaManagedAgentsAgentArchivedDeploymentPausedReasonErrorObject) -> Self {
        Self::AgentArchived(value)
    }
}

impl From<BetaManagedAgentsEnvironmentNotFoundDeploymentPausedReasonErrorObject>
    for BetaManagedAgentsDeploymentPausedReasonErrorObject
{
    #[inline]
    fn from(value: BetaManagedAgentsEnvironmentNotFoundDeploymentPausedReasonErrorObject) -> Self {
        Self::EnvironmentNotFound(value)
    }
}

impl From<BetaManagedAgentsVaultNotFoundDeploymentPausedReasonErrorObject>
    for BetaManagedAgentsDeploymentPausedReasonErrorObject
{
    #[inline]
    fn from(value: BetaManagedAgentsVaultNotFoundDeploymentPausedReasonErrorObject) -> Self {
        Self::VaultNotFound(value)
    }
}

impl From<BetaManagedAgentsFileNotFoundDeploymentPausedReasonErrorObject>
    for BetaManagedAgentsDeploymentPausedReasonErrorObject
{
    #[inline]
    fn from(value: BetaManagedAgentsFileNotFoundDeploymentPausedReasonErrorObject) -> Self {
        Self::FileNotFound(value)
    }
}

impl From<BetaManagedAgentsSessionResourceNotFoundDeploymentPausedReasonErrorObject>
    for BetaManagedAgentsDeploymentPausedReasonErrorObject
{
    #[inline]
    fn from(
        value: BetaManagedAgentsSessionResourceNotFoundDeploymentPausedReasonErrorObject,
    ) -> Self {
        Self::SessionResourceNotFound(value)
    }
}

impl From<BetaManagedAgentsWorkspaceArchivedDeploymentPausedReasonErrorObject>
    for BetaManagedAgentsDeploymentPausedReasonErrorObject
{
    #[inline]
    fn from(value: BetaManagedAgentsWorkspaceArchivedDeploymentPausedReasonErrorObject) -> Self {
        Self::WorkspaceArchived(value)
    }
}

impl From<BetaManagedAgentsOrganizationDisabledDeploymentPausedReasonErrorObject>
    for BetaManagedAgentsDeploymentPausedReasonErrorObject
{
    #[inline]
    fn from(value: BetaManagedAgentsOrganizationDisabledDeploymentPausedReasonErrorObject) -> Self {
        Self::OrganizationDisabled(value)
    }
}

impl From<BetaManagedAgentsMemoryStoreArchivedDeploymentPausedReasonErrorObject>
    for BetaManagedAgentsDeploymentPausedReasonErrorObject
{
    #[inline]
    fn from(value: BetaManagedAgentsMemoryStoreArchivedDeploymentPausedReasonErrorObject) -> Self {
        Self::MemoryStoreArchived(value)
    }
}

impl From<BetaManagedAgentsSkillNotFoundDeploymentPausedReasonErrorObject>
    for BetaManagedAgentsDeploymentPausedReasonErrorObject
{
    #[inline]
    fn from(value: BetaManagedAgentsSkillNotFoundDeploymentPausedReasonErrorObject) -> Self {
        Self::SkillNotFound(value)
    }
}

impl From<BetaManagedAgentsVaultArchivedDeploymentPausedReasonErrorObject>
    for BetaManagedAgentsDeploymentPausedReasonErrorObject
{
    #[inline]
    fn from(value: BetaManagedAgentsVaultArchivedDeploymentPausedReasonErrorObject) -> Self {
        Self::VaultArchived(value)
    }
}

impl From<BetaManagedAgentsUnknownDeploymentPausedReasonErrorObject>
    for BetaManagedAgentsDeploymentPausedReasonErrorObject
{
    #[inline]
    fn from(value: BetaManagedAgentsUnknownDeploymentPausedReasonErrorObject) -> Self {
        Self::UnknownError(value)
    }
}

impl From<BetaManagedAgentsSelfHostedResourcesUnsupportedDeploymentPausedReasonErrorObject>
    for BetaManagedAgentsDeploymentPausedReasonErrorObject
{
    #[inline]
    fn from(
        value: BetaManagedAgentsSelfHostedResourcesUnsupportedDeploymentPausedReasonErrorObject,
    ) -> Self {
        Self::SelfHostedResourcesUnsupported(value)
    }
}

impl From<BetaManagedAgentsMcpEgressBlockedDeploymentPausedReasonErrorObject>
    for BetaManagedAgentsDeploymentPausedReasonErrorObject
{
    #[inline]
    fn from(value: BetaManagedAgentsMcpEgressBlockedDeploymentPausedReasonErrorObject) -> Self {
        Self::McpEgressBlocked(value)
    }
}

/// Lifecycle status of a deployment.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaManagedAgentsDeploymentStatus {
    /// The deployment is active and can run sessions. Archived deployments also report this status;
    /// check `archived_at` to distinguish them.
    ///
    /// Wire value: `active`.
    Active,
    /// The deployment is paused. Autonomous triggers are suppressed; manual runs are still permitted.
    ///
    /// Wire value: `paused`.
    Paused,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaManagedAgentsDeploymentStatus {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Active => "active",
            Self::Paused => "paused",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["active", "paused"]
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
            "active" => Some(Self::Active),
            "paused" => Some(Self::Paused),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaManagedAgentsDeploymentStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaManagedAgentsDeploymentStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaManagedAgentsDeploymentStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaManagedAgentsDeploymentStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaManagedAgentsDeploymentStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaManagedAgentsDeploymentStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(BetaManagedAgentsDeploymentStatus);

/// Privileged context for the accompanying turn and all subsequent turns, appended to the session's
/// system context as a `role: "system"` turn rather than replacing the top-level system prompt.
///
/// On the wire: a JSON object with `"type": "system.message"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "system.message")]
#[non_exhaustive]
pub struct BetaManagedAgentsDeploymentSystemMessageEvent {
    /// System content blocks to append. Text-only.
    #[wire(lazy)]
    pub content: Vec<BetaManagedAgentsSystemContentBlock>,
    pub(crate) rest: Rest,
}

/// An outcome the agent should work toward. The agent begins work on receipt.
///
/// On the wire: a JSON object with `"type": "user.define_outcome"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "user.define_outcome")]
#[non_exhaustive]
pub struct BetaManagedAgentsDeploymentUserDefineOutcomeEvent {
    /// What the agent should produce. This is the task specification.
    pub description: String,
    /// How to grade the outcome. Text or file reference.
    #[wire(lazy)]
    pub rubric: BetaManagedAgentsRubric,
    /// Eval→revision cycles before giving up. Default 3, max 20\.
    pub max_iterations: Option<i32>,
    pub(crate) rest: Rest,
}

/// A user message sent to the session.
///
/// On the wire: a JSON object with `"type": "user.message"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "user.message")]
#[non_exhaustive]
pub struct BetaManagedAgentsDeploymentUserMessageEvent {
    /// Array of content blocks for the user message.
    #[wire(lazy)]
    pub content: Vec<BetaManagedAgentsUserContentBlock>,
    pub(crate) rest: Rest,
}

/// Parameters for [`Deployments::create`](crate::resources::beta::deployments::Deployments::create).
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. Unknown keys in deserialized JSON are kept and sent
/// with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct DeploymentCreateParams {
    /// Human-readable name for the deployment.
    pub name: String,
    /// Agent to deploy. Accepts the `agent` ID string, which pins the latest version, or an `agent`
    /// object with both id and version specified. The agent must exist and not be archived.
    pub agent: BetaManagedAgentsAgentUnionParams,
    /// ID of the `environment` defining the container configuration for sessions created from this deployment.
    pub environment_id: String,
    /// Events to send to each session immediately after creation. At least 1, maximum 50\.
    pub initial_events: Vec<BetaManagedAgentsDeploymentInitialEventParams>,
    /// Whether the agent can keep working and respond to messages while its tool calls run. Applies
    /// to each session created from this deployment. With `enabled`, the request gets a 400 if a model
    /// that the agent can use does not support async tools. Defaults to `{"type": "disabled"}`.
    pub async_tools: Option<BetaManagedAgentsSessionAsyncToolsParams>,
    /// Enforced spend ceiling stamped onto each session created from this deployment, copied at session-creation
    /// time. Omit to leave sessions uncapped. The deployment agent's model must have a public list price,
    /// or the request is rejected; a multiagent roster is re-validated in full when each fire copies
    /// the cap, which fails closed the same way.
    pub budget: Nullable<BetaManagedAgentsBudget>,
    /// Description of what the deployment does.
    pub description: Nullable<String>,
    /// Arbitrary key-value metadata. Maximum 16 pairs, keys up to 64 chars, values up to 512 chars.
    pub metadata: Option<BTreeMap<String, String>>,
    /// Resources (e.g. repositories, files) to mount into each session's container. Maximum 500\.
    pub resources: Option<Vec<BetaManagedAgentsSessionResourceParams>>,
    /// Optional recurring cron schedule. When present, the deployment fires automatically. Both expression
    /// and timezone are required when schedule is set.
    pub schedule: Nullable<BetaManagedAgentsScheduleParams>,
    /// Vault IDs for stored credentials the agent can use during sessions created from this deployment.
    /// Maximum 50\.
    pub vault_ids: Option<Vec<String>>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

impl DeploymentCreateParams {
    /// Human-readable name for the deployment.
    #[must_use]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = value.into();
        self.rest.reset(Self::SHAPE, "name");
        self
    }

    /// Agent to deploy. Accepts the `agent` ID string, which pins the latest version, or an `agent`
    /// object with both id and version specified. The agent must exist and not be archived.
    #[must_use]
    pub fn agent(mut self, value: impl Into<BetaManagedAgentsAgentUnionParams>) -> Self {
        self.agent = value.into();
        self.rest.reset(Self::SHAPE, "agent");
        self
    }

    /// ID of the `environment` defining the container configuration for sessions created from this deployment.
    #[must_use]
    pub fn environment_id(mut self, value: impl Into<String>) -> Self {
        self.environment_id = value.into();
        self.rest.reset(Self::SHAPE, "environment_id");
        self
    }

    /// Events to send to each session immediately after creation. At least 1, maximum 50\.
    #[must_use]
    pub fn initial_events(
        mut self,
        value: impl IntoIterator<Item = BetaManagedAgentsDeploymentInitialEventParams>,
    ) -> Self {
        self.initial_events = value.into_iter().collect();
        self.rest.reset(Self::SHAPE, "initial_events");
        self
    }

    /// Whether the agent can keep working and respond to messages while its tool calls run. Applies
    /// to each session created from this deployment. With `enabled`, the request gets a 400 if a model
    /// that the agent can use does not support async tools. Defaults to `{"type": "disabled"}`.
    #[must_use]
    pub fn async_tools(
        mut self,
        value: impl crate::IntoOption<BetaManagedAgentsSessionAsyncToolsParams>,
    ) -> Self {
        self.async_tools = value.into_option();
        self
    }

    /// Enforced spend ceiling stamped onto each session created from this deployment, copied at session-creation
    /// time. Omit to leave sessions uncapped. The deployment agent's model must have a public list price,
    /// or the request is rejected; a multiagent roster is re-validated in full when each fire copies
    /// the cap, which fails closed the same way.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn budget(mut self, value: impl crate::IntoNullable<BetaManagedAgentsBudget>) -> Self {
        self.budget = value.into();
        self
    }

    /// Description of what the deployment does.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn description(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.description = value.into();
        self
    }

    /// Arbitrary key-value metadata. Maximum 16 pairs, keys up to 64 chars, values up to 512 chars.
    #[must_use]
    pub fn metadata(mut self, value: impl crate::IntoOption<BTreeMap<String, String>>) -> Self {
        self.metadata = value.into_option();
        self
    }

    /// Resources (e.g. repositories, files) to mount into each session's container. Maximum 500\.
    #[must_use]
    pub fn resources(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsSessionResourceParams>>,
    ) -> Self {
        self.resources = value.into_option();
        self
    }

    /// Optional recurring cron schedule. When present, the deployment fires automatically. Both expression
    /// and timezone are required when schedule is set.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn schedule(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsScheduleParams>,
    ) -> Self {
        self.schedule = value.into();
        self
    }

    /// Vault IDs for stored credentials the agent can use during sessions created from this deployment.
    /// Maximum 50\.
    #[must_use]
    pub fn vault_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.vault_ids = value.into_option();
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

    /// Appends to [`initial_events`](field@Self::initial_events).
    #[must_use]
    pub fn add_initial_event(
        mut self,
        value: impl Into<BetaManagedAgentsDeploymentInitialEventParams>,
    ) -> Self {
        self.initial_events.push(value.into());
        self
    }

    /// Appends to [`resources`](field@Self::resources).
    #[must_use]
    pub fn add_resource(
        mut self,
        value: impl Into<BetaManagedAgentsSessionResourceParams>,
    ) -> Self {
        self.resources.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`vault_ids`](field@Self::vault_ids).
    #[must_use]
    pub fn add_vault_id(mut self, value: impl Into<String>) -> Self {
        self.vault_ids.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// A builder for [`DeploymentCreateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `name`
/// - `agent`
/// - `environment_id`
/// - `initial_events`
#[must_use]
pub struct DeploymentCreateParamsBuilder<_S>(DeploymentCreateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum name {}

    #[derive(Debug)]
    pub enum agent {}

    #[derive(Debug)]
    pub enum environment_id {}

    #[derive(Debug)]
    pub enum initial_events {}

    impl DeploymentCreateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](DeploymentCreateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> DeploymentCreateParamsBuilder<(
            Unset<name>,
            Unset<agent>,
            Unset<environment_id>,
            Unset<initial_events>,
        )> {
            let blank = Self {
                name: Wire::empty(),
                agent: Wire::empty(),
                environment_id: Wire::empty(),
                initial_events: Wire::empty(),
                async_tools: Wire::empty(),
                budget: Wire::empty(),
                description: Wire::empty(),
                metadata: Wire::empty(),
                resources: Wire::empty(),
                schedule: Wire::empty(),
                vault_ids: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
                rest: Rest::NONE,
            };
            DeploymentCreateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3, _S4> DeploymentCreateParamsBuilder<(_S1, _S2, _S3, _S4)> {
    /// Human-readable name for the deployment.
    #[inline]
    pub fn name(
        mut self,
        value: impl Into<String>,
    ) -> DeploymentCreateParamsBuilder<(Set, _S2, _S3, _S4)> {
        self.0 = self.0.name(value);
        DeploymentCreateParamsBuilder(self.0, PhantomData)
    }

    /// Agent to deploy. Accepts the `agent` ID string, which pins the latest version, or an `agent`
    /// object with both id and version specified. The agent must exist and not be archived.
    #[inline]
    pub fn agent(
        mut self,
        value: impl Into<BetaManagedAgentsAgentUnionParams>,
    ) -> DeploymentCreateParamsBuilder<(_S1, Set, _S3, _S4)> {
        self.0 = self.0.agent(value);
        DeploymentCreateParamsBuilder(self.0, PhantomData)
    }

    /// ID of the `environment` defining the container configuration for sessions created from this deployment.
    #[inline]
    pub fn environment_id(
        mut self,
        value: impl Into<String>,
    ) -> DeploymentCreateParamsBuilder<(_S1, _S2, Set, _S4)> {
        self.0 = self.0.environment_id(value);
        DeploymentCreateParamsBuilder(self.0, PhantomData)
    }

    /// Events to send to each session immediately after creation. At least 1, maximum 50\.
    #[inline]
    pub fn initial_events(
        mut self,
        value: impl IntoIterator<Item = BetaManagedAgentsDeploymentInitialEventParams>,
    ) -> DeploymentCreateParamsBuilder<(_S1, _S2, _S3, Set)> {
        self.0 = self.0.initial_events(value);
        DeploymentCreateParamsBuilder(self.0, PhantomData)
    }

    /// Appends to [`initial_events`](field@DeploymentCreateParams::initial_events).
    #[inline]
    pub fn add_initial_event(
        mut self,
        value: impl Into<BetaManagedAgentsDeploymentInitialEventParams>,
    ) -> DeploymentCreateParamsBuilder<(_S1, _S2, _S3, Set)> {
        self.0 = self.0.add_initial_event(value);
        DeploymentCreateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> DeploymentCreateParams
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
        _S4: IsSet,
    {
        self.0
    }
}

impl<_S> DeploymentCreateParamsBuilder<_S> {
    /// Whether the agent can keep working and respond to messages while its tool calls run. Applies
    /// to each session created from this deployment. With `enabled`, the request gets a 400 if a model
    /// that the agent can use does not support async tools. Defaults to `{"type": "disabled"}`.
    #[inline]
    pub fn async_tools(
        mut self,
        value: impl crate::IntoOption<BetaManagedAgentsSessionAsyncToolsParams>,
    ) -> Self {
        self.0 = self.0.async_tools(value);
        self
    }

    /// Enforced spend ceiling stamped onto each session created from this deployment, copied at session-creation
    /// time. Omit to leave sessions uncapped. The deployment agent's model must have a public list price,
    /// or the request is rejected; a multiagent roster is re-validated in full when each fire copies
    /// the cap, which fails closed the same way.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn budget(mut self, value: impl crate::IntoNullable<BetaManagedAgentsBudget>) -> Self {
        self.0 = self.0.budget(value);
        self
    }

    /// Description of what the deployment does.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn description(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.description(value);
        self
    }

    /// Arbitrary key-value metadata. Maximum 16 pairs, keys up to 64 chars, values up to 512 chars.
    #[inline]
    pub fn metadata(mut self, value: impl crate::IntoOption<BTreeMap<String, String>>) -> Self {
        self.0 = self.0.metadata(value);
        self
    }

    /// Resources (e.g. repositories, files) to mount into each session's container. Maximum 500\.
    #[inline]
    pub fn resources(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsSessionResourceParams>>,
    ) -> Self {
        self.0 = self.0.resources(value);
        self
    }

    /// Optional recurring cron schedule. When present, the deployment fires automatically. Both expression
    /// and timezone are required when schedule is set.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn schedule(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsScheduleParams>,
    ) -> Self {
        self.0 = self.0.schedule(value);
        self
    }

    /// Vault IDs for stored credentials the agent can use during sessions created from this deployment.
    /// Maximum 50\.
    #[inline]
    pub fn vault_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.0 = self.0.vault_ids(value);
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

    /// Appends to [`resources`](field@DeploymentCreateParams::resources).
    #[inline]
    pub fn add_resource(
        mut self,
        value: impl Into<BetaManagedAgentsSessionResourceParams>,
    ) -> Self {
        self.0 = self.0.add_resource(value);
        self
    }

    /// Appends to [`vault_ids`](field@DeploymentCreateParams::vault_ids).
    #[inline]
    pub fn add_vault_id(mut self, value: impl Into<String>) -> Self {
        self.0 = self.0.add_vault_id(value);
        self
    }

    /// Appends to [`betas`](field@DeploymentCreateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`DeploymentCreateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for DeploymentCreateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for DeploymentCreateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("DeploymentCreateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Deployments::retrieve`](crate::resources::beta::deployments::Deployments::retrieve).
///
/// `deployment_id` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DeploymentRetrieveParams {
    /// Unique identifier of the deployment.
    pub deployment_id: String,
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

impl DeploymentRetrieveParams {
    /// Creates the params from the required `deployment_id`.
    #[must_use]
    pub fn new(deployment_id: impl Into<String>) -> Self {
        Self {
            deployment_id: deployment_id.into(),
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

impl IntoParams<DeploymentRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<DeploymentRetrieveParams> {
        DeploymentRetrieveParams::new(self)
    }
}

impl IntoParams<DeploymentRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<DeploymentRetrieveParams> {
        DeploymentRetrieveParams::new(self)
    }
}

impl IntoParams<DeploymentRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<DeploymentRetrieveParams> {
        DeploymentRetrieveParams::new(self)
    }
}

/// Parameters for [`Deployments::update`](crate::resources::beta::deployments::Deployments::update).
///
/// `deployment_id` is the only required value, so the method also accepts it alone: `update("…")`. Use
/// this struct to set optional parameters.
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct DeploymentUpdateParams {
    /// Unique identifier of the deployment to update.
    #[wire(beside)]
    pub deployment_id: String,
    /// Agent to deploy. Accepts the `agent` ID string, which re-pins to the latest version, or an `agent`
    /// object with both id and version specified. Omit to preserve. Cannot be cleared.
    pub agent: Option<BetaManagedAgentsAgentUnionParams>,
    /// Whether the agent in future sessions can keep working and respond to messages while its tool
    /// calls run. With `enabled`, the request gets a 400 if a model that the agent can use does not support
    /// async tools. Omit to preserve; cannot be null. Applies from the next run.
    pub async_tools: Option<BetaManagedAgentsSessionAsyncToolsParams>,
    /// Spend ceiling for future sessions. Full replacement. Omit to preserve; send null to clear (sessions
    /// created afterwards are uncapped). The deployment agent's model must have a public list price,
    /// or the request is rejected; a multiagent roster is re-validated in full when each fire copies
    /// the cap, which fails closed the same way.
    pub budget: Nullable<BetaManagedAgentsBudget>,
    /// Description. Omit to preserve; send empty string or null to clear.
    pub description: Nullable<String>,
    /// ID of the `environment` where sessions run. Omit to preserve. Cannot be cleared.
    pub environment_id: Option<String>,
    /// Initial events. Full replacement. Omit to preserve. Cannot be cleared. At least 1, maximum 50\.
    pub initial_events: Option<Vec<BetaManagedAgentsDeploymentInitialEventParams>>,
    /// Metadata patch. Set a key to a string to upsert it, or to null to delete it. Omit the field to
    /// preserve. The stored bag is limited to 16 keys (up to 64 chars each) with values up to 512 chars.
    pub metadata: Nullable<BTreeMap<String, Option<String>>>,
    /// Human-readable name. Must be non-empty. Omit to preserve. Cannot be cleared.
    pub name: Option<String>,
    /// Session resources. Full replacement. Omit to preserve; send empty array or null to clear. Maximum 500\.
    pub resources: Nullable<Vec<BetaManagedAgentsSessionResourceParams>>,
    /// Cron schedule. Full replacement. Omit to preserve; send null to clear (revert to manual-only).
    pub schedule: Nullable<BetaManagedAgentsScheduleParams>,
    /// Vault IDs. Full replacement. Omit to preserve; send empty array or null to clear. Maximum 50\.
    pub vault_ids: Nullable<Vec<String>>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

impl DeploymentUpdateParams {
    /// Creates the params from the required `deployment_id`.
    #[must_use]
    pub fn new(deployment_id: impl Into<String>) -> Self {
        Self {
            deployment_id: deployment_id.into(),
            agent: None,
            async_tools: None,
            budget: Nullable::Unset,
            description: Nullable::Unset,
            environment_id: None,
            initial_events: None,
            metadata: Nullable::Unset,
            name: None,
            resources: Nullable::Unset,
            schedule: Nullable::Unset,
            vault_ids: Nullable::Unset,
            betas: None,
            workspace_id: None,
            rest: Rest::NONE,
        }
    }

    /// Agent to deploy. Accepts the `agent` ID string, which re-pins to the latest version, or an `agent`
    /// object with both id and version specified. Omit to preserve. Cannot be cleared.
    #[must_use]
    pub fn agent(
        mut self,
        value: impl crate::IntoOption<BetaManagedAgentsAgentUnionParams>,
    ) -> Self {
        self.agent = value.into_option();
        self
    }

    /// Whether the agent in future sessions can keep working and respond to messages while its tool
    /// calls run. With `enabled`, the request gets a 400 if a model that the agent can use does not support
    /// async tools. Omit to preserve; cannot be null. Applies from the next run.
    #[must_use]
    pub fn async_tools(
        mut self,
        value: impl crate::IntoOption<BetaManagedAgentsSessionAsyncToolsParams>,
    ) -> Self {
        self.async_tools = value.into_option();
        self
    }

    /// Spend ceiling for future sessions. Full replacement. Omit to preserve; send null to clear (sessions
    /// created afterwards are uncapped). The deployment agent's model must have a public list price,
    /// or the request is rejected; a multiagent roster is re-validated in full when each fire copies
    /// the cap, which fails closed the same way.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn budget(mut self, value: impl crate::IntoNullable<BetaManagedAgentsBudget>) -> Self {
        self.budget = value.into();
        self
    }

    /// Description. Omit to preserve; send empty string or null to clear.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn description(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.description = value.into();
        self
    }

    /// ID of the `environment` where sessions run. Omit to preserve. Cannot be cleared.
    #[must_use]
    pub fn environment_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.environment_id = value.into_option();
        self
    }

    /// Initial events. Full replacement. Omit to preserve. Cannot be cleared. At least 1, maximum 50\.
    #[must_use]
    pub fn initial_events(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsDeploymentInitialEventParams>>,
    ) -> Self {
        self.initial_events = value.into_option();
        self
    }

    /// Metadata patch. Set a key to a string to upsert it, or to null to delete it. Omit the field to
    /// preserve. The stored bag is limited to 16 keys (up to 64 chars each) with values up to 512 chars.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn metadata(
        mut self,
        value: impl crate::IntoNullable<BTreeMap<String, Option<String>>>,
    ) -> Self {
        self.metadata = value.into();
        self
    }

    /// Human-readable name. Must be non-empty. Omit to preserve. Cannot be cleared.
    #[must_use]
    pub fn name(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.name = value.into_option();
        self
    }

    /// Session resources. Full replacement. Omit to preserve; send empty array or null to clear. Maximum 500\.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn resources(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaManagedAgentsSessionResourceParams>>,
    ) -> Self {
        self.resources = value.into();
        self
    }

    /// Cron schedule. Full replacement. Omit to preserve; send null to clear (revert to manual-only).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn schedule(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsScheduleParams>,
    ) -> Self {
        self.schedule = value.into();
        self
    }

    /// Vault IDs. Full replacement. Omit to preserve; send empty array or null to clear. Maximum 50\.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn vault_ids(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.vault_ids = value.into();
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

    /// Appends to [`initial_events`](field@Self::initial_events) in this request.
    ///
    /// Initial events. Full replacement. Omit to preserve. Cannot be cleared. At least 1, maximum 50\.
    #[must_use]
    pub fn add_initial_event(
        mut self,
        value: impl Into<BetaManagedAgentsDeploymentInitialEventParams>,
    ) -> Self {
        self.initial_events
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`resources`](field@Self::resources) in this request.
    ///
    /// Session resources. Full replacement. Omit to preserve; send empty array or null to clear. Maximum 500\.
    #[must_use]
    pub fn add_resource(
        mut self,
        value: impl Into<BetaManagedAgentsSessionResourceParams>,
    ) -> Self {
        self.resources.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`vault_ids`](field@Self::vault_ids) in this request.
    ///
    /// Vault IDs. Full replacement. Omit to preserve; send empty array or null to clear. Maximum 50\.
    #[must_use]
    pub fn add_vault_id(mut self, value: impl Into<String>) -> Self {
        self.vault_ids.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<DeploymentUpdateParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<DeploymentUpdateParams> {
        DeploymentUpdateParams::new(self)
    }
}

impl IntoParams<DeploymentUpdateParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<DeploymentUpdateParams> {
        DeploymentUpdateParams::new(self)
    }
}

impl IntoParams<DeploymentUpdateParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<DeploymentUpdateParams> {
        DeploymentUpdateParams::new(self)
    }
}

/// Parameters for [`Deployments::list`](crate::resources::beta::deployments::Deployments::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct DeploymentListParams {
    /// Filter by agent ID.
    ///
    /// Sent as the `agent_id` query parameter.
    pub agent_id: Option<String>,
    /// Return deployments created at or after this time (inclusive).
    ///
    /// Sent as the `created_at[gte]` query parameter.
    pub created_at_gte: Option<Timestamp>,
    /// Return deployments created at or before this time (inclusive).
    ///
    /// Sent as the `created_at[lte]` query parameter.
    pub created_at_lte: Option<Timestamp>,
    /// When true, includes archived deployments. Default: false (exclude archived).
    ///
    /// Sent as the `include_archived` query parameter.
    pub include_archived: Option<bool>,
    /// Maximum results per page. Default 20, maximum 100\.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// Opaque pagination cursor.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Filter by status: `active` or `paused`. Omit for both. To include archived deployments, use `include_archived`
    /// instead; the two cannot be combined.
    ///
    /// Sent as the `status` query parameter.
    pub status: Option<BetaManagedAgentsDeploymentStatus>,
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

impl DeploymentListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Filter by agent ID.
    #[must_use]
    pub fn agent_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.agent_id = value.into_option();
        self
    }

    /// Return deployments created at or after this time (inclusive).
    #[must_use]
    pub fn created_at_gte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_gte = value.into_option();
        self
    }

    /// Return deployments created at or before this time (inclusive).
    #[must_use]
    pub fn created_at_lte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_lte = value.into_option();
        self
    }

    /// When true, includes archived deployments. Default: false (exclude archived).
    #[must_use]
    pub fn include_archived(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.include_archived = value.into_option();
        self
    }

    /// Maximum results per page. Default 20, maximum 100\.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Opaque pagination cursor.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Filter by status: `active` or `paused`. Omit for both. To include archived deployments, use `include_archived`
    /// instead; the two cannot be combined.
    #[must_use]
    pub fn status(
        mut self,
        value: impl crate::IntoOption<BetaManagedAgentsDeploymentStatus>,
    ) -> Self {
        self.status = value.into_option();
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

/// Parameters for [`Deployments::archive`](crate::resources::beta::deployments::Deployments::archive).
///
/// `deployment_id` is the only required value, so the method also accepts it alone: `archive("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DeploymentArchiveParams {
    /// Unique identifier of the deployment to archive.
    pub deployment_id: String,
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

impl DeploymentArchiveParams {
    /// Creates the params from the required `deployment_id`.
    #[must_use]
    pub fn new(deployment_id: impl Into<String>) -> Self {
        Self {
            deployment_id: deployment_id.into(),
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

impl IntoParams<DeploymentArchiveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<DeploymentArchiveParams> {
        DeploymentArchiveParams::new(self)
    }
}

impl IntoParams<DeploymentArchiveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<DeploymentArchiveParams> {
        DeploymentArchiveParams::new(self)
    }
}

impl IntoParams<DeploymentArchiveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<DeploymentArchiveParams> {
        DeploymentArchiveParams::new(self)
    }
}

/// Parameters for [`Deployments::pause`](crate::resources::beta::deployments::Deployments::pause).
///
/// `deployment_id` is the only required value, so the method also accepts it alone: `pause("…")`. Use
/// this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DeploymentPauseParams {
    /// Unique identifier of the deployment to pause.
    pub deployment_id: String,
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

impl DeploymentPauseParams {
    /// Creates the params from the required `deployment_id`.
    #[must_use]
    pub fn new(deployment_id: impl Into<String>) -> Self {
        Self {
            deployment_id: deployment_id.into(),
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

impl IntoParams<DeploymentPauseParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<DeploymentPauseParams> {
        DeploymentPauseParams::new(self)
    }
}

impl IntoParams<DeploymentPauseParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<DeploymentPauseParams> {
        DeploymentPauseParams::new(self)
    }
}

impl IntoParams<DeploymentPauseParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<DeploymentPauseParams> {
        DeploymentPauseParams::new(self)
    }
}

/// Parameters for [`Deployments::run`](crate::resources::beta::deployments::Deployments::run).
///
/// `deployment_id` is the only required value, so the method also accepts it alone: `run("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DeploymentRunParams {
    /// Unique identifier of the deployment to run.
    pub deployment_id: String,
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

impl DeploymentRunParams {
    /// Creates the params from the required `deployment_id`.
    #[must_use]
    pub fn new(deployment_id: impl Into<String>) -> Self {
        Self {
            deployment_id: deployment_id.into(),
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

impl IntoParams<DeploymentRunParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<DeploymentRunParams> {
        DeploymentRunParams::new(self)
    }
}

impl IntoParams<DeploymentRunParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<DeploymentRunParams> {
        DeploymentRunParams::new(self)
    }
}

impl IntoParams<DeploymentRunParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<DeploymentRunParams> {
        DeploymentRunParams::new(self)
    }
}

/// Parameters for [`Deployments::unpause`](crate::resources::beta::deployments::Deployments::unpause).
///
/// `deployment_id` is the only required value, so the method also accepts it alone: `unpause("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DeploymentUnpauseParams {
    /// Unique identifier of the deployment to unpause.
    pub deployment_id: String,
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

impl DeploymentUnpauseParams {
    /// Creates the params from the required `deployment_id`.
    #[must_use]
    pub fn new(deployment_id: impl Into<String>) -> Self {
        Self {
            deployment_id: deployment_id.into(),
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

impl IntoParams<DeploymentUnpauseParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<DeploymentUnpauseParams> {
        DeploymentUnpauseParams::new(self)
    }
}

impl IntoParams<DeploymentUnpauseParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<DeploymentUnpauseParams> {
        DeploymentUnpauseParams::new(self)
    }
}

impl IntoParams<DeploymentUnpauseParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<DeploymentUnpauseParams> {
        DeploymentUnpauseParams::new(self)
    }
}

impl DeploymentCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new("anthropic.deployments.create", "/v1/deployments")
                    .created_id("anthropic.deployment.id", "id")
            },
            http::Method::POST,
            "/v1/deployments",
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
        .non_idempotent()
        .json(self)
    }
}

impl DeploymentRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/deployments/{}",
            crate::dispatch::path_segment("deployment_id", &self.deployment_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.deployments.retrieve",
                    "/v1/deployments/{deployment_id}",
                )
                .path_ids(&["anthropic.deployment.id"])
            },
            http::Method::GET,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl DeploymentUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/deployments/{}",
            crate::dispatch::path_segment("deployment_id", &self.deployment_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.deployments.update",
                    "/v1/deployments/{deployment_id}",
                )
                .path_ids(&["anthropic.deployment.id"])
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

impl DeploymentListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new("anthropic.deployments.list", "/v1/deployments")
                    .query(&[
                        "agent_id",
                        "created_at[gte]",
                        "created_at[lte]",
                        "include_archived",
                        "limit",
                        "page",
                        "status",
                    ])
            },
            http::Method::GET,
            "/v1/deployments",
        )
        .query("agent_id", &self.agent_id)
        .query("created_at[gte]", &self.created_at_gte)
        .query("created_at[lte]", &self.created_at_lte)
        .query("include_archived", &self.include_archived)
        .query("limit", &self.limit)
        .query("page", &self.page)
        .query("status", &self.status)
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
    }
}

impl DeploymentArchiveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/deployments/{}/archive",
            crate::dispatch::path_segment("deployment_id", &self.deployment_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.deployments.archive",
                    "/v1/deployments/{deployment_id}/archive",
                )
                .path_ids(&["anthropic.deployment.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl DeploymentPauseParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/deployments/{}/pause",
            crate::dispatch::path_segment("deployment_id", &self.deployment_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.deployments.pause",
                    "/v1/deployments/{deployment_id}/pause",
                )
                .path_ids(&["anthropic.deployment.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl DeploymentRunParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/deployments/{}/run",
            crate::dispatch::path_segment("deployment_id", &self.deployment_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.deployments.run",
                    "/v1/deployments/{deployment_id}/run",
                )
                .path_ids(&["anthropic.deployment.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
        .non_idempotent())
    }
}

impl DeploymentUnpauseParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/deployments/{}/unpause",
            crate::dispatch::path_segment("deployment_id", &self.deployment_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.deployments.unpause",
                    "/v1/deployments/{deployment_id}/unpause",
                )
                .path_ids(&["anthropic.deployment.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

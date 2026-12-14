// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// A Managed Agents `session`.
///
/// On the wire: a JSON object with `"type": "session"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "session")]
#[non_exhaustive]
pub struct BetaManagedAgentsSession {
    /// The `id` field.
    pub id: String,
    /// Resolved `agent` definition for a `session`. Snapshot of the `agent` at `session` creation time.
    #[wire(lazy)]
    pub agent: BetaManagedAgentsSessionAgent,
    /// When the session was archived. Null if not archived.
    #[wire(required)]
    pub archived_at: Option<Timestamp>,
    /// Whether the agent can keep working and respond to messages while its tool calls run.
    #[wire(lazy)]
    pub async_tools: Option<BetaManagedAgentsSessionAsyncTools>,
    /// The session's enforced spend ceiling, or null when no budget is set.
    #[wire(required, lazy)]
    pub budget: Option<BetaManagedAgentsBudget>,
    /// A timestamp in RFC 3339 format
    pub created_at: Timestamp,
    /// The `environment_id` field.
    pub environment_id: String,
    /// The `metadata` field.
    pub metadata: BTreeMap<String, String>,
    /// Per-outcome evaluation state. One entry per `define_outcome` event sent to the session.
    #[wire(lazy)]
    pub outcome_evaluations: Vec<BetaManagedAgentsOutcomeEvaluationResource>,
    /// The `resources` field.
    #[wire(lazy)]
    pub resources: Vec<BetaManagedAgentsSessionResource>,
    /// Timing statistics for the session.
    #[wire(lazy)]
    pub stats: BetaManagedAgentsSessionStats,
    /// The `status` field.
    pub status: BetaManagedAgentsSessionStatus,
    /// The `title` field.
    #[wire(required)]
    pub title: Option<String>,
    /// A timestamp in RFC 3339 format
    pub updated_at: Timestamp,
    /// Cumulative token usage for the session.
    #[wire(lazy)]
    pub usage: BetaManagedAgentsSessionUsage,
    /// Vault IDs attached to the session at creation. Empty when no vaults were supplied.
    pub vault_ids: Vec<String>,
    /// Deployment ID when the session was created from a deployment reference. Null otherwise.
    pub deployment_id: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsSession {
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

/// Resolved `agent` definition for a `session`. Snapshot of the `agent` at `session` creation time.
///
/// On the wire: a JSON object with `"type": "agent"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "agent")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionAgent {
    /// The `id` field.
    pub id: String,
    /// The `description` field.
    #[wire(required)]
    pub description: Option<String>,
    /// Execution principal snapshotted from the agent at session creation. Always present; `{"type": "service_account"}`
    /// when runs carry no customer-named principal.
    #[wire(lazy)]
    pub execution_identity: Option<BetaManagedAgentsExecutionIdentity>,
    /// The `mcp_servers` field.
    #[wire(lazy)]
    pub mcp_servers: Vec<BetaManagedAgentsMcpServer>,
    /// Model identifier and configuration.
    #[wire(lazy)]
    pub model: BetaManagedAgentsModelConfig,
    /// Resolved multiagent orchestration configuration. Null when the agent is single-threaded.
    #[wire(required, lazy)]
    pub multiagent: Option<BetaManagedAgentsSessionMultiagent>,
    /// The `name` field.
    pub name: String,
    /// The `skills` field.
    #[wire(lazy)]
    pub skills: Vec<BetaManagedAgentsSkill>,
    /// The `system` field.
    #[wire(required)]
    pub system: Option<String>,
    /// The `tools` field.
    #[wire(lazy)]
    pub tools: Vec<BetaManagedAgentsAgentTool>,
    /// The `version` field.
    pub version: i32,
    pub(crate) rest: Rest,
}

/// Mid-session agent configuration update. Only `tools` and `mcp_servers` are updatable. Full replacement:
/// the provided array becomes the new value. To preserve existing entries, GET the session, modify the
/// array, and POST it back.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionAgentUpdate {
    /// Replacement MCP server list. Full replacement: the provided array becomes the new value. Send
    /// an empty array to clear; omit to preserve.
    pub mcp_servers: Option<Vec<BetaManagedAgentsMcpServerParams>>,
    /// Replacement tool list. Full replacement: the provided array becomes the new value. Send an empty
    /// array to clear; omit to preserve.
    pub tools: Option<Vec<BetaManagedAgentsAgentToolParams>>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsSessionAgentUpdate {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends to [`mcp_servers`](field@Self::mcp_servers) in this request.
    ///
    /// Replacement MCP server list. Full replacement: the provided array becomes the new value. Send
    /// an empty array to clear; omit to preserve.
    #[must_use]
    pub fn add_mcp_server(mut self, value: impl Into<BetaManagedAgentsMcpServerParams>) -> Self {
        self.mcp_servers.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`tools`](field@Self::tools) in this request.
    ///
    /// Replacement tool list. Full replacement: the provided array becomes the new value. Send an empty
    /// array to clear; omit to preserve.
    #[must_use]
    pub fn add_tool(mut self, value: impl Into<BetaManagedAgentsAgentToolParams>) -> Self {
        self.tools.get_or_insert_default().push(value.into());
        self
    }

    /// Replacement MCP server list. Full replacement: the provided array becomes the new value. Send
    /// an empty array to clear; omit to preserve.
    #[must_use]
    pub fn mcp_servers(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsMcpServerParams>>,
    ) -> Self {
        self.mcp_servers = value.into_option();
        self
    }

    /// Replacement tool list. Full replacement: the provided array becomes the new value. Send an empty
    /// array to clear; omit to preserve.
    #[must_use]
    pub fn tools(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsAgentToolParams>>,
    ) -> Self {
        self.tools = value.into_option();
        self
    }
}

crate::optional::values!(BetaManagedAgentsSessionAgentUpdate);

/// Whether the agent can keep working and respond to messages while its tool calls run. Open union: clients
/// must tolerate unknown variants.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsSessionAsyncTools {
    /// The agent can keep working while its tool calls run.
    ///
    /// `"type": "enabled"`
    #[wire("enabled")]
    Enabled(BetaManagedAgentsSessionAsyncToolsEnabled),
    /// The agent waits for the results of its tool calls before resuming work.
    ///
    /// `"type": "disabled"`
    #[wire("disabled")]
    Disabled(BetaManagedAgentsSessionAsyncToolsDisabled),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsSessionAsyncTools {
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

impl From<BetaManagedAgentsSessionAsyncToolsEnabled> for BetaManagedAgentsSessionAsyncTools {
    #[inline]
    fn from(value: BetaManagedAgentsSessionAsyncToolsEnabled) -> Self {
        Self::Enabled(value)
    }
}

impl From<BetaManagedAgentsSessionAsyncToolsDisabled> for BetaManagedAgentsSessionAsyncTools {
    #[inline]
    fn from(value: BetaManagedAgentsSessionAsyncToolsDisabled) -> Self {
        Self::Disabled(value)
    }
}

/// The agent waits for the results of its tool calls before resuming work.
///
/// On the wire: a JSON object with `"type": "disabled"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "disabled")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionAsyncToolsDisabled {
    pub(crate) rest: Rest,
}

/// The agent waits for the results of its tool calls before resuming work.
///
/// On the wire: a JSON object with `"type": "disabled"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "disabled")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionAsyncToolsDisabledParams {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsSessionAsyncToolsDisabledParams {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The agent can keep working while its tool calls run.
///
/// On the wire: a JSON object with `"type": "enabled"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "enabled")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionAsyncToolsEnabled {
    pub(crate) rest: Rest,
}

/// The agent can keep working while its tool calls run.
///
/// On the wire: a JSON object with `"type": "enabled"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "enabled")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionAsyncToolsEnabledParams {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsSessionAsyncToolsEnabledParams {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Whether the agent can keep working and respond to messages while its tool calls run.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsSessionAsyncToolsParams {
    /// The agent can keep working while its tool calls run.
    ///
    /// `"type": "enabled"`
    #[wire("enabled")]
    Enabled(BetaManagedAgentsSessionAsyncToolsEnabledParams),
    /// The agent waits for the results of its tool calls before resuming work.
    ///
    /// `"type": "disabled"`
    #[wire("disabled")]
    Disabled(BetaManagedAgentsSessionAsyncToolsDisabledParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsSessionAsyncToolsParams {
    /// Creates a value whose `type` field is `enabled`.
    ///
    /// The agent can keep working while its tool calls run.
    #[must_use]
    #[inline]
    pub fn enabled() -> Self {
        Self::Enabled(BetaManagedAgentsSessionAsyncToolsEnabledParams::new())
    }

    /// Creates a value whose `type` field is `disabled`.
    ///
    /// The agent waits for the results of its tool calls before resuming work.
    #[must_use]
    #[inline]
    pub fn disabled() -> Self {
        Self::Disabled(BetaManagedAgentsSessionAsyncToolsDisabledParams::new())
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
            Self::Enabled(_) => "enabled",
            Self::Disabled(_) => "disabled",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsSessionAsyncToolsEnabledParams>
    for BetaManagedAgentsSessionAsyncToolsParams
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionAsyncToolsEnabledParams) -> Self {
        Self::Enabled(value)
    }
}

impl From<BetaManagedAgentsSessionAsyncToolsDisabledParams>
    for BetaManagedAgentsSessionAsyncToolsParams
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionAsyncToolsDisabledParams) -> Self {
        Self::Disabled(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsSessionAsyncToolsParams {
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

crate::optional::values!(BetaManagedAgentsSessionAsyncToolsParams);

/// An event sent to the `session` immediately after it is created. Supports `user.message` and `user.define_outcome`.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsSessionInitialEventParams {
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
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsSessionInitialEventParams {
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
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsUserMessageEventParams> for BetaManagedAgentsSessionInitialEventParams {
    #[inline]
    fn from(value: BetaManagedAgentsUserMessageEventParams) -> Self {
        Self::UserMessage(value)
    }
}

impl From<BetaManagedAgentsUserDefineOutcomeEventParams>
    for BetaManagedAgentsSessionInitialEventParams
{
    #[inline]
    fn from(value: BetaManagedAgentsUserDefineOutcomeEventParams) -> Self {
        Self::UserDefineOutcome(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsSessionInitialEventParams {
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

/// Resolved multiagent orchestration configuration as returned on a `session`.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsSessionMultiagent {
    /// Resolved coordinator topology with full agent definitions for each roster member.
    ///
    /// `"type": "coordinator"`
    #[wire("coordinator")]
    Coordinator(BetaManagedAgentsSessionMultiagentCoordinator),
    /// Resolved multiagent configuration with three members, as copied to the `session` at creation.
    ///
    /// `"type": "multiagent_20261001"`
    #[wire("multiagent_20261001", getter_name = "as_multiagent_20261001")]
    Multiagent20261001(BetaManagedAgentsSessionMultiagent20261001),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsSessionMultiagent {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Coordinator(_) => "coordinator",
            Self::Multiagent20261001(_) => "multiagent_20261001",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsSessionMultiagentCoordinator> for BetaManagedAgentsSessionMultiagent {
    #[inline]
    fn from(value: BetaManagedAgentsSessionMultiagentCoordinator) -> Self {
        Self::Coordinator(value)
    }
}

impl From<BetaManagedAgentsSessionMultiagent20261001> for BetaManagedAgentsSessionMultiagent {
    #[inline]
    fn from(value: BetaManagedAgentsSessionMultiagent20261001) -> Self {
        Self::Multiagent20261001(value)
    }
}

/// Resolved coordinator topology with full agent definitions for each roster member.
///
/// On the wire: a JSON object with `"type": "coordinator"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "coordinator")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionMultiagentCoordinator {
    /// Full `agent` definitions the coordinator may spawn as session threads.
    #[wire(lazy)]
    pub agents: Vec<BetaManagedAgentsSessionRosterEntry>,
    pub(crate) rest: Rest,
}

/// Whether the agent can spawn session threads.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsSessionMultiagentSubagents {
    /// The agent can spawn session threads.
    ///
    /// `"type": "enabled"`
    #[wire("enabled")]
    Enabled(BetaManagedAgentsSessionMultiagentSubagentsEnabled),
    /// The agent cannot spawn session threads.
    ///
    /// `"type": "disabled"`
    #[wire("disabled")]
    Disabled(BetaManagedAgentsMultiagentSubagentsDisabled),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsSessionMultiagentSubagents {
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

impl From<BetaManagedAgentsSessionMultiagentSubagentsEnabled>
    for BetaManagedAgentsSessionMultiagentSubagents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionMultiagentSubagentsEnabled) -> Self {
        Self::Enabled(value)
    }
}

impl From<BetaManagedAgentsMultiagentSubagentsDisabled>
    for BetaManagedAgentsSessionMultiagentSubagents
{
    #[inline]
    fn from(value: BetaManagedAgentsMultiagentSubagentsDisabled) -> Self {
        Self::Disabled(value)
    }
}

/// The agent can spawn session threads.
///
/// On the wire: a JSON object with `"type": "enabled"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "enabled")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionMultiagentSubagentsEnabled {
    /// Whether the agent can define inline agents, which are not saved, when it spawns session threads.
    #[wire(lazy)]
    pub inline_agents: BetaManagedAgentsMultiagentInlineAgents,
    /// Full `agent` definitions of the predefined agents, which are saved agents that this agent can
    /// spawn as session threads.
    #[wire(lazy)]
    pub predefined_agents: Vec<BetaManagedAgentsSessionThreadAgent>,
    pub(crate) rest: Rest,
}

/// Whether the agent can start workflow runs.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsSessionMultiagentWorkflows {
    /// The agent can start workflow runs.
    ///
    /// `"type": "enabled"`
    #[wire("enabled")]
    Enabled(BetaManagedAgentsSessionMultiagentWorkflowsEnabled),
    /// The agent cannot start workflow runs.
    ///
    /// `"type": "disabled"`
    #[wire("disabled")]
    Disabled(BetaManagedAgentsMultiagentWorkflowsDisabled),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsSessionMultiagentWorkflows {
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

impl From<BetaManagedAgentsSessionMultiagentWorkflowsEnabled>
    for BetaManagedAgentsSessionMultiagentWorkflows
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionMultiagentWorkflowsEnabled) -> Self {
        Self::Enabled(value)
    }
}

impl From<BetaManagedAgentsMultiagentWorkflowsDisabled>
    for BetaManagedAgentsSessionMultiagentWorkflows
{
    #[inline]
    fn from(value: BetaManagedAgentsMultiagentWorkflowsDisabled) -> Self {
        Self::Disabled(value)
    }
}

/// The agent can start workflow runs.
///
/// On the wire: a JSON object with `"type": "enabled"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "enabled")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionMultiagentWorkflowsEnabled {
    /// Whether a run's plan can define inline agents, which are not saved.
    #[wire(lazy)]
    pub inline_agents: BetaManagedAgentsMultiagentInlineAgents,
    /// Full `agent` definitions of the predefined agents, which are saved agents that a run's plan can use.
    #[wire(lazy)]
    pub predefined_agents: Vec<BetaManagedAgentsSessionThreadAgent>,
    pub(crate) rest: Rest,
}

/// Resolved multiagent configuration with three members, as copied to the `session` at creation.
///
/// On the wire: a JSON object with `"type": "multiagent_20261001"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "multiagent_20261001")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionMultiagent20261001 {
    /// Whether the session's primary thread can consult an advisor model.
    #[wire(lazy)]
    pub advisor: BetaManagedAgentsMultiagentAdvisor,
    /// Whether the agent can spawn session threads.
    #[wire(lazy)]
    pub subagents: BetaManagedAgentsSessionMultiagentSubagents,
    /// Whether the agent can start workflow runs.
    #[wire(lazy)]
    pub workflows: BetaManagedAgentsSessionMultiagentWorkflows,
    pub(crate) rest: Rest,
}

/// Union of resources that can be mounted into a session.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsSessionResourceParams {
    /// Mount a GitHub repository into the session's container.
    ///
    /// `"type": "github_repository"`
    #[wire("github_repository")]
    GitHubRepository(BetaManagedAgentsGitHubRepositoryResourceParams),
    /// Mount a file uploaded via the Files API into the session.
    ///
    /// `"type": "file"`
    #[wire("file")]
    File(BetaManagedAgentsFileResourceParams),
    /// Parameters for attaching a memory store to an agent session.
    ///
    /// `"type": "memory_store"`
    #[wire("memory_store")]
    MemoryStore(BetaManagedAgentsMemoryStoreResourceParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsSessionResourceParams {
    /// Creates a value whose `type` field is `github_repository`.
    ///
    /// Mount a GitHub repository into the session's container.
    #[must_use]
    pub fn github_repository(url: impl Into<String>) -> Self {
        Self::GitHubRepository(BetaManagedAgentsGitHubRepositoryResourceParams::new(url))
    }

    /// Creates a value whose `type` field is `file`.
    ///
    /// Mount a file uploaded via the Files API into the session.
    #[must_use]
    pub fn file(file_id: impl Into<String>) -> Self {
        Self::File(BetaManagedAgentsFileResourceParams::new(file_id))
    }

    /// Creates a value whose `type` field is `memory_store`.
    ///
    /// Parameters for attaching a memory store to an agent session.
    #[must_use]
    pub fn memory_store(memory_store_id: impl Into<String>) -> Self {
        Self::MemoryStore(BetaManagedAgentsMemoryStoreResourceParam::new(
            memory_store_id,
        ))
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
            Self::GitHubRepository(_) => "github_repository",
            Self::File(_) => "file",
            Self::MemoryStore(_) => "memory_store",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `mount_path` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn mount_path(&self) -> Option<&str> {
        match self {
            Self::GitHubRepository(value) => value.mount_path.as_deref().into_option(),
            Self::File(value) => value.mount_path.as_deref().into_option(),
            Self::Unknown(value) => value.as_json()["mount_path"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaManagedAgentsGitHubRepositoryResourceParams>
    for BetaManagedAgentsSessionResourceParams
{
    #[inline]
    fn from(value: BetaManagedAgentsGitHubRepositoryResourceParams) -> Self {
        Self::GitHubRepository(value)
    }
}

impl From<BetaManagedAgentsFileResourceParams> for BetaManagedAgentsSessionResourceParams {
    #[inline]
    fn from(value: BetaManagedAgentsFileResourceParams) -> Self {
        Self::File(value)
    }
}

impl From<BetaManagedAgentsMemoryStoreResourceParam> for BetaManagedAgentsSessionResourceParams {
    #[inline]
    fn from(value: BetaManagedAgentsMemoryStoreResourceParam) -> Self {
        Self::MemoryStore(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsSessionResourceParams {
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

/// A session-resolved multiagent roster entry.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsSessionRosterEntry {
    /// Resolved `agent` definition for a single `session_thread`. Snapshot of the agent at thread creation
    /// time. The multiagent roster is not repeated here; read it from `Session.agent`.
    ///
    /// `"type": "agent"`
    #[wire("agent")]
    Agent(BetaManagedAgentsSessionThreadAgent),
    /// Platform advisor roster entry: a model the session's primary thread may consult mid-turn.
    ///
    /// `"type": "advisor"`
    #[wire("advisor")]
    Advisor(BetaManagedAgentsAdvisor),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsSessionRosterEntry {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Agent(_) => "agent",
            Self::Advisor(_) => "advisor",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsSessionThreadAgent> for BetaManagedAgentsSessionRosterEntry {
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadAgent) -> Self {
        Self::Agent(value)
    }
}

impl From<BetaManagedAgentsAdvisor> for BetaManagedAgentsSessionRosterEntry {
    #[inline]
    fn from(value: BetaManagedAgentsAdvisor) -> Self {
        Self::Advisor(value)
    }
}

/// Timing statistics for a session.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionStats {
    /// Cumulative time in seconds the session spent in `running` status. Excludes idle time.
    pub active_seconds: Option<f64>,
    /// Elapsed time since session creation in seconds. For terminated sessions, frozen at the final update.
    pub duration_seconds: Option<f64>,
    pub(crate) rest: Rest,
}

/// The element type of the `statuses` parameter of [`SessionListParams`] and [`BedrockSessionListParams`].
///
/// Also the type of the [`BetaManagedAgentsSession::status`], [`BetaManagedAgentsBedrockSession::status`],
/// and [`BetaManagedAgentsBedrockSessionListItem::status`] fields.
///
/// [`SessionListParams`]: crate::types::beta::sessions::SessionListParams
/// [`BedrockSessionListParams`]: crate::types::beta::bedrock::sessions::BedrockSessionListParams
/// [`BetaManagedAgentsSession::status`]: field@crate::types::beta::sessions::BetaManagedAgentsSession::status
/// [`BetaManagedAgentsBedrockSession::status`]: field@crate::types::beta::bedrock::sessions::BetaManagedAgentsBedrockSession::status
/// [`BetaManagedAgentsBedrockSessionListItem::status`]: field@crate::types::beta::bedrock::sessions::BetaManagedAgentsBedrockSessionListItem::status
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaManagedAgentsSessionStatus {
    /// Transient error occurred, retrying automatically.
    ///
    /// Wire value: `rescheduling`.
    Rescheduling,
    /// Agent is actively executing.
    ///
    /// Wire value: `running`.
    Running,
    /// Agent is waiting for input, including user messages or tool confirmations. Sessions start in idle.
    ///
    /// Wire value: `idle`.
    Idle,
    /// Session has ended, either due to an error or completion.
    ///
    /// Wire value: `terminated`.
    Terminated,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaManagedAgentsSessionStatus {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Rescheduling => "rescheduling",
            Self::Running => "running",
            Self::Idle => "idle",
            Self::Terminated => "terminated",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["rescheduling", "running", "idle", "terminated"]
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
            "rescheduling" => Some(Self::Rescheduling),
            "running" => Some(Self::Running),
            "idle" => Some(Self::Idle),
            "terminated" => Some(Self::Terminated),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaManagedAgentsSessionStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaManagedAgentsSessionStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaManagedAgentsSessionStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaManagedAgentsSessionStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaManagedAgentsSessionStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaManagedAgentsSessionStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Emitted when an UpdateSession request changed at least one field. Carries only the fields that changed;
/// absent fields were not part of the update. The new configuration applies from the next turn.
///
/// On the wire: a JSON object with `"type": "session.updated"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "session.updated")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionUpdatedEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Timestamp when the update was applied.
    pub processed_at: Option<Timestamp>,
    /// The session's effective agent configuration after the update. Present only when the update changed
    /// `agent` (tools or mcp_servers); when present it is the full materialised snapshot, not a diff.
    #[wire(lazy)]
    pub agent: Option<BetaManagedAgentsSessionAgent>,
    /// The session's budget after the update: the new budget when set or replaced, or null when the update
    /// removed it. Present only when the update changed the budget.
    #[wire(lazy)]
    pub budget: Option<BetaManagedAgentsBudget>,
    /// The session's full metadata bag after the update. Present when the update set non-empty metadata;
    /// absent when metadata was unchanged or cleared to empty.
    pub metadata: Option<BTreeMap<String, String>>,
    /// The session's new title. Present only when the update changed it.
    pub title: Option<String>,
    pub(crate) rest: Rest,
}

/// Cumulative token usage for a session across all turns.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionUsage {
    /// Cumulative time in seconds during which the session had at least one thread in running status.
    /// Overlapping activity from concurrent threads is counted once, unlike `stats.active_seconds`,
    /// which sums each thread's own active time. This is the duration the session's runtime cost is
    /// priced on.
    pub active_seconds: Option<f64>,
    /// Tokens used to create prompt cache entries, broken down by cache TTL.
    #[wire(lazy)]
    pub cache_creation: Option<BetaManagedAgentsCacheCreationUsage>,
    /// Total tokens read from prompt cache.
    pub cache_read_input_tokens: Option<i64>,
    /// Total input tokens consumed across all turns.
    pub input_tokens: Option<i64>,
    /// Cumulative list cost of the session across all turns, priced at public list rates. Absent until
    /// cost tracking is available for the session.
    #[wire(lazy)]
    pub list_cost: Option<BetaMonetaryAmount>,
    /// Total output tokens generated across all turns.
    pub output_tokens: Option<i64>,
    /// Cumulative server-executed tool usage across all turns. Absent until server-tool tracking is
    /// available for the session.
    #[wire(lazy)]
    pub server_tool_use: Option<BetaManagedAgentsServerToolUsage>,
    pub(crate) rest: Rest,
}

/// Periodic snapshot of the session's cumulative usage and tracked list cost.
///
/// On the wire: a JSON object with `"type": "session.usage"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "session.usage")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionUsageEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Timestamp when the snapshot was taken.
    pub processed_at: Option<Timestamp>,
    /// The session's cumulative usage at the snapshot time.
    #[wire(lazy)]
    pub usage: BetaManagedAgentsSessionUsageSnapshot,
    /// The session's configured budget at the snapshot time, or null when the session has no budget.
    #[wire(lazy)]
    pub budget: Option<BetaManagedAgentsBudget>,
    pub(crate) rest: Rest,
}

/// Parameters for [`Sessions::create`](crate::resources::beta::sessions::Sessions::create).
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. Unknown keys in deserialized JSON are kept and sent
/// with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct SessionCreateParams {
    /// Agent identifier. Accepts the `agent` ID string, which pins the latest version for the session,
    /// or an `agent` object with both id and version specified.
    pub agent: BetaManagedAgentsCreateSessionAgentParams,
    /// ID of the `environment` defining the container configuration for this session.
    pub environment_id: String,
    /// Whether the agent can keep working and respond to messages while its tool calls run. Defaults
    /// to disabled. Supported on select models; with `enabled`, session creation fails with an error
    /// if the model does not support async tools.
    pub async_tools: Option<BetaManagedAgentsSessionAsyncToolsParams>,
    /// Enforced spend ceiling for the session. Omit to create an uncapped session. Every model the session
    /// can run — the agent's model and each callable agent's model — must have a public list price,
    /// or the request is rejected with reason `model_not_budgetable`.
    pub budget: Option<BetaManagedAgentsBudget>,
    /// Initial events to send to the `session` at creation, processed in order. Supports `user.message`
    /// and `user.define_outcome` events. Maximum 50 events.
    pub initial_events: Option<Vec<BetaManagedAgentsSessionInitialEventParams>>,
    /// Arbitrary key-value metadata attached to the session. Maximum 16 pairs, keys up to 64 chars, values
    /// up to 512 chars.
    pub metadata: Option<BTreeMap<String, String>>,
    /// Resources (e.g. repositories, files) to mount into the session's container.
    pub resources: Option<Vec<BetaManagedAgentsSessionResourceParams>>,
    /// Human-readable session title.
    pub title: Nullable<String>,
    /// Vault IDs for stored credentials the agent can use during the session.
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

impl SessionCreateParams {
    /// Agent identifier. Accepts the `agent` ID string, which pins the latest version for the session,
    /// or an `agent` object with both id and version specified.
    #[must_use]
    pub fn agent(mut self, value: impl Into<BetaManagedAgentsCreateSessionAgentParams>) -> Self {
        self.agent = value.into();
        self.rest.reset(Self::SHAPE, "agent");
        self
    }

    /// ID of the `environment` defining the container configuration for this session.
    #[must_use]
    pub fn environment_id(mut self, value: impl Into<String>) -> Self {
        self.environment_id = value.into();
        self.rest.reset(Self::SHAPE, "environment_id");
        self
    }

    /// Whether the agent can keep working and respond to messages while its tool calls run. Defaults
    /// to disabled. Supported on select models; with `enabled`, session creation fails with an error
    /// if the model does not support async tools.
    #[must_use]
    pub fn async_tools(
        mut self,
        value: impl crate::IntoOption<BetaManagedAgentsSessionAsyncToolsParams>,
    ) -> Self {
        self.async_tools = value.into_option();
        self
    }

    /// Enforced spend ceiling for the session. Omit to create an uncapped session. Every model the session
    /// can run — the agent's model and each callable agent's model — must have a public list price,
    /// or the request is rejected with reason `model_not_budgetable`.
    #[must_use]
    pub fn budget(mut self, value: impl crate::IntoOption<BetaManagedAgentsBudget>) -> Self {
        self.budget = value.into_option();
        self
    }

    /// Initial events to send to the `session` at creation, processed in order. Supports `user.message`
    /// and `user.define_outcome` events. Maximum 50 events.
    #[must_use]
    pub fn initial_events(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsSessionInitialEventParams>>,
    ) -> Self {
        self.initial_events = value.into_option();
        self
    }

    /// Arbitrary key-value metadata attached to the session. Maximum 16 pairs, keys up to 64 chars, values
    /// up to 512 chars.
    #[must_use]
    pub fn metadata(mut self, value: impl crate::IntoOption<BTreeMap<String, String>>) -> Self {
        self.metadata = value.into_option();
        self
    }

    /// Resources (e.g. repositories, files) to mount into the session's container.
    #[must_use]
    pub fn resources(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsSessionResourceParams>>,
    ) -> Self {
        self.resources = value.into_option();
        self
    }

    /// Human-readable session title.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn title(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.title = value.into();
        self
    }

    /// Vault IDs for stored credentials the agent can use during the session.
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
        value: impl Into<BetaManagedAgentsSessionInitialEventParams>,
    ) -> Self {
        self.initial_events
            .get_or_insert_default()
            .push(value.into());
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

/// A builder for [`SessionCreateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `agent`
/// - `environment_id`
#[must_use]
pub struct SessionCreateParamsBuilder<_S>(SessionCreateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum agent {}

    #[derive(Debug)]
    pub enum environment_id {}

    impl SessionCreateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](SessionCreateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> SessionCreateParamsBuilder<(Unset<agent>, Unset<environment_id>)> {
            let blank = Self {
                agent: Wire::empty(),
                environment_id: Wire::empty(),
                async_tools: Wire::empty(),
                budget: Wire::empty(),
                initial_events: Wire::empty(),
                metadata: Wire::empty(),
                resources: Wire::empty(),
                title: Wire::empty(),
                vault_ids: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
                rest: Rest::NONE,
            };
            SessionCreateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> SessionCreateParamsBuilder<(_S1, _S2)> {
    /// Agent identifier. Accepts the `agent` ID string, which pins the latest version for the session,
    /// or an `agent` object with both id and version specified.
    #[inline]
    pub fn agent(
        mut self,
        value: impl Into<BetaManagedAgentsCreateSessionAgentParams>,
    ) -> SessionCreateParamsBuilder<(Set, _S2)> {
        self.0 = self.0.agent(value);
        SessionCreateParamsBuilder(self.0, PhantomData)
    }

    /// ID of the `environment` defining the container configuration for this session.
    #[inline]
    pub fn environment_id(
        mut self,
        value: impl Into<String>,
    ) -> SessionCreateParamsBuilder<(_S1, Set)> {
        self.0 = self.0.environment_id(value);
        SessionCreateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> SessionCreateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> SessionCreateParamsBuilder<_S> {
    /// Whether the agent can keep working and respond to messages while its tool calls run. Defaults
    /// to disabled. Supported on select models; with `enabled`, session creation fails with an error
    /// if the model does not support async tools.
    #[inline]
    pub fn async_tools(
        mut self,
        value: impl crate::IntoOption<BetaManagedAgentsSessionAsyncToolsParams>,
    ) -> Self {
        self.0 = self.0.async_tools(value);
        self
    }

    /// Enforced spend ceiling for the session. Omit to create an uncapped session. Every model the session
    /// can run — the agent's model and each callable agent's model — must have a public list price,
    /// or the request is rejected with reason `model_not_budgetable`.
    #[inline]
    pub fn budget(mut self, value: impl crate::IntoOption<BetaManagedAgentsBudget>) -> Self {
        self.0 = self.0.budget(value);
        self
    }

    /// Initial events to send to the `session` at creation, processed in order. Supports `user.message`
    /// and `user.define_outcome` events. Maximum 50 events.
    #[inline]
    pub fn initial_events(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsSessionInitialEventParams>>,
    ) -> Self {
        self.0 = self.0.initial_events(value);
        self
    }

    /// Arbitrary key-value metadata attached to the session. Maximum 16 pairs, keys up to 64 chars, values
    /// up to 512 chars.
    #[inline]
    pub fn metadata(mut self, value: impl crate::IntoOption<BTreeMap<String, String>>) -> Self {
        self.0 = self.0.metadata(value);
        self
    }

    /// Resources (e.g. repositories, files) to mount into the session's container.
    #[inline]
    pub fn resources(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsSessionResourceParams>>,
    ) -> Self {
        self.0 = self.0.resources(value);
        self
    }

    /// Human-readable session title.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn title(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.title(value);
        self
    }

    /// Vault IDs for stored credentials the agent can use during the session.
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

    /// Appends to [`initial_events`](field@SessionCreateParams::initial_events).
    #[inline]
    pub fn add_initial_event(
        mut self,
        value: impl Into<BetaManagedAgentsSessionInitialEventParams>,
    ) -> Self {
        self.0 = self.0.add_initial_event(value);
        self
    }

    /// Appends to [`resources`](field@SessionCreateParams::resources).
    #[inline]
    pub fn add_resource(
        mut self,
        value: impl Into<BetaManagedAgentsSessionResourceParams>,
    ) -> Self {
        self.0 = self.0.add_resource(value);
        self
    }

    /// Appends to [`vault_ids`](field@SessionCreateParams::vault_ids).
    #[inline]
    pub fn add_vault_id(mut self, value: impl Into<String>) -> Self {
        self.0 = self.0.add_vault_id(value);
        self
    }

    /// Appends to [`betas`](field@SessionCreateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`SessionCreateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for SessionCreateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for SessionCreateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("SessionCreateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Sessions::retrieve`](crate::resources::beta::sessions::Sessions::retrieve).
///
/// `session_id` is the only required value, so the method also accepts it alone: `retrieve("…")`. Use
/// this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SessionRetrieveParams {
    /// The `session_id` field.
    pub session_id: String,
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

impl SessionRetrieveParams {
    /// Creates the params from the required `session_id`.
    #[must_use]
    pub fn new(session_id: impl Into<String>) -> Self {
        Self {
            session_id: session_id.into(),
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

impl IntoParams<SessionRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<SessionRetrieveParams> {
        SessionRetrieveParams::new(self)
    }
}

impl IntoParams<SessionRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<SessionRetrieveParams> {
        SessionRetrieveParams::new(self)
    }
}

impl IntoParams<SessionRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<SessionRetrieveParams> {
        SessionRetrieveParams::new(self)
    }
}

/// Parameters for [`Sessions::update`](crate::resources::beta::sessions::Sessions::update).
///
/// `session_id` is the only required value, so the method also accepts it alone: `update("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct SessionUpdateParams {
    /// The `session_id` field.
    #[wire(beside)]
    pub session_id: String,
    /// Agent configuration update. Only `tools` and `mcp_servers` are updatable mid-session. Only valid
    /// for sessions created from an agent or deployment reference. The session must not be running.
    pub agent: Option<BetaManagedAgentsSessionAgentUpdate>,
    /// Enforced spend ceiling for the session. Set an object to replace the budget of a session that
    /// was created with one, or `null` to remove it; omit to preserve. A budget cannot be added to a
    /// session created without one (rejected with reason `budget_create_only`), and a removed budget
    /// cannot be re-added. Allowed in any non-terminated status. Lowering `max_list_cost` to at or below
    /// the session's consumed list cost is rejected with reason `budget_not_raised`, and every model
    /// the session can run must have a public list price or the request is rejected with reason `model_not_budgetable`.
    pub budget: Nullable<BetaManagedAgentsBudget>,
    /// Metadata patch. Set a key to a string to upsert it, or to null to delete it. Omit the field to preserve.
    pub metadata: Nullable<BTreeMap<String, Option<String>>>,
    /// Human-readable session title.
    pub title: Nullable<String>,
    /// Vault IDs (`vlt_*`) to attach to the session. Not yet supported; requests setting this field are
    /// rejected. Reserved for future use.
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

impl SessionUpdateParams {
    /// Creates the params from the required `session_id`.
    #[must_use]
    pub fn new(session_id: impl Into<String>) -> Self {
        Self {
            session_id: session_id.into(),
            agent: None,
            budget: Nullable::Unset,
            metadata: Nullable::Unset,
            title: Nullable::Unset,
            vault_ids: None,
            betas: None,
            workspace_id: None,
            rest: Rest::NONE,
        }
    }

    /// Agent configuration update. Only `tools` and `mcp_servers` are updatable mid-session. Only valid
    /// for sessions created from an agent or deployment reference. The session must not be running.
    #[must_use]
    pub fn agent(
        mut self,
        value: impl crate::IntoOption<BetaManagedAgentsSessionAgentUpdate>,
    ) -> Self {
        self.agent = value.into_option();
        self
    }

    /// Enforced spend ceiling for the session. Set an object to replace the budget of a session that
    /// was created with one, or `null` to remove it; omit to preserve. A budget cannot be added to a
    /// session created without one (rejected with reason `budget_create_only`), and a removed budget
    /// cannot be re-added. Allowed in any non-terminated status. Lowering `max_list_cost` to at or below
    /// the session's consumed list cost is rejected with reason `budget_not_raised`, and every model
    /// the session can run must have a public list price or the request is rejected with reason `model_not_budgetable`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn budget(mut self, value: impl crate::IntoNullable<BetaManagedAgentsBudget>) -> Self {
        self.budget = value.into();
        self
    }

    /// Metadata patch. Set a key to a string to upsert it, or to null to delete it. Omit the field to preserve.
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

    /// Human-readable session title.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn title(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.title = value.into();
        self
    }

    /// Vault IDs (`vlt_*`) to attach to the session. Not yet supported; requests setting this field are
    /// rejected. Reserved for future use.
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

impl IntoParams<SessionUpdateParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<SessionUpdateParams> {
        SessionUpdateParams::new(self)
    }
}

impl IntoParams<SessionUpdateParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<SessionUpdateParams> {
        SessionUpdateParams::new(self)
    }
}

impl IntoParams<SessionUpdateParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<SessionUpdateParams> {
        SessionUpdateParams::new(self)
    }
}

/// Parameters for [`Sessions::list`](crate::resources::beta::sessions::Sessions::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct SessionListParams {
    /// Filter sessions created with this agent ID.
    ///
    /// Sent as the `agent_id` query parameter.
    pub agent_id: Option<String>,
    /// Filter by agent version. Only applies when `agent_id` is also set.
    ///
    /// Sent as the `agent_version` query parameter.
    pub agent_version: Option<i32>,
    /// Return sessions created after this time (exclusive).
    ///
    /// Sent as the `created_at[gt]` query parameter.
    pub created_at_gt: Option<Timestamp>,
    /// Return sessions created at or after this time (inclusive).
    ///
    /// Sent as the `created_at[gte]` query parameter.
    pub created_at_gte: Option<Timestamp>,
    /// Return sessions created before this time (exclusive).
    ///
    /// Sent as the `created_at[lt]` query parameter.
    pub created_at_lt: Option<Timestamp>,
    /// Return sessions created at or before this time (inclusive).
    ///
    /// Sent as the `created_at[lte]` query parameter.
    pub created_at_lte: Option<Timestamp>,
    /// Filter sessions created by this deployment ID.
    ///
    /// Sent as the `deployment_id` query parameter.
    pub deployment_id: Option<String>,
    /// When true, includes archived sessions. Default: false (exclude archived).
    ///
    /// Sent as the `include_archived` query parameter.
    pub include_archived: Option<bool>,
    /// Maximum number of results to return.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// Filter sessions whose resources contain a `memory_store` with this memory store ID.
    ///
    /// Sent as the `memory_store_id` query parameter.
    pub memory_store_id: Option<String>,
    /// Sort direction for results, ordered by `created_at`. Defaults to `desc` (newest first).
    ///
    /// Sent as the `order` query parameter.
    pub order: Option<BetaManagedAgentsListOrder>,
    /// Opaque pagination cursor from a previous response.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Filter by session status. Repeat the parameter to match any of multiple statuses.
    ///
    /// Sent as the `statuses[]` query parameter, once for each item.
    pub statuses: Option<Vec<BetaManagedAgentsSessionStatus>>,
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

impl SessionListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Filter sessions created with this agent ID.
    #[must_use]
    pub fn agent_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.agent_id = value.into_option();
        self
    }

    /// Filter by agent version. Only applies when `agent_id` is also set.
    #[must_use]
    pub fn agent_version(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.agent_version = value.into_option();
        self
    }

    /// Return sessions created after this time (exclusive).
    #[must_use]
    pub fn created_at_gt(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_gt = value.into_option();
        self
    }

    /// Return sessions created at or after this time (inclusive).
    #[must_use]
    pub fn created_at_gte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_gte = value.into_option();
        self
    }

    /// Return sessions created before this time (exclusive).
    #[must_use]
    pub fn created_at_lt(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_lt = value.into_option();
        self
    }

    /// Return sessions created at or before this time (inclusive).
    #[must_use]
    pub fn created_at_lte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_lte = value.into_option();
        self
    }

    /// Filter sessions created by this deployment ID.
    #[must_use]
    pub fn deployment_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.deployment_id = value.into_option();
        self
    }

    /// When true, includes archived sessions. Default: false (exclude archived).
    #[must_use]
    pub fn include_archived(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.include_archived = value.into_option();
        self
    }

    /// Maximum number of results to return.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Filter sessions whose resources contain a `memory_store` with this memory store ID.
    #[must_use]
    pub fn memory_store_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.memory_store_id = value.into_option();
        self
    }

    /// Sort direction for results, ordered by `created_at`. Defaults to `desc` (newest first).
    #[must_use]
    pub fn order(mut self, value: impl crate::IntoOption<BetaManagedAgentsListOrder>) -> Self {
        self.order = value.into_option();
        self
    }

    /// Opaque pagination cursor from a previous response.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Filter by session status. Repeat the parameter to match any of multiple statuses.
    #[must_use]
    pub fn statuses(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsSessionStatus>>,
    ) -> Self {
        self.statuses = value.into_option();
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

    /// Appends to [`statuses`](field@Self::statuses).
    #[must_use]
    pub fn add_status(mut self, value: impl Into<BetaManagedAgentsSessionStatus>) -> Self {
        self.statuses.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// Parameters for [`Sessions::delete`](crate::resources::beta::sessions::Sessions::delete).
///
/// `session_id` is the only required value, so the method also accepts it alone: `delete("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SessionDeleteParams {
    /// The `session_id` field.
    pub session_id: String,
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

impl SessionDeleteParams {
    /// Creates the params from the required `session_id`.
    #[must_use]
    pub fn new(session_id: impl Into<String>) -> Self {
        Self {
            session_id: session_id.into(),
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

impl IntoParams<SessionDeleteParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<SessionDeleteParams> {
        SessionDeleteParams::new(self)
    }
}

impl IntoParams<SessionDeleteParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<SessionDeleteParams> {
        SessionDeleteParams::new(self)
    }
}

impl IntoParams<SessionDeleteParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<SessionDeleteParams> {
        SessionDeleteParams::new(self)
    }
}

/// Parameters for [`Sessions::archive`](crate::resources::beta::sessions::Sessions::archive).
///
/// `session_id` is the only required value, so the method also accepts it alone: `archive("…")`. Use
/// this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SessionArchiveParams {
    /// The `session_id` field.
    pub session_id: String,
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

impl SessionArchiveParams {
    /// Creates the params from the required `session_id`.
    #[must_use]
    pub fn new(session_id: impl Into<String>) -> Self {
        Self {
            session_id: session_id.into(),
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

impl IntoParams<SessionArchiveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<SessionArchiveParams> {
        SessionArchiveParams::new(self)
    }
}

impl IntoParams<SessionArchiveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<SessionArchiveParams> {
        SessionArchiveParams::new(self)
    }
}

impl IntoParams<SessionArchiveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<SessionArchiveParams> {
        SessionArchiveParams::new(self)
    }
}

impl SessionCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new("anthropic.sessions.create", "/v1/sessions")
                    .created_id("anthropic.session.id", "id")
            },
            http::Method::POST,
            "/v1/sessions",
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
        .json(self)
    }
}

impl SessionRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/sessions/{}",
            crate::dispatch::path_segment("session_id", &self.session_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.sessions.retrieve",
                    "/v1/sessions/{session_id}",
                )
                .path_ids(&["anthropic.session.id"])
            },
            http::Method::GET,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl SessionUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/sessions/{}",
            crate::dispatch::path_segment("session_id", &self.session_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.sessions.update",
                    "/v1/sessions/{session_id}",
                )
                .path_ids(&["anthropic.session.id"])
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

impl SessionListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new("anthropic.sessions.list", "/v1/sessions").query(
                    &[
                        "agent_id",
                        "agent_version",
                        "created_at[gt]",
                        "created_at[gte]",
                        "created_at[lt]",
                        "created_at[lte]",
                        "deployment_id",
                        "include_archived",
                        "limit",
                        "memory_store_id",
                        "order",
                        "page",
                        "statuses",
                    ],
                )
            },
            http::Method::GET,
            "/v1/sessions",
        )
        .query("agent_id", &self.agent_id)
        .query("agent_version", &self.agent_version)
        .query("created_at[gt]", &self.created_at_gt)
        .query("created_at[gte]", &self.created_at_gte)
        .query("created_at[lt]", &self.created_at_lt)
        .query("created_at[lte]", &self.created_at_lte)
        .query("deployment_id", &self.deployment_id)
        .query("include_archived", &self.include_archived)
        .query("limit", &self.limit)
        .query("memory_store_id", &self.memory_store_id)
        .query("order", &self.order)
        .query("page", &self.page)
        .query("statuses", &self.statuses)
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
    }
}

impl SessionDeleteParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/sessions/{}",
            crate::dispatch::path_segment("session_id", &self.session_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.sessions.delete",
                    "/v1/sessions/{session_id}",
                )
                .path_ids(&["anthropic.session.id"])
            },
            http::Method::DELETE,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl SessionArchiveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/sessions/{}/archive",
            crate::dispatch::path_segment("session_id", &self.session_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.sessions.archive",
                    "/v1/sessions/{session_id}/archive",
                )
                .path_ids(&["anthropic.session.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

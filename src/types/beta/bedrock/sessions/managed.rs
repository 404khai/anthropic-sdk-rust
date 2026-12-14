// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Reference to an `agent` plus optional configuration overrides. Each provided field replaces the agent's
/// value for this session; the agent resource is unchanged.
///
/// On the wire: a JSON object with `"type": "agent_with_overrides"`.
#[derive(Clone, Object)]
#[wire(request, tag = "agent_with_overrides")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockAgentWithOverridesParams {
    /// The `agent` ID.
    pub id: String,
    /// Replacement MCP server list. Full replacement: the provided array becomes the MCP servers. Send
    /// an empty array or null to clear; omit to preserve the agent's servers. Maximum 20\.
    pub mcp_servers: Nullable<Vec<BetaManagedAgentsGatewayMcpServerParams>>,
    /// Replacement model. Amazon Bedrock takes an inference profile ID, such as `us.anthropic.claude-sonnet-5-5`.
    /// The prefix of the ID, such as `us.`, `eu.` or `global.`, decides where the model runs. Amazon
    /// Bedrock refuses these with a 400 error: a Claude model name (`claude-sonnet-5-5`), an ID with
    /// no geography prefix (`anthropic.claude-sonnet-5-5`) and an inference profile ARN. Send the inference
    /// profile ID as a string, or as `id` in an object. Omit to use the agent's model.
    pub model: Option<BetaManagedAgentsBedrockModelParams>,
    /// Replacement list of skills folders. Full replacement: the provided array becomes the skills. Send
    /// an empty array or null to clear; omit to preserve the agent's skills. Maximum 20\.
    pub skills: Nullable<Vec<BetaManagedAgentsSandboxSkillParams>>,
    /// Replacement system prompt. Up to 100,000 characters. Set to null to clear the agent's system prompt;
    /// omit to preserve it.
    pub system: Nullable<String>,
    /// Replacement tool list. Full replacement: the provided array becomes the tool configuration. Send
    /// an empty array or null to clear; omit to preserve the agent's tools. Maximum 128\. `web_fetch`
    /// and `web_search` are not supported on Amazon Bedrock: a `configs` entry that names either fails
    /// with a 400 error.
    pub tools: Nullable<Vec<BetaManagedAgentsBedrockAgentToolParams>>,
    /// The specific `agent` version to use. Omit, or send null, to use the latest version.
    pub version: Nullable<i32>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsBedrockAgentWithOverridesParams {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            mcp_servers: Nullable::Unset,
            model: None,
            skills: Nullable::Unset,
            system: Nullable::Unset,
            tools: Nullable::Unset,
            version: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Appends to [`mcp_servers`](field@Self::mcp_servers) in this request.
    ///
    /// Replacement MCP server list. Full replacement: the provided array becomes the MCP servers. Send
    /// an empty array or null to clear; omit to preserve the agent's servers. Maximum 20\.
    #[must_use]
    pub fn add_mcp_server(
        mut self,
        value: impl Into<BetaManagedAgentsGatewayMcpServerParams>,
    ) -> Self {
        self.mcp_servers.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`skills`](field@Self::skills) in this request.
    ///
    /// Replacement list of skills folders. Full replacement: the provided array becomes the skills. Send
    /// an empty array or null to clear; omit to preserve the agent's skills. Maximum 20\.
    #[must_use]
    pub fn add_skill(mut self, value: impl Into<BetaManagedAgentsSandboxSkillParams>) -> Self {
        self.skills.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`tools`](field@Self::tools) in this request.
    ///
    /// Replacement tool list. Full replacement: the provided array becomes the tool configuration. Send
    /// an empty array or null to clear; omit to preserve the agent's tools. Maximum 128\. `web_fetch`
    /// and `web_search` are not supported on Amazon Bedrock: a `configs` entry that names either fails
    /// with a 400 error.
    #[must_use]
    pub fn add_tool(mut self, value: impl Into<BetaManagedAgentsBedrockAgentToolParams>) -> Self {
        self.tools.get_or_insert_default().push(value.into());
        self
    }

    /// Replacement MCP server list. Full replacement: the provided array becomes the MCP servers. Send
    /// an empty array or null to clear; omit to preserve the agent's servers. Maximum 20\.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn mcp_servers(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaManagedAgentsGatewayMcpServerParams>>,
    ) -> Self {
        self.mcp_servers = value.into();
        self
    }

    /// Replacement model. Amazon Bedrock takes an inference profile ID, such as `us.anthropic.claude-sonnet-5-5`.
    /// The prefix of the ID, such as `us.`, `eu.` or `global.`, decides where the model runs. Amazon
    /// Bedrock refuses these with a 400 error: a Claude model name (`claude-sonnet-5-5`), an ID with
    /// no geography prefix (`anthropic.claude-sonnet-5-5`) and an inference profile ARN. Send the inference
    /// profile ID as a string, or as `id` in an object. Omit to use the agent's model.
    #[must_use]
    pub fn model(
        mut self,
        value: impl crate::IntoOption<BetaManagedAgentsBedrockModelParams>,
    ) -> Self {
        self.model = value.into_option();
        self
    }

    /// Replacement list of skills folders. Full replacement: the provided array becomes the skills. Send
    /// an empty array or null to clear; omit to preserve the agent's skills. Maximum 20\.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn skills(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaManagedAgentsSandboxSkillParams>>,
    ) -> Self {
        self.skills = value.into();
        self
    }

    /// Replacement system prompt. Up to 100,000 characters. Set to null to clear the agent's system prompt;
    /// omit to preserve it.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn system(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.system = value.into();
        self
    }

    /// Replacement tool list. Full replacement: the provided array becomes the tool configuration. Send
    /// an empty array or null to clear; omit to preserve the agent's tools. Maximum 128\. `web_fetch`
    /// and `web_search` are not supported on Amazon Bedrock: a `configs` entry that names either fails
    /// with a 400 error.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn tools(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaManagedAgentsBedrockAgentToolParams>>,
    ) -> Self {
        self.tools = value.into();
        self
    }

    /// The specific `agent` version to use. Omit, or send null, to use the latest version.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn version(mut self, value: impl crate::IntoNullable<i32>) -> Self {
        self.version = value.into();
        self
    }
}

/// The element type of the `event_deltas` parameter of [`BedrockEventStreamParams`] and [`beta::bedrock::sessions::threads::events::BedrockEventStreamParams`].
///
/// [`BedrockEventStreamParams`]: crate::types::beta::bedrock::sessions::events::BedrockEventStreamParams
/// [`beta::bedrock::sessions::threads::events::BedrockEventStreamParams`]: crate::types::beta::bedrock::sessions::threads::events::BedrockEventStreamParams
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaManagedAgentsBedrockDeltaType {
    /// Wire value: `agent.message`.
    AgentMessage,
    /// Wire value: `agent.thinking`.
    AgentThinking,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaManagedAgentsBedrockDeltaType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::AgentMessage => "agent.message",
            Self::AgentThinking => "agent.thinking",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["agent.message", "agent.thinking"]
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
            "agent.message" => Some(Self::AgentMessage),
            "agent.thinking" => Some(Self::AgentThinking),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaManagedAgentsBedrockDeltaType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaManagedAgentsBedrockDeltaType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaManagedAgentsBedrockDeltaType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaManagedAgentsBedrockDeltaType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaManagedAgentsBedrockDeltaType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaManagedAgentsBedrockDeltaType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// A memory store attached to an agent session on Amazon Bedrock. `name` and `description` are copied
/// from the memory store when the session is created.
///
/// On the wire: a JSON object with `"type": "memory_store"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "memory_store")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockMemoryStoreResource {
    /// Unique identifier of the resource.
    pub id: String,
    /// Access mode for the store. `read_write` if the request didn't set it.
    pub access: BetaManagedAgentsMountMode,
    /// When the resource was created.
    pub created_at: Timestamp,
    /// Description of the memory store when the session was created. Empty string when the store has none.
    pub description: String,
    /// Per-attachment guidance for the agent on how to use this store. Null if unset.
    #[wire(required)]
    pub instructions: Option<String>,
    /// ID of the attached memory store (`memstore_...`).
    pub memory_store_id: String,
    /// Display name of the memory store when the session was created.
    pub name: String,
    /// When the resource was last updated.
    pub updated_at: Timestamp,
    pub(crate) rest: Rest,
}

/// A Managed Agents `session` on Amazon Bedrock.
///
/// On the wire: a JSON object with `"type": "session"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "session")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockSession {
    /// Unique identifier of the session.
    pub id: String,
    /// The session's copy of its agent.
    #[wire(lazy)]
    pub agent: BetaManagedAgentsBedrockSessionAgent,
    /// When the session was archived. Null if not archived.
    #[wire(required)]
    pub archived_at: Option<Timestamp>,
    /// The session's enforced spend ceiling, or null when no budget is set. The field can also be absent:
    /// read that as no budget.
    #[wire(required, lazy)]
    pub budget: Option<BetaManagedAgentsBudget>,
    /// When the session was created.
    pub created_at: Timestamp,
    /// The caller that created the session. Null when no creator was recorded.
    #[wire(required, lazy)]
    pub created_by: Option<BetaManagedAgentsCallerIdentity>,
    /// ARN of the sandbox where the session's built-in tools run.
    pub environment_id: String,
    /// Arbitrary key-value metadata.
    pub metadata: BTreeMap<String, String>,
    /// Per-outcome evaluation state. Amazon Bedrock does not support outcomes, so the list is empty
    /// unless the session already holds one.
    #[wire(lazy)]
    pub outcome_evaluations: Vec<BetaManagedAgentsOutcomeEvaluationResource>,
    /// ARN of the session itself, not of an IAM role. It never changes. Null for a session that was created
    /// without one.
    #[wire(required)]
    pub resource_arn: Option<String>,
    /// Resources of the session's sandbox. They cannot be changed after the session is created.
    #[wire(lazy)]
    pub resources: Vec<BetaManagedAgentsBedrockSessionResource>,
    /// Timing statistics for the session.
    #[wire(lazy)]
    pub stats: BetaManagedAgentsSessionStats,
    /// Current status of the session.
    pub status: BetaManagedAgentsSessionStatus,
    /// Human-readable session title. Null until set.
    #[wire(required)]
    pub title: Option<String>,
    /// When the session was last updated.
    pub updated_at: Timestamp,
    /// Cumulative token usage for the session.
    #[wire(lazy)]
    pub usage: BetaManagedAgentsSessionUsage,
    /// Absolute path in the sandbox where the session's built-in tools start.
    pub working_directory: String,
    /// The IAM role that the session runs as, as an object: `{"type": "aws_role", "role_arn": "<role ARN>"}`.
    /// The role is set when the session is created and does not change. It is not the execution role
    /// of the sandbox that `environment_id` names. This field is null only for a session that was stored
    /// with no role, which no request can create.
    #[wire(lazy)]
    pub execution_identity: Option<BetaManagedAgentsBedrockExecutionIdentity>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsBedrockSession {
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

/// Resolved `agent` definition for a `session` on Amazon Bedrock. Snapshot of the `agent` at `session`
/// creation time.
///
/// On the wire: a JSON object with `"type": "agent"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "agent")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockSessionAgent {
    /// Unique identifier of the agent.
    pub id: String,
    /// Description of what the agent does. Null if unset.
    #[wire(required)]
    pub description: Option<String>,
    /// MCP servers the agent connects to.
    #[wire(lazy)]
    pub mcp_servers: Vec<BetaManagedAgentsGatewayMcpServer>,
    /// Model the agent uses.
    #[wire(lazy)]
    pub model: BetaManagedAgentsModelConfig,
    /// Resolved multiagent orchestration configuration. Null when the agent is single-threaded.
    #[wire(required, lazy)]
    pub multiagent: Option<BetaManagedAgentsBedrockSessionMultiagent>,
    /// Human-readable name of the agent.
    pub name: String,
    /// Folders of skills available to the agent, with `{session_id}` filled in.
    #[wire(lazy)]
    pub skills: Vec<BetaManagedAgentsSandboxSkill>,
    /// System prompt. Null if unset.
    #[wire(required)]
    pub system: Option<String>,
    /// Tool configurations available to the agent.
    #[wire(lazy)]
    pub tools: Vec<BetaManagedAgentsBedrockAgentTool>,
    /// Version of the agent the session was created from.
    pub version: i32,
    pub(crate) rest: Rest,
}

/// Mid-session agent configuration update. Only `tools` and `mcp_servers` are updatable. Full replacement:
/// the provided array becomes the new value. To preserve existing entries, GET the session, modify the
/// array, and POST it back.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockSessionAgentUpdate {
    /// Replacement MCP server list. Full replacement: the provided array becomes the new value. Send
    /// an empty array or null to clear; omit to preserve.
    pub mcp_servers: Nullable<Vec<BetaManagedAgentsGatewayMcpServerParams>>,
    /// Replacement tool list. Full replacement: the provided array becomes the new value. Send an empty
    /// array or null to clear; omit to preserve. `web_fetch` and `web_search` are not supported on Amazon
    /// Bedrock: a `configs` entry that names either fails with a 400 error.
    pub tools: Nullable<Vec<BetaManagedAgentsBedrockAgentToolParams>>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsBedrockSessionAgentUpdate {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends to [`mcp_servers`](field@Self::mcp_servers) in this request.
    ///
    /// Replacement MCP server list. Full replacement: the provided array becomes the new value. Send
    /// an empty array or null to clear; omit to preserve.
    #[must_use]
    pub fn add_mcp_server(
        mut self,
        value: impl Into<BetaManagedAgentsGatewayMcpServerParams>,
    ) -> Self {
        self.mcp_servers.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`tools`](field@Self::tools) in this request.
    ///
    /// Replacement tool list. Full replacement: the provided array becomes the new value. Send an empty
    /// array or null to clear; omit to preserve. `web_fetch` and `web_search` are not supported on Amazon
    /// Bedrock: a `configs` entry that names either fails with a 400 error.
    #[must_use]
    pub fn add_tool(mut self, value: impl Into<BetaManagedAgentsBedrockAgentToolParams>) -> Self {
        self.tools.get_or_insert_default().push(value.into());
        self
    }

    /// Replacement MCP server list. Full replacement: the provided array becomes the new value. Send
    /// an empty array or null to clear; omit to preserve.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn mcp_servers(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaManagedAgentsGatewayMcpServerParams>>,
    ) -> Self {
        self.mcp_servers = value.into();
        self
    }

    /// Replacement tool list. Full replacement: the provided array becomes the new value. Send an empty
    /// array or null to clear; omit to preserve. `web_fetch` and `web_search` are not supported on Amazon
    /// Bedrock: a `configs` entry that names either fails with a 400 error.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn tools(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaManagedAgentsBedrockAgentToolParams>>,
    ) -> Self {
        self.tools = value.into();
        self
    }
}

impl<T: Into<BetaManagedAgentsBedrockSessionAgentUpdate>> From<T>
    for Nullable<BetaManagedAgentsBedrockSessionAgentUpdate>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// An event sent to the `session` immediately after it is created on Amazon Bedrock.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsBedrockSessionInitialEventParams {
    /// Parameters for sending a user message to the session.
    ///
    /// `"type": "user.message"`
    #[doc(alias = "user.message")]
    #[wire("user.message")]
    UserMessage(BetaManagedAgentsBedrockUserMessageEventParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsBedrockSessionInitialEventParams {
    /// Creates a value whose `type` field is `user.message`.
    ///
    /// Parameters for sending a user message to the session.
    #[must_use]
    pub fn user_message(
        content: impl crate::types::TextOrList<BetaManagedAgentsBedrockUserContentBlock>,
    ) -> Self {
        Self::UserMessage(BetaManagedAgentsBedrockUserMessageEventParams::new(content))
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
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsBedrockUserMessageEventParams>
    for BetaManagedAgentsBedrockSessionInitialEventParams
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockUserMessageEventParams) -> Self {
        Self::UserMessage(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsBedrockSessionInitialEventParams {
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

/// A Managed Agents `session` on Amazon Bedrock, as the list of sessions returns it. This type has only
/// these fields. Of a session's resources, a list shows only the memory stores, each as its type tag
/// and two IDs. To read the other fields, such as `metadata`, `stats`, the full `agent` and every resource
/// in full, retrieve the session by its `id`.
///
/// On the wire: a JSON object with `"type": "session"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "session")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockSessionListItem {
    /// Unique identifier of the session.
    pub id: String,
    /// The ID and the version of the agent that the session was created from. Retrieve the session to
    /// read its copy of the agent.
    #[wire(lazy)]
    pub agent: BetaManagedAgentsBedrockSessionListItemAgent,
    /// When the session was archived. Null if not archived.
    #[wire(required)]
    pub archived_at: Option<Timestamp>,
    /// When the session was created.
    pub created_at: Timestamp,
    /// True when the caller that made this list request created the session. Otherwise false.
    pub created_by_me: bool,
    /// ARN of the session itself, not of an IAM role. It never changes. Null for a session that was created
    /// without one.
    #[wire(required)]
    pub resource_arn: Option<String>,
    /// The session's memory store resources, each as its type tag and two IDs. A list shows no other
    /// kind of resource: a session whose resources are all of other kinds has an empty list here. Retrieve
    /// the session to read every resource in full.
    #[wire(lazy)]
    pub resources: Vec<BetaManagedAgentsBedrockSessionListItemResource>,
    /// Current status of the session.
    pub status: BetaManagedAgentsSessionStatus,
    /// Human-readable session title. Null until set.
    #[wire(required)]
    pub title: Option<String>,
    /// When the session was last updated.
    pub updated_at: Timestamp,
    /// Cumulative token usage for the session. A list returns only `input_tokens` and `output_tokens`.
    #[wire(required, lazy)]
    pub usage: Option<BetaManagedAgentsBedrockSessionListItemUsage>,
    pub(crate) rest: Rest,
}

/// The agent of a `session` in the list of sessions on Amazon Bedrock: its ID and version only.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockSessionListItemAgent {
    /// Unique identifier of the agent.
    pub id: String,
    /// Version of the agent the session was created from.
    pub version: i32,
    pub(crate) rest: Rest,
}

/// A memory store attached to a `session`, as the list of sessions on Amazon Bedrock returns it: the
/// type tag and the two IDs only. Retrieve the session to read the resource's other fields.
///
/// On the wire: a JSON object with `"type": "memory_store"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "memory_store")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockSessionListItemMemoryStoreResource {
    /// Unique identifier of the resource.
    pub id: String,
    /// ID of the attached memory store (`memstore_...`).
    pub memory_store_id: String,
    pub(crate) rest: Rest,
}

/// A resource of a `session`, as the list of sessions on Amazon Bedrock returns it.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsBedrockSessionListItemResource {
    /// A memory store attached to a `session`, as the list of sessions on Amazon Bedrock returns it:
    /// the type tag and the two IDs only. Retrieve the session to read the resource's other fields.
    ///
    /// `"type": "memory_store"`
    #[wire("memory_store")]
    MemoryStore(BetaManagedAgentsBedrockSessionListItemMemoryStoreResource),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsBedrockSessionListItemResource {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::MemoryStore(_) => "memory_store",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsBedrockSessionListItemMemoryStoreResource>
    for BetaManagedAgentsBedrockSessionListItemResource
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockSessionListItemMemoryStoreResource) -> Self {
        Self::MemoryStore(value)
    }
}

/// Cumulative token usage for a `session` in the list of sessions on Amazon Bedrock: the input and output
/// token counts only. Retrieve the session to read the other counts.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockSessionListItemUsage {
    /// Total input tokens consumed across all turns.
    pub input_tokens: Option<i64>,
    /// Total output tokens generated across all turns.
    pub output_tokens: Option<i64>,
    pub(crate) rest: Rest,
}

/// Resolved multiagent orchestration configuration as returned on a `session` on Amazon Bedrock.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsBedrockSessionMultiagent {
    /// Resolved coordinator topology with full agent definitions for each roster member.
    ///
    /// `"type": "coordinator"`
    #[wire("coordinator")]
    Coordinator(BetaManagedAgentsBedrockSessionMultiagentCoordinator),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsBedrockSessionMultiagent {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Coordinator(_) => "coordinator",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsBedrockSessionMultiagentCoordinator>
    for BetaManagedAgentsBedrockSessionMultiagent
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockSessionMultiagentCoordinator) -> Self {
        Self::Coordinator(value)
    }
}

/// Resolved coordinator topology with full agent definitions for each roster member.
///
/// On the wire: a JSON object with `"type": "coordinator"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "coordinator")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockSessionMultiagentCoordinator {
    /// Full `agent` definitions the coordinator may spawn as session threads.
    #[wire(lazy)]
    pub agents: Vec<BetaManagedAgentsBedrockSessionRosterEntry>,
    pub(crate) rest: Rest,
}

/// A resource of a session's sandbox on Amazon Bedrock, as returned in API responses.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsBedrockSessionResource {
    /// A memory store attached to an agent session on Amazon Bedrock. `name` and `description` are copied
    /// from the memory store when the session is created.
    ///
    /// `"type": "memory_store"`
    #[wire("memory_store")]
    MemoryStore(BetaManagedAgentsBedrockMemoryStoreResource),
    /// An S3 folder mounted into the session's sandbox.
    ///
    /// `"type": "s3_mount"`
    #[wire("s3_mount")]
    S3Mount(BetaManagedAgentsS3MountResource),
    /// One S3 object copied into the session's sandbox.
    ///
    /// `"type": "s3_object"`
    #[wire("s3_object")]
    S3Object(BetaManagedAgentsS3ObjectResource),
    /// A folder or file that the session's sandbox already holds.
    ///
    /// `"type": "sandbox_path"`
    #[wire("sandbox_path")]
    SandboxPath(BetaManagedAgentsSandboxPathResource),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsBedrockSessionResource {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::MemoryStore(_) => "memory_store",
            Self::S3Mount(_) => "s3_mount",
            Self::S3Object(_) => "s3_object",
            Self::SandboxPath(_) => "sandbox_path",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn id(&self) -> Option<&str> {
        match self {
            Self::MemoryStore(value) => Some(value.id.as_str()),
            Self::S3Mount(value) => Some(value.id.as_str()),
            Self::S3Object(value) => Some(value.id.as_str()),
            Self::SandboxPath(value) => Some(value.id.as_str()),
            Self::Unknown(value) => value.as_json()["id"].as_str(),
        }
    }

    /// Returns the variant's `created_at` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn created_at(&self) -> Option<Timestamp> {
        match self {
            Self::MemoryStore(value) => Some(value.created_at),
            Self::S3Mount(value) => Some(value.created_at),
            Self::S3Object(value) => Some(value.created_at),
            Self::SandboxPath(value) => Some(value.created_at),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["created_at"]),
        }
    }

    /// Returns the variant's `description` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn description(&self) -> Option<&str> {
        match self {
            Self::MemoryStore(value) => Some(value.description.as_str()),
            Self::S3Mount(value) => value.description.as_deref(),
            Self::S3Object(value) => value.description.as_deref(),
            Self::SandboxPath(value) => value.description.as_deref(),
            Self::Unknown(value) => value.as_json()["description"].as_str(),
        }
    }

    /// Returns the variant's `instructions` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn instructions(&self) -> Option<&str> {
        match self {
            Self::MemoryStore(value) => value.instructions.as_deref(),
            Self::S3Mount(value) => value.instructions.as_deref(),
            Self::S3Object(value) => value.instructions.as_deref(),
            Self::SandboxPath(value) => value.instructions.as_deref(),
            Self::Unknown(value) => value.as_json()["instructions"].as_str(),
        }
    }

    /// Returns the variant's `updated_at` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn updated_at(&self) -> Option<Timestamp> {
        match self {
            Self::MemoryStore(value) => Some(value.updated_at),
            Self::S3Mount(value) => Some(value.updated_at),
            Self::S3Object(value) => Some(value.updated_at),
            Self::SandboxPath(value) => Some(value.updated_at),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["updated_at"]),
        }
    }

    /// Returns the variant's `is_output` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn is_output(&self) -> Option<bool> {
        match self {
            Self::S3Mount(value) => Some(value.is_output),
            Self::SandboxPath(value) => Some(value.is_output),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["is_output"]),
            _ => None,
        }
    }

    /// Returns the variant's `mount_path` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn mount_path(&self) -> Option<&str> {
        match self {
            Self::S3Mount(value) => Some(value.mount_path.as_str()),
            Self::S3Object(value) => Some(value.mount_path.as_str()),
            Self::Unknown(value) => value.as_json()["mount_path"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `region` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn region(&self) -> Option<&str> {
        match self {
            Self::S3Mount(value) => Some(value.region.as_str()),
            Self::S3Object(value) => Some(value.region.as_str()),
            Self::Unknown(value) => value.as_json()["region"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `s3_uri` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn s3_uri(&self) -> Option<&str> {
        match self {
            Self::S3Mount(value) => Some(value.s3_uri.as_str()),
            Self::S3Object(value) => Some(value.s3_uri.as_str()),
            Self::Unknown(value) => value.as_json()["s3_uri"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaManagedAgentsBedrockMemoryStoreResource> for BetaManagedAgentsBedrockSessionResource {
    #[inline]
    fn from(value: BetaManagedAgentsBedrockMemoryStoreResource) -> Self {
        Self::MemoryStore(value)
    }
}

impl From<BetaManagedAgentsS3MountResource> for BetaManagedAgentsBedrockSessionResource {
    #[inline]
    fn from(value: BetaManagedAgentsS3MountResource) -> Self {
        Self::S3Mount(value)
    }
}

impl From<BetaManagedAgentsS3ObjectResource> for BetaManagedAgentsBedrockSessionResource {
    #[inline]
    fn from(value: BetaManagedAgentsS3ObjectResource) -> Self {
        Self::S3Object(value)
    }
}

impl From<BetaManagedAgentsSandboxPathResource> for BetaManagedAgentsBedrockSessionResource {
    #[inline]
    fn from(value: BetaManagedAgentsSandboxPathResource) -> Self {
        Self::SandboxPath(value)
    }
}

/// A resource for a session's sandbox on Amazon Bedrock. With any type but `memory_store`, the session's
/// agent must have the `read` tool enabled, or the create-session request fails with a 400 error.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsBedrockSessionResourceParams {
    /// Parameters for attaching a memory store to an agent session.
    ///
    /// `"type": "memory_store"`
    #[wire("memory_store")]
    MemoryStore(BetaManagedAgentsMemoryStoreResourceParam),
    /// An S3 folder to mount into the session's sandbox. It is mounted each time the sandbox starts.
    /// S3 folders and files must be turned on for your account (ask your AWS contact), or the create-session
    /// request fails with a 400 error. The session's `environment_id` must name an AgentCore Runtime
    /// on platform version V2, or an endpoint of one, and that runtime's image must be able to mount
    /// S3 folders (the Claude Managed Agents for Amazon Bedrock guide shows how to build one). Otherwise
    /// the create-session request fails with a 400 error, or every start of the sandbox fails with `s3_mount_error`.
    /// The session's agent must have the `read` tool enabled.
    ///
    /// `"type": "s3_mount"`
    #[wire("s3_mount")]
    S3Mount(BetaManagedAgentsS3MountResourceParams),
    /// One S3 object to copy into the session's sandbox. It is copied when the sandbox first starts,
    /// and again at a later start only if the copy is gone. To keep a changed file, have the agent save
    /// it in an `s3_mount` folder mounted `read_write`. An object can be up to 100 MB, and the objects
    /// of one session up to 250 MB in all, where 1 MB is 1,000,000 bytes. S3 folders and files must
    /// be turned on for your account (ask your AWS contact), or the create-session request fails with
    /// a 400 error. The session's `environment_id` must name an AgentCore Runtime on platform version
    /// V2, or an endpoint of one, and that runtime's image must be able to mount S3 folders (the Claude
    /// Managed Agents for Amazon Bedrock guide shows how to build one). Otherwise the create-session
    /// request fails with a 400 error, or every start of the sandbox fails with `s3_copy_error`. The
    /// session's agent must have the `read` tool enabled. The runtime's execution role must be able
    /// to read the object. That role is not the one in `execution_identity`.
    ///
    /// `"type": "s3_object"`
    #[wire("s3_object")]
    S3Object(BetaManagedAgentsS3ObjectResourceParams),
    /// A folder or file that the session's sandbox already holds. Nothing is mounted, and the path is
    /// not checked to exist. The session's agent must have the `read` tool enabled.
    ///
    /// `"type": "sandbox_path"`
    #[wire("sandbox_path")]
    SandboxPath(BetaManagedAgentsSandboxPathResourceParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsBedrockSessionResourceParams {
    /// Creates a value whose `type` field is `memory_store`.
    ///
    /// Parameters for attaching a memory store to an agent session.
    #[must_use]
    pub fn memory_store(memory_store_id: impl Into<String>) -> Self {
        Self::MemoryStore(BetaManagedAgentsMemoryStoreResourceParam::new(
            memory_store_id,
        ))
    }

    /// Creates a value whose `type` field is `sandbox_path`.
    ///
    /// A folder or file that the session's sandbox already holds. Nothing is mounted, and the path is
    /// not checked to exist. The session's agent must have the `read` tool enabled.
    #[must_use]
    pub fn sandbox_path(path: impl Into<String>) -> Self {
        Self::SandboxPath(BetaManagedAgentsSandboxPathResourceParams::new(path))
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
            Self::MemoryStore(_) => "memory_store",
            Self::S3Mount(_) => "s3_mount",
            Self::S3Object(_) => "s3_object",
            Self::SandboxPath(_) => "sandbox_path",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `instructions` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn instructions(&self) -> Option<&str> {
        match self {
            Self::MemoryStore(value) => value.instructions.as_deref().into_option(),
            Self::S3Mount(value) => value.instructions.as_deref().into_option(),
            Self::S3Object(value) => value.instructions.as_deref().into_option(),
            Self::SandboxPath(value) => value.instructions.as_deref().into_option(),
            Self::Unknown(value) => value.as_json()["instructions"].as_str(),
        }
    }

    /// Returns the variant's `mount_path` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn mount_path(&self) -> Option<&str> {
        match self {
            Self::S3Mount(value) => Some(value.mount_path.as_str()),
            Self::S3Object(value) => Some(value.mount_path.as_str()),
            Self::Unknown(value) => value.as_json()["mount_path"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `region` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn region(&self) -> Option<&str> {
        match self {
            Self::S3Mount(value) => Some(value.region.as_str()),
            Self::S3Object(value) => Some(value.region.as_str()),
            Self::Unknown(value) => value.as_json()["region"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `s3_uri` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn s3_uri(&self) -> Option<&str> {
        match self {
            Self::S3Mount(value) => Some(value.s3_uri.as_str()),
            Self::S3Object(value) => Some(value.s3_uri.as_str()),
            Self::Unknown(value) => value.as_json()["s3_uri"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `description` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn description(&self) -> Option<&str> {
        match self {
            Self::S3Mount(value) => value.description.as_deref().into_option(),
            Self::S3Object(value) => value.description.as_deref().into_option(),
            Self::SandboxPath(value) => value.description.as_deref().into_option(),
            Self::Unknown(value) => value.as_json()["description"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `is_output` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn is_output(&self) -> Option<bool> {
        match self {
            Self::S3Mount(value) => value.is_output.into_option(),
            Self::SandboxPath(value) => value.is_output.into_option(),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["is_output"]),
            _ => None,
        }
    }
}

impl From<BetaManagedAgentsMemoryStoreResourceParam>
    for BetaManagedAgentsBedrockSessionResourceParams
{
    #[inline]
    fn from(value: BetaManagedAgentsMemoryStoreResourceParam) -> Self {
        Self::MemoryStore(value)
    }
}

impl From<BetaManagedAgentsS3MountResourceParams>
    for BetaManagedAgentsBedrockSessionResourceParams
{
    #[inline]
    fn from(value: BetaManagedAgentsS3MountResourceParams) -> Self {
        Self::S3Mount(value)
    }
}

impl From<BetaManagedAgentsS3ObjectResourceParams>
    for BetaManagedAgentsBedrockSessionResourceParams
{
    #[inline]
    fn from(value: BetaManagedAgentsS3ObjectResourceParams) -> Self {
        Self::S3Object(value)
    }
}

impl From<BetaManagedAgentsSandboxPathResourceParams>
    for BetaManagedAgentsBedrockSessionResourceParams
{
    #[inline]
    fn from(value: BetaManagedAgentsSandboxPathResourceParams) -> Self {
        Self::SandboxPath(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsBedrockSessionResourceParams {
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
pub enum BetaManagedAgentsBedrockSessionRosterEntry {
    /// Resolved `agent` definition for a single `session_thread` on Amazon Bedrock. Snapshot of the agent
    /// at thread creation time. The multiagent roster is not repeated here; read it from the session's `agent`.
    ///
    /// `"type": "agent"`
    #[wire("agent")]
    Agent(BetaManagedAgentsBedrockSessionThreadAgent),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsBedrockSessionRosterEntry {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Agent(_) => "agent",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsBedrockSessionThreadAgent>
    for BetaManagedAgentsBedrockSessionRosterEntry
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockSessionThreadAgent) -> Self {
        Self::Agent(value)
    }
}

/// Resolved `agent` definition for a single `session_thread` on Amazon Bedrock. Snapshot of the agent
/// at thread creation time. The multiagent roster is not repeated here; read it from the session's `agent`.
///
/// On the wire: a JSON object with `"type": "agent"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "agent")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockSessionThreadAgent {
    /// Unique identifier of the agent.
    pub id: String,
    /// Description of what the agent does. Null if unset.
    #[wire(required)]
    pub description: Option<String>,
    /// MCP servers the agent connects to.
    #[wire(lazy)]
    pub mcp_servers: Vec<BetaManagedAgentsGatewayMcpServer>,
    /// Model the agent uses.
    #[wire(lazy)]
    pub model: BetaManagedAgentsModelConfig,
    /// Human-readable name of the agent.
    pub name: String,
    /// Folders of skills available to the agent, with `{session_id}` filled in.
    #[wire(lazy)]
    pub skills: Vec<BetaManagedAgentsSandboxSkill>,
    /// System prompt. Null if unset.
    #[wire(required)]
    pub system: Option<String>,
    /// Tool configurations available to the agent.
    #[wire(lazy)]
    pub tools: Vec<BetaManagedAgentsBedrockAgentTool>,
    /// Version of the agent the snapshot was taken from.
    pub version: i32,
    pub(crate) rest: Rest,
}

/// Emitted when a session update changed at least one field. The new configuration applies from the
/// next turn.
///
/// On the wire: a JSON object with `"type": "session.updated"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "session.updated")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockSessionUpdatedEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Timestamp when the update was applied.
    pub processed_at: Timestamp,
    /// The caller that made the update. Null when none was recorded.
    #[wire(required, lazy)]
    pub sent_by: Option<BetaManagedAgentsCallerIdentity>,
    /// The session's effective agent configuration after the update. Present only when the update changed
    /// `agent` (tools or mcp_servers); when present it is the full materialised snapshot, not a diff.
    #[wire(lazy)]
    pub agent: Option<BetaManagedAgentsBedrockSessionAgent>,
    /// The session's budget after the update: the new budget when set or replaced, or null when the update
    /// removed it. Present only when the update changed the budget.
    #[wire(lazy)]
    pub budget: Option<BetaManagedAgentsBudget>,
    /// The session's full metadata after the update, when this field has entries. If the field is absent
    /// or `{}`, the metadata did not change or was cleared. To get the metadata, read the session.
    pub metadata: Option<BTreeMap<String, String>>,
    /// The session's new title. Present only when the update changed it.
    pub title: Option<String>,
    pub(crate) rest: Rest,
}

/// A mid-conversation system message event. Carries system-role content that is appended to the session
/// as a `role: "system"` turn.
///
/// On the wire: a JSON object with `"type": "system.message"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "system.message")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockSystemMessageEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// System content blocks. Text-only.
    #[wire(lazy)]
    pub content: Vec<BetaManagedAgentsSystemContentBlock>,
    /// The caller that sent this event. Null when no sender was recorded.
    #[wire(required, lazy)]
    pub sent_by: Option<BetaManagedAgentsCallerIdentity>,
    /// Timestamp when this system message was processed. Omitted while the event is queued.
    pub processed_at: Option<Timestamp>,
    pub(crate) rest: Rest,
}

/// The `agent` parameter of [`BedrockSessionCreateParams`].
///
/// [`BedrockSessionCreateParams`]: crate::types::beta::bedrock::sessions::BedrockSessionCreateParams
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum BetaManagedAgentsCreateBedrockSessionAgentParams {
    /// A JSON string.
    String(String),
    /// Specification for an Agent. Provide a specific `version` or use the short-form `agent="agent_id"`
    /// for the most recent version
    Agent(BetaManagedAgentsAgentParams),
    /// Reference to an `agent` plus optional configuration overrides. Each provided field replaces the
    /// agent's value for this session; the agent resource is unchanged.
    AgentWithOverrides(BetaManagedAgentsBedrockAgentWithOverridesParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsCreateBedrockSessionAgentParams {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant, or `""` if it has none (for example, if the value is not
    /// a JSON object). For `Unknown`, returns the `type` field of the JSON.
    #[must_use]
    #[inline]
    pub fn kind(&self) -> &str {
        match self {
            Self::String(_) => "",
            Self::Agent(_) => "agent",
            Self::AgentWithOverrides(_) => "agent_with_overrides",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn id(&self) -> Option<&str> {
        match self {
            Self::Agent(value) => Some(value.id.as_str()),
            Self::AgentWithOverrides(value) => Some(value.id.as_str()),
            Self::Unknown(value) => value.as_json()["id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `version` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn version(&self) -> Option<i32> {
        match self {
            Self::Agent(value) => value.version,
            Self::AgentWithOverrides(value) => value.version.into_option(),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["version"]),
            _ => None,
        }
    }
}

impl From<String> for BetaManagedAgentsCreateBedrockSessionAgentParams {
    #[inline]
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<&str> for BetaManagedAgentsCreateBedrockSessionAgentParams {
    #[inline]
    fn from(value: &str) -> Self {
        Self::String(value.into())
    }
}

impl From<&String> for BetaManagedAgentsCreateBedrockSessionAgentParams {
    #[inline]
    fn from(value: &String) -> Self {
        Self::String(value.into())
    }
}

impl From<BetaManagedAgentsAgentParams> for BetaManagedAgentsCreateBedrockSessionAgentParams {
    #[inline]
    fn from(value: BetaManagedAgentsAgentParams) -> Self {
        Self::Agent(value)
    }
}

impl From<BetaManagedAgentsBedrockAgentWithOverridesParams>
    for BetaManagedAgentsCreateBedrockSessionAgentParams
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockAgentWithOverridesParams) -> Self {
        Self::AgentWithOverrides(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsCreateBedrockSessionAgentParams {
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

/// An S3 folder mounted into the session's sandbox.
///
/// On the wire: a JSON object with `"type": "s3_mount"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "s3_mount")]
#[non_exhaustive]
pub struct BetaManagedAgentsS3MountResource {
    /// Unique identifier of the resource.
    pub id: String,
    /// When the resource was created.
    pub created_at: Timestamp,
    /// What the folder holds. Null if unset.
    #[wire(required)]
    pub description: Option<String>,
    /// How the agent should use the folder. Null if unset.
    #[wire(required)]
    pub instructions: Option<String>,
    /// Whether the agent writes finished work here.
    pub is_output: bool,
    /// The mode the folder is mounted in each time the sandbox starts, as set when the session was created.
    /// It does not report the folder's current mode.
    pub mount_as: BetaManagedAgentsS3MountResourceMountAs,
    /// Where the folder is mounted in the sandbox.
    pub mount_path: String,
    /// AWS Region of the bucket.
    pub region: String,
    /// The S3 folder, with `{session_id}` filled in and exactly one trailing `/`.
    pub s3_uri: String,
    /// When the resource was last updated.
    pub updated_at: Timestamp,
    pub(crate) rest: Rest,
}

/// The mode the folder is mounted in each time the sandbox starts, as set when the session was created.
/// It does not report the folder's current mode.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaManagedAgentsS3MountResourceMountAs {
    /// Wire value: `read_write`.
    ReadWrite,
    /// Wire value: `read_only`.
    ReadOnly,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaManagedAgentsS3MountResourceMountAs {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::ReadWrite => "read_write",
            Self::ReadOnly => "read_only",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["read_write", "read_only"]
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
            "read_write" => Some(Self::ReadWrite),
            "read_only" => Some(Self::ReadOnly),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaManagedAgentsS3MountResourceMountAs {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaManagedAgentsS3MountResourceMountAs {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaManagedAgentsS3MountResourceMountAs {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaManagedAgentsS3MountResourceMountAs {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaManagedAgentsS3MountResourceMountAs {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaManagedAgentsS3MountResourceMountAs {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// An S3 folder to mount into the session's sandbox. It is mounted each time the sandbox starts. S3
/// folders and files must be turned on for your account (ask your AWS contact), or the create-session
/// request fails with a 400 error. The session's `environment_id` must name an AgentCore Runtime on
/// platform version V2, or an endpoint of one, and that runtime's image must be able to mount S3 folders
/// (the Claude Managed Agents for Amazon Bedrock guide shows how to build one). Otherwise the create-session
/// request fails with a 400 error, or every start of the sandbox fails with `s3_mount_error`. The session's
/// agent must have the `read` tool enabled.
///
/// On the wire: a JSON object with `"type": "s3_mount"`.
#[derive(Clone, Object)]
#[wire(request, tag = "s3_mount")]
#[non_exhaustive]
pub struct BetaManagedAgentsS3MountResourceParams {
    /// The mode the folder is mounted in each time the sandbox starts. Required, so no folder starts
    /// writable unless you ask for it. In a `read_write` folder a tool can create, replace and delete
    /// files, but cannot append to or rename them. A save that appends, renames or changes a file in
    /// place fails and can leave the file empty, so a tool should build the file elsewhere and copy
    /// it in.
    ///
    /// This is only the starting mode. Code in the sandbox may be able to mount the folder again in the
    /// other mode, and can call S3 directly as the execution role of the sandbox that `environment_id`
    /// names. That role is not the one in `execution_identity`. To keep a folder read-only, give the
    /// sandbox's execution role no write access to it.
    ///
    /// In either mode, the sandbox's execution role must be able to list and read the folder. A folder
    /// that it can write but not read can mount while it is empty, and then fail at every start with
    /// `s3_access_denied_error` once it holds a file.
    pub mount_as: BetaManagedAgentsS3MountResourceParamsMountAs,
    /// Where the folder is mounted in the sandbox: a path under `/mnt/` of letters, digits, `.`, `_`,
    /// `-` and `/`, with no empty, "." or ".." segment and no trailing `/`. Up to 1024 characters, and
    /// up to 255 characters in each segment. A segment is the text between two `/`, or the text after
    /// the last `/`. Not `/mnt/workspace` or anything under it.
    pub mount_path: String,
    /// AWS Region of the bucket, such as `us-east-1`.
    pub region: String,
    /// The S3 folder, as `s3://bucket/folder/` with one or more folder names. Up to 1024 characters,
    /// with any `{session_id}` filled in. The bucket must be a general purpose bucket. Use the bucket's
    /// name, not an access point alias. A folder name can be the template variable `{session_id}`. Send
    /// those characters as written: the service replaces them with the session's ID when the session
    /// is created.
    pub s3_uri: String,
    /// What the folder holds. Given to the model as context. Up to 1024 characters.
    pub description: Nullable<String>,
    /// How the agent should use the folder. Given to the model as context. Up to 4096 characters.
    pub instructions: Nullable<String>,
    /// Whether the agent writes finished work here. If true, the model is told to put finished work there.
    /// Defaults to false, which null also selects. Needs `mount_as` to be `read_write`.
    pub is_output: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsS3MountResourceParams {
    /// What the folder holds. Given to the model as context. Up to 1024 characters.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn description(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.description = value.into();
        self
    }

    /// How the agent should use the folder. Given to the model as context. Up to 4096 characters.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn instructions(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.instructions = value.into();
        self
    }

    /// Whether the agent writes finished work here. If true, the model is told to put finished work there.
    /// Defaults to false, which null also selects. Needs `mount_as` to be `read_write`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn is_output(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.is_output = value.into();
        self
    }
}

/// A builder for [`BetaManagedAgentsS3MountResourceParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `s3_uri`
/// - `region`
/// - `mount_path`
/// - `mount_as`
#[must_use]
pub struct BetaManagedAgentsS3MountResourceParamsBuilder<_S>(
    BetaManagedAgentsS3MountResourceParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum s3_uri {}

    #[derive(Debug)]
    pub enum region {}

    #[derive(Debug)]
    pub enum mount_path {}

    #[derive(Debug)]
    pub enum mount_as {}

    impl BetaManagedAgentsS3MountResourceParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaManagedAgentsS3MountResourceParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaManagedAgentsS3MountResourceParamsBuilder<(
            Unset<s3_uri>,
            Unset<region>,
            Unset<mount_path>,
            Unset<mount_as>,
        )> {
            let blank = Self {
                mount_as: Wire::empty(),
                mount_path: Wire::empty(),
                region: Wire::empty(),
                s3_uri: Wire::empty(),
                description: Wire::empty(),
                instructions: Wire::empty(),
                is_output: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaManagedAgentsS3MountResourceParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3, _S4> BetaManagedAgentsS3MountResourceParamsBuilder<(_S1, _S2, _S3, _S4)> {
    /// The mode the folder is mounted in each time the sandbox starts. Required, so no folder starts
    /// writable unless you ask for it. In a `read_write` folder a tool can create, replace and delete
    /// files, but cannot append to or rename them. A save that appends, renames or changes a file in
    /// place fails and can leave the file empty, so a tool should build the file elsewhere and copy
    /// it in.
    #[inline]
    pub fn mount_as(
        mut self,
        value: impl Into<BetaManagedAgentsS3MountResourceParamsMountAs>,
    ) -> BetaManagedAgentsS3MountResourceParamsBuilder<(_S1, _S2, _S3, Set)> {
        self.0.mount_as = value.into();
        BetaManagedAgentsS3MountResourceParamsBuilder(self.0, PhantomData)
    }

    /// Where the folder is mounted in the sandbox: a path under `/mnt/` of letters, digits, `.`, `_`,
    /// `-` and `/`, with no empty, "." or ".." segment and no trailing `/`. Up to 1024 characters, and
    /// up to 255 characters in each segment. A segment is the text between two `/`, or the text after
    /// the last `/`. Not `/mnt/workspace` or anything under it.
    #[inline]
    pub fn mount_path(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsS3MountResourceParamsBuilder<(_S1, _S2, Set, _S4)> {
        self.0.mount_path = value.into();
        BetaManagedAgentsS3MountResourceParamsBuilder(self.0, PhantomData)
    }

    /// AWS Region of the bucket, such as `us-east-1`.
    #[inline]
    pub fn region(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsS3MountResourceParamsBuilder<(_S1, Set, _S3, _S4)> {
        self.0.region = value.into();
        BetaManagedAgentsS3MountResourceParamsBuilder(self.0, PhantomData)
    }

    /// The S3 folder, as `s3://bucket/folder/` with one or more folder names. Up to 1024 characters,
    /// with any `{session_id}` filled in. The bucket must be a general purpose bucket. Use the bucket's
    /// name, not an access point alias. A folder name can be the template variable `{session_id}`. Send
    /// those characters as written: the service replaces them with the session's ID when the session
    /// is created.
    #[inline]
    pub fn s3_uri(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsS3MountResourceParamsBuilder<(Set, _S2, _S3, _S4)> {
        self.0.s3_uri = value.into();
        BetaManagedAgentsS3MountResourceParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaManagedAgentsS3MountResourceParams
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
        _S4: IsSet,
    {
        self.0
    }
}

impl<_S> BetaManagedAgentsS3MountResourceParamsBuilder<_S> {
    /// What the folder holds. Given to the model as context. Up to 1024 characters.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn description(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.description(value);
        self
    }

    /// How the agent should use the folder. Given to the model as context. Up to 4096 characters.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn instructions(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.instructions(value);
        self
    }

    /// Whether the agent writes finished work here. If true, the model is told to put finished work there.
    /// Defaults to false, which null also selects. Needs `mount_as` to be `read_write`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn is_output(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.0 = self.0.is_output(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaManagedAgentsS3MountResourceParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaManagedAgentsS3MountResourceParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaManagedAgentsS3MountResourceParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaManagedAgentsS3MountResourceParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// The mode the folder is mounted in each time the sandbox starts. Required, so no folder starts writable
/// unless you ask for it. In a `read_write` folder a tool can create, replace and delete files, but
/// cannot append to or rename them. A save that appends, renames or changes a file in place fails and
/// can leave the file empty, so a tool should build the file elsewhere and copy it in.
///
/// This is only the starting mode. Code in the sandbox may be able to mount the folder again in the
/// other mode, and can call S3 directly as the execution role of the sandbox that `environment_id` names.
/// That role is not the one in `execution_identity`. To keep a folder read-only, give the sandbox's execution
/// role no write access to it.
///
/// In either mode, the sandbox's execution role must be able to list and read the folder. A folder that
/// it can write but not read can mount while it is empty, and then fail at every start with `s3_access_denied_error`
/// once it holds a file.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaManagedAgentsS3MountResourceParamsMountAs {
    /// Wire value: `read_write`.
    ReadWrite,
    /// Wire value: `read_only`.
    ReadOnly,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaManagedAgentsS3MountResourceParamsMountAs {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::ReadWrite => "read_write",
            Self::ReadOnly => "read_only",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["read_write", "read_only"]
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
            "read_write" => Some(Self::ReadWrite),
            "read_only" => Some(Self::ReadOnly),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaManagedAgentsS3MountResourceParamsMountAs {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaManagedAgentsS3MountResourceParamsMountAs {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaManagedAgentsS3MountResourceParamsMountAs {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaManagedAgentsS3MountResourceParamsMountAs {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaManagedAgentsS3MountResourceParamsMountAs {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaManagedAgentsS3MountResourceParamsMountAs {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// One S3 object copied into the session's sandbox.
///
/// On the wire: a JSON object with `"type": "s3_object"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "s3_object")]
#[non_exhaustive]
pub struct BetaManagedAgentsS3ObjectResource {
    /// Unique identifier of the resource.
    pub id: String,
    /// When the resource was created.
    pub created_at: Timestamp,
    /// What the file holds. Null if unset.
    #[wire(required)]
    pub description: Option<String>,
    /// How the agent should use the file. Null if unset.
    #[wire(required)]
    pub instructions: Option<String>,
    /// Full path of the copied file in the sandbox.
    pub mount_path: String,
    /// AWS Region of the bucket.
    pub region: String,
    /// The S3 object, with `{session_id}` filled in.
    pub s3_uri: String,
    /// When the resource was last updated.
    pub updated_at: Timestamp,
    pub(crate) rest: Rest,
}

/// One S3 object to copy into the session's sandbox. It is copied when the sandbox first starts, and
/// again at a later start only if the copy is gone. To keep a changed file, have the agent save it in
/// an `s3_mount` folder mounted `read_write`. An object can be up to 100 MB, and the objects of one
/// session up to 250 MB in all, where 1 MB is 1,000,000 bytes. S3 folders and files must be turned on
/// for your account (ask your AWS contact), or the create-session request fails with a 400 error. The
/// session's `environment_id` must name an AgentCore Runtime on platform version V2, or an endpoint
/// of one, and that runtime's image must be able to mount S3 folders (the Claude Managed Agents for
/// Amazon Bedrock guide shows how to build one). Otherwise the create-session request fails with a 400
/// error, or every start of the sandbox fails with `s3_copy_error`. The session's agent must have the
/// `read` tool enabled. The runtime's execution role must be able to read the object. That role is not
/// the one in `execution_identity`.
///
/// On the wire: a JSON object with `"type": "s3_object"`.
#[derive(Clone, Object)]
#[wire(request, tag = "s3_object")]
#[non_exhaustive]
pub struct BetaManagedAgentsS3ObjectResourceParams {
    /// Full path of the copied file, its name included: a path under `/mnt/` of letters, digits, `.`,
    /// `_`, `-` and `/`, with no empty, "." or ".." segment and no trailing `/`. Up to 1024 characters,
    /// and up to 255 characters in each segment. A segment is the text between two `/`, or the text after
    /// the last `/`. Not `/mnt/workspace` itself; a path under it is accepted. The copy fails with `s3_copy_error`
    /// if the session's tools cannot write there, so use a path they can write to, such as one under
    /// `/mnt/workspace`. It fails with `mount_path_conflict_error` if the path is on storage shared
    /// between sessions.
    pub mount_path: String,
    /// AWS Region of the bucket, such as `us-east-1`.
    pub region: String,
    /// The S3 object, as `s3://bucket/name` or `s3://bucket/folder/name`, with no trailing `/`. Up to
    /// 1024 bytes in total, with any `{session_id}` filled in, and up to 255 bytes in each name after
    /// the bucket. The bucket must be a general purpose bucket. Use the bucket's name, not an access
    /// point alias.
    ///
    /// Each folder name must begin with an ASCII letter or digit and hold only ASCII letters, digits,
    /// `.`, `_` and `-`.
    ///
    /// The object's own name can hold spaces and letters of any script, as in `Q3 report.xlsx`. It cannot
    /// hold a control character, a double quote, a backtick, a backslash, braces, square or angle brackets,
    /// or any of `#`, `$`, `%`, `*`, `?`, `^`, `|` and `~`. It cannot begin with `-`, begin or end with
    /// a space, or be `.` or `..`. Some invisible or unassigned characters also fail with a 400 error.
    /// Write the name as S3 stores it: a space stays a space, not `%20`.
    ///
    /// If the service does not support spaces or other such characters in the object's name, the request
    /// fails with a 400 error, and a retry does not help. Copy the object to a name that begins with
    /// an ASCII letter or digit and holds only ASCII letters, digits, `.`, `_` and `-`, and send that name.
    ///
    /// Any name after the bucket can be exactly the template variable `{session_id}`, with no other text
    /// in that name. Send those characters as written: the service replaces them with the session's ID
    /// when the session is created.
    pub s3_uri: String,
    /// What the file holds. Given to the model as context. Up to 1024 characters.
    pub description: Nullable<String>,
    /// How the agent should use the file. Given to the model as context. Up to 4096 characters.
    pub instructions: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsS3ObjectResourceParams {
    /// What the file holds. Given to the model as context. Up to 1024 characters.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn description(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.description = value.into();
        self
    }

    /// How the agent should use the file. Given to the model as context. Up to 4096 characters.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn instructions(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.instructions = value.into();
        self
    }
}

/// A builder for [`BetaManagedAgentsS3ObjectResourceParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `s3_uri`
/// - `region`
/// - `mount_path`
#[must_use]
pub struct BetaManagedAgentsS3ObjectResourceParamsBuilder<_S>(
    BetaManagedAgentsS3ObjectResourceParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum s3_uri {}

    #[derive(Debug)]
    pub enum region {}

    #[derive(Debug)]
    pub enum mount_path {}

    impl BetaManagedAgentsS3ObjectResourceParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaManagedAgentsS3ObjectResourceParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaManagedAgentsS3ObjectResourceParamsBuilder<(
            Unset<s3_uri>,
            Unset<region>,
            Unset<mount_path>,
        )> {
            let blank = Self {
                mount_path: Wire::empty(),
                region: Wire::empty(),
                s3_uri: Wire::empty(),
                description: Wire::empty(),
                instructions: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaManagedAgentsS3ObjectResourceParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3> BetaManagedAgentsS3ObjectResourceParamsBuilder<(_S1, _S2, _S3)> {
    /// Full path of the copied file, its name included: a path under `/mnt/` of letters, digits, `.`,
    /// `_`, `-` and `/`, with no empty, "." or ".." segment and no trailing `/`. Up to 1024 characters,
    /// and up to 255 characters in each segment. A segment is the text between two `/`, or the text after
    /// the last `/`. Not `/mnt/workspace` itself; a path under it is accepted. The copy fails with `s3_copy_error`
    /// if the session's tools cannot write there, so use a path they can write to, such as one under
    /// `/mnt/workspace`. It fails with `mount_path_conflict_error` if the path is on storage shared
    /// between sessions.
    #[inline]
    pub fn mount_path(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsS3ObjectResourceParamsBuilder<(_S1, _S2, Set)> {
        self.0.mount_path = value.into();
        BetaManagedAgentsS3ObjectResourceParamsBuilder(self.0, PhantomData)
    }

    /// AWS Region of the bucket, such as `us-east-1`.
    #[inline]
    pub fn region(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsS3ObjectResourceParamsBuilder<(_S1, Set, _S3)> {
        self.0.region = value.into();
        BetaManagedAgentsS3ObjectResourceParamsBuilder(self.0, PhantomData)
    }

    /// The S3 object, as `s3://bucket/name` or `s3://bucket/folder/name`, with no trailing `/`. Up to
    /// 1024 bytes in total, with any `{session_id}` filled in, and up to 255 bytes in each name after
    /// the bucket. The bucket must be a general purpose bucket. Use the bucket's name, not an access
    /// point alias.
    #[inline]
    pub fn s3_uri(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsS3ObjectResourceParamsBuilder<(Set, _S2, _S3)> {
        self.0.s3_uri = value.into();
        BetaManagedAgentsS3ObjectResourceParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaManagedAgentsS3ObjectResourceParams
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
    {
        self.0
    }
}

impl<_S> BetaManagedAgentsS3ObjectResourceParamsBuilder<_S> {
    /// What the file holds. Given to the model as context. Up to 1024 characters.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn description(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.description(value);
        self
    }

    /// How the agent should use the file. Given to the model as context. Up to 4096 characters.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn instructions(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.instructions(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaManagedAgentsS3ObjectResourceParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaManagedAgentsS3ObjectResourceParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaManagedAgentsS3ObjectResourceParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaManagedAgentsS3ObjectResourceParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// A folder or file that the session's sandbox already holds.
///
/// On the wire: a JSON object with `"type": "sandbox_path"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "sandbox_path")]
#[non_exhaustive]
pub struct BetaManagedAgentsSandboxPathResource {
    /// Unique identifier of the resource.
    pub id: String,
    /// When the resource was created.
    pub created_at: Timestamp,
    /// What the path holds. Null if unset.
    #[wire(required)]
    pub description: Option<String>,
    /// How the agent should use the path. Null if unset.
    #[wire(required)]
    pub instructions: Option<String>,
    /// Whether the agent writes finished work here.
    pub is_output: bool,
    /// Absolute path of the folder or file.
    pub path: String,
    /// When the resource was last updated.
    pub updated_at: Timestamp,
    pub(crate) rest: Rest,
}

/// A folder or file that the session's sandbox already holds. Nothing is mounted, and the path is not
/// checked to exist. The session's agent must have the `read` tool enabled.
///
/// On the wire: a JSON object with `"type": "sandbox_path"`.
#[derive(Clone, Object)]
#[wire(request, tag = "sandbox_path")]
#[non_exhaustive]
pub struct BetaManagedAgentsSandboxPathResourceParams {
    /// Absolute path of the folder or file. Up to 1024 printable ASCII characters, with no ".." segment
    /// and no template variable.
    pub path: String,
    /// What the path holds. Given to the model as context. Up to 1024 characters.
    pub description: Nullable<String>,
    /// How the agent should use the path. Given to the model as context. Up to 4096 characters.
    pub instructions: Nullable<String>,
    /// Whether the agent writes finished work here. If true, the model is told to put finished work there.
    /// Defaults to false, which null also selects.
    pub is_output: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsSandboxPathResourceParams {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            description: Nullable::Unset,
            instructions: Nullable::Unset,
            is_output: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// What the path holds. Given to the model as context. Up to 1024 characters.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn description(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.description = value.into();
        self
    }

    /// How the agent should use the path. Given to the model as context. Up to 4096 characters.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn instructions(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.instructions = value.into();
        self
    }

    /// Whether the agent writes finished work here. If true, the model is told to put finished work there.
    /// Defaults to false, which null also selects.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn is_output(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.is_output = value.into();
        self
    }
}

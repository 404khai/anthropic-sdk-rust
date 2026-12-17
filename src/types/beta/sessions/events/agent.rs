// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The server's per-invocation judgement under the auto permission policy. Its type always equals the
/// event's top-level evaluated_permission. Open union: clients must tolerate unknown variants.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsAgentAutoEvaluatedPermission {
    /// The server judged the invocation safe to execute without client approval.
    ///
    /// `"type": "allow"`
    #[wire("allow")]
    Allow(BetaManagedAgentsAgentAutoEvaluatedPermissionAllow),
    /// The server reached no judgement; the invocation is held for client approval.
    ///
    /// `"type": "ask"`
    #[wire("ask")]
    Ask(BetaManagedAgentsAgentAutoEvaluatedPermissionAsk),
    /// The server judged the invocation high-risk, or reached no judgement and did not hold it for client
    /// approval (for example, because the organization is out of credits or has reached a spend limit):
    /// it is not executed, and an error tool result is appended in its place.
    ///
    /// `"type": "deny"`
    #[wire("deny")]
    Deny(BetaManagedAgentsAgentAutoEvaluatedPermissionDeny),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsAgentAutoEvaluatedPermission {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Allow(_) => "allow",
            Self::Ask(_) => "ask",
            Self::Deny(_) => "deny",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `reason_code` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn reason_code(&self) -> Option<&str> {
        match self {
            Self::Ask(value) => Some(value.reason_code.as_str()),
            Self::Deny(value) => Some(value.reason_code.as_str()),
            Self::Unknown(value) => value.as_json()["reason_code"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaManagedAgentsAgentAutoEvaluatedPermissionAllow>
    for BetaManagedAgentsAgentAutoEvaluatedPermission
{
    #[inline]
    fn from(value: BetaManagedAgentsAgentAutoEvaluatedPermissionAllow) -> Self {
        Self::Allow(value)
    }
}

impl From<BetaManagedAgentsAgentAutoEvaluatedPermissionAsk>
    for BetaManagedAgentsAgentAutoEvaluatedPermission
{
    #[inline]
    fn from(value: BetaManagedAgentsAgentAutoEvaluatedPermissionAsk) -> Self {
        Self::Ask(value)
    }
}

impl From<BetaManagedAgentsAgentAutoEvaluatedPermissionDeny>
    for BetaManagedAgentsAgentAutoEvaluatedPermission
{
    #[inline]
    fn from(value: BetaManagedAgentsAgentAutoEvaluatedPermissionDeny) -> Self {
        Self::Deny(value)
    }
}

/// The server judged the invocation safe to execute without client approval.
///
/// On the wire: a JSON object with `"type": "allow"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "allow")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentAutoEvaluatedPermissionAllow {
    pub(crate) rest: Rest,
}

/// The server reached no judgement; the invocation is held for client approval.
///
/// On the wire: a JSON object with `"type": "ask"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "ask")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentAutoEvaluatedPermissionAsk {
    /// The judgement's grounds in registry-bound terms, for client branching and audit rather than end-user
    /// display. Open registry; currently "indeterminate" (no judgement was reached). Clients must tolerate
    /// values outside this set.
    pub reason_code: String,
    pub(crate) rest: Rest,
}

/// The server judged the invocation high-risk, or reached no judgement and did not hold it for client
/// approval (for example, because the organization is out of credits or has reached a spend limit): it
/// is not executed, and an error tool result is appended in its place.
///
/// On the wire: a JSON object with `"type": "deny"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "deny")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentAutoEvaluatedPermissionDeny {
    /// The judgement's grounds in registry-bound terms. Open registry; currently "high_risk" (judged
    /// high-risk; the call does not run) and "indeterminate" (no judgement was reached; the call does
    /// not run). Clients must tolerate values outside this set.
    pub reason_code: String,
    pub(crate) rest: Rest,
}

/// Event emitted when the agent calls a custom tool. When `evaluated_permission` is present, act on it
/// as soon as this event arrives, without waiting for `session.status_idle`: on `allow`, run the tool
/// and send `user.custom_tool_result`; on `ask`, send `user.tool_confirmation`; on `deny`, do not run
/// the tool. The session stays `running` while it has other work to do, so an idle event for this call
/// can come much later, or never. When `evaluated_permission` is absent, no decision is shown and the
/// server may have refused the call: run it only once a `session.status_idle` lists its id in `stop_reason.event_ids`,
/// even if that takes a long time or never happens. In either case, the server can close a call before
/// the client answers it, for example at an interrupt: a result for this event's id that the client
/// did not send then appears on the thread that made the call. The call is then over: do not start the
/// tool, stop it if it is running, and send nothing more for this id.
///
/// On the wire: a JSON object with `"type": "agent.custom_tool_use"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "agent.custom_tool_use")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentCustomToolUseEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Input parameters for the tool call.
    pub input: Value,
    /// Name of the custom tool being called.
    pub name: String,
    /// Timestamp when this tool use was processed.
    pub processed_at: Option<Timestamp>,
    /// The server's permission decision for this call. allow: the call waits for the client to run the
    /// tool and send `user.custom_tool_result`. ask: the call waits for a `user.tool_confirmation` naming
    /// this event's id; if the client allows the call, it then runs the tool and sends `user.custom_tool_result`
    /// for the same id, and no new `agent.custom_tool_use` event comes for it. deny: the call is not
    /// for the client to run; the server closes it with an error result itself, and any result the client
    /// sends for this id has no effect. Can be absent, for example on events recorded before custom tools
    /// carried a permission policy. An absent value is not a decision, and the server may have refused
    /// the call: run such a call only once a `session.status_idle` lists its id in `stop_reason.event_ids`.
    /// If `evaluated_permission` is present, do not wait for an idle event.
    pub evaluated_permission: Option<BetaManagedAgentsAgentEvaluatedPermission>,
    /// Which resolved permission_policy produced evaluated_permission: always_allow, always_ask, or
    /// auto (with the server's per-invocation judgement). Absent when evaluated_permission is absent,
    /// and when the server refused the call before any policy applied (for example, the tool was removed
    /// from the session); such a refusal has evaluated_permission deny.
    #[wire(lazy)]
    pub evaluation: Option<BetaManagedAgentsAgentToolEvaluation>,
    /// When set, this event was cross-posted from a subagent's thread to surface its custom tool use
    /// on the primary thread's stream. Empty on the thread's own events. Informational only: the server
    /// routes the matching `user.custom_tool_result` by `custom_tool_use_id`, so clients do not send
    /// it back.
    pub session_thread_id: Option<String>,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaManagedAgentsAgentToolUseEvent::evaluated_permission`], [`BetaManagedAgentsAgentMcpToolUseEvent::evaluated_permission`],
/// and 2 other `evaluated_permission` fields.
///
/// [`BetaManagedAgentsAgentMcpToolUseEvent::evaluated_permission`]: field@crate::types::beta::sessions::events::BetaManagedAgentsAgentMcpToolUseEvent::evaluated_permission
/// [`BetaManagedAgentsAgentToolUseEvent::evaluated_permission`]: field@crate::types::beta::sessions::events::BetaManagedAgentsAgentToolUseEvent::evaluated_permission
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaManagedAgentsAgentEvaluatedPermission {
    /// Wire value: `allow`.
    Allow,
    /// Wire value: `ask`.
    Ask,
    /// Wire value: `deny`.
    Deny,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaManagedAgentsAgentEvaluatedPermission {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Allow => "allow",
            Self::Ask => "ask",
            Self::Deny => "deny",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["allow", "ask", "deny"]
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
            "allow" => Some(Self::Allow),
            "ask" => Some(Self::Ask),
            "deny" => Some(Self::Deny),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaManagedAgentsAgentEvaluatedPermission {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaManagedAgentsAgentEvaluatedPermission {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaManagedAgentsAgentEvaluatedPermission {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaManagedAgentsAgentEvaluatedPermission {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaManagedAgentsAgentEvaluatedPermission {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaManagedAgentsAgentEvaluatedPermission {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Event emitted when the agent asks to read one file of a skill from an MCP server.
///
/// On the wire: a JSON object with `"type": "agent.mcp_skill_read"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "agent.mcp_skill_read")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentMcpSkillReadEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// The result of the permission check for this read. If the result is `ask`, the agent will wait
    /// for a `user.mcp_skill_confirmation` event.
    pub evaluated_permission: BetaManagedAgentsAgentEvaluatedPermission,
    /// The permission policy or earlier confirmation that produced `evaluated_permission`. Null when
    /// the read was denied before any policy applied.
    #[wire(required, lazy)]
    pub evaluation: Option<BetaManagedAgentsAgentToolEvaluation>,
    /// Name of the MCP server providing the skill.
    pub mcp_server_name: String,
    /// Path of the file to read, relative to the directory that contains `SKILL.md`. The file can be
    /// `SKILL.md` itself or a supporting file.
    pub path: String,
    /// Timestamp when this event was processed.
    pub processed_at: Option<Timestamp>,
    /// The subagent's thread, when this event was cross-posted to the primary thread's stream to ask
    /// for confirmation. Null on a thread's own events.
    #[wire(required)]
    pub session_thread_id: Option<String>,
    /// Skill description provided by the MCP server. This field is null if the server hasn't listed
    /// the skill.
    #[wire(required)]
    pub skill_description: Option<String>,
    /// Skill name provided by the MCP server. Multiple skills can have the same name. This field is null
    /// if the server hasn't listed the skill.
    #[wire(required)]
    pub skill_name: Option<String>,
    /// URI of the skill's `SKILL.md`, which identifies the skill on its server.
    pub skill_uri: String,
    /// Opaque value that changes when any file in the skill changes. The agent will only receive content
    /// from this version. This field is null if the version isn't known yet, such as when the MCP server
    /// hasn't listed the skill.
    #[wire(required)]
    pub skill_version: Option<String>,
    pub(crate) rest: Rest,
}

/// Event representing the result of reading one file of a skill from an MCP server.
///
/// On the wire: a JSON object with `"type": "agent.mcp_skill_read_result"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "agent.mcp_skill_read_result")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentMcpSkillReadResultEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// What the model received from the read, or why the read failed or was denied.
    #[wire(lazy)]
    pub content: Vec<BetaManagedAgentsToolResultContentBlock>,
    /// True if the read failed or was denied.
    pub is_error: bool,
    /// The id of the `agent.mcp_skill_read` event this result corresponds to.
    pub mcp_skill_read_id: String,
    /// Timestamp when this event was processed.
    pub processed_at: Option<Timestamp>,
    pub(crate) rest: Rest,
}

/// Event representing the result of an MCP tool execution.
///
/// On the wire: a JSON object with `"type": "agent.mcp_tool_result"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "agent.mcp_tool_result")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentMcpToolResultEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// The id of the `agent.mcp_tool_use` event this result corresponds to.
    pub mcp_tool_use_id: String,
    /// Timestamp when this event was processed.
    pub processed_at: Option<Timestamp>,
    /// The result content returned by the tool.
    #[wire(lazy)]
    pub content: Option<Vec<BetaManagedAgentsToolResultContentBlock>>,
    /// Whether the tool execution resulted in an error.
    pub is_error: Option<bool>,
    pub(crate) rest: Rest,
}

/// Event emitted when the agent invokes a tool provided by an MCP server.
///
/// On the wire: a JSON object with `"type": "agent.mcp_tool_use"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "agent.mcp_tool_use")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentMcpToolUseEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Input parameters for the tool call.
    pub input: Value,
    /// Name of the MCP server providing the tool.
    pub mcp_server_name: String,
    /// Name of the MCP tool being used.
    pub name: String,
    /// Timestamp when this event was processed.
    pub processed_at: Option<Timestamp>,
    /// The evaluated permission policy for this tool invocation.
    pub evaluated_permission: Option<BetaManagedAgentsAgentEvaluatedPermission>,
    /// Which resolved permission_policy produced evaluated_permission: always_allow, always_ask, or
    /// auto (with the server's per-invocation judgement). Absent only when the server refused the call
    /// before any policy applied (for example, the named tool is not enabled in the session); such a
    /// refusal has evaluated_permission deny. An event recorded before this field existed reads as the
    /// arm its evaluated_permission implies (always_allow for allow, always_ask for ask).
    #[wire(lazy)]
    pub evaluation: Option<BetaManagedAgentsAgentToolEvaluation>,
    /// When set, this event was cross-posted from a subagent's thread to surface its permission request
    /// on the primary thread's stream. Empty on the thread's own events. Informational only: the server
    /// routes the matching `user.tool_confirmation` by `tool_use_id`, so clients do not send it back.
    pub session_thread_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Content block in an agent message.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsAgentMessageContentBlock {
    /// Regular text content.
    ///
    /// `"type": "text"`
    #[wire("text")]
    Text(BetaManagedAgentsTextBlock),
    /// Placeholder for content withheld by Anthropic model policy.
    ///
    /// `"type": "redacted"`
    #[wire("redacted")]
    Redacted(BetaManagedAgentsRedactedBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsAgentMessageContentBlock {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Text(_) => "text",
            Self::Redacted(_) => "redacted",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsTextBlock> for BetaManagedAgentsAgentMessageContentBlock {
    #[inline]
    fn from(value: BetaManagedAgentsTextBlock) -> Self {
        Self::Text(value)
    }
}

impl From<BetaManagedAgentsRedactedBlock> for BetaManagedAgentsAgentMessageContentBlock {
    #[inline]
    fn from(value: BetaManagedAgentsRedactedBlock) -> Self {
        Self::Redacted(value)
    }
}

/// An agent response event in the session conversation.
///
/// On the wire: a JSON object with `"type": "agent.message"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "agent.message")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentMessageEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Array of text blocks comprising the agent response.
    #[wire(lazy)]
    pub content: Vec<BetaManagedAgentsAgentMessageContentBlock>,
    /// Timestamp when this response was generated.
    pub processed_at: Option<Timestamp>,
    pub(crate) rest: Rest,
}

/// Indicates the agent is making forward progress via extended thinking. A progress signal, not a content carrier.
///
/// On the wire: a JSON object with `"type": "agent.thinking"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "agent.thinking")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentThinkingEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Timestamp when this thinking was produced.
    pub processed_at: Option<Timestamp>,
    pub(crate) rest: Rest,
}

/// Indicates that context compaction (summarization) occurred during the session.
///
/// On the wire: a JSON object with `"type": "agent.thread_context_compacted"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "agent.thread_context_compacted")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentThreadContextCompactedEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Timestamp when compaction was processed.
    pub processed_at: Option<Timestamp>,
    pub(crate) rest: Rest,
}

/// Delivery event written to the target thread's input stream when an agent-to-agent message arrives.
///
/// On the wire: a JSON object with `"type": "agent.thread_message_received"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "agent.thread_message_received")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentThreadMessageReceivedEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Message content blocks.
    #[wire(lazy)]
    pub content: Vec<BetaManagedAgentsUserContentBlock>,
    /// Public `sthr_` ID of the thread that sent the message.
    pub from_session_thread_id: String,
    /// Timestamp when the message was received.
    pub processed_at: Option<Timestamp>,
    /// Name of the callable agent this message came from. Absent when received from the primary agent.
    pub from_agent_name: Option<String>,
    pub(crate) rest: Rest,
}

/// Observability event emitted to the sender's output stream when an agent-to-agent message is sent.
///
/// On the wire: a JSON object with `"type": "agent.thread_message_sent"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "agent.thread_message_sent")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentThreadMessageSentEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Message content blocks.
    #[wire(lazy)]
    pub content: Vec<BetaManagedAgentsUserContentBlock>,
    /// Timestamp when the message was sent.
    pub processed_at: Option<Timestamp>,
    /// Public `sthr_` ID of the thread the message was sent to.
    pub to_session_thread_id: String,
    /// Name of the callable agent this message was sent to. Absent when sent to the primary agent.
    pub to_agent_name: Option<String>,
    pub(crate) rest: Rest,
}

/// Names the resolved permission_policy that produced evaluated_permission, and under auto carries the
/// judgement. Open union: clients must tolerate unknown variants.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsAgentToolEvaluation {
    /// The resolved permission_policy was always_allow; accompanies evaluated_permission "allow".
    ///
    /// `"type": "always_allow"`
    #[wire("always_allow")]
    AlwaysAllow(BetaManagedAgentsAgentToolEvaluationAlwaysAllow),
    /// The resolved permission_policy was always_ask; accompanies evaluated_permission "ask".
    ///
    /// `"type": "always_ask"`
    #[wire("always_ask")]
    AlwaysAsk(BetaManagedAgentsAgentToolEvaluationAlwaysAsk),
    /// The resolved permission_policy was auto: the server judged this invocation individually.
    ///
    /// `"type": "auto"`
    #[wire("auto")]
    Auto(BetaManagedAgentsAgentToolEvaluationAuto),
    /// The client already approved this version of the MCP skill in this session. The agent can read
    /// the skill, and evaluated_permission is "allow".
    ///
    /// `"type": "previously_confirmed"`
    #[wire("previously_confirmed")]
    PreviouslyConfirmed(BetaManagedAgentsAgentToolEvaluationPreviouslyConfirmed),
    /// This version of the MCP skill has no current approval in this session. The skill's permission_policy
    /// is ask_once, so evaluated_permission is "ask".
    ///
    /// `"type": "ask_once"`
    #[wire("ask_once")]
    AskOnce(BetaManagedAgentsAgentToolEvaluationAskOnce),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsAgentToolEvaluation {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::AlwaysAllow(_) => "always_allow",
            Self::AlwaysAsk(_) => "always_ask",
            Self::Auto(_) => "auto",
            Self::PreviouslyConfirmed(_) => "previously_confirmed",
            Self::AskOnce(_) => "ask_once",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsAgentToolEvaluationAlwaysAllow>
    for BetaManagedAgentsAgentToolEvaluation
{
    #[inline]
    fn from(value: BetaManagedAgentsAgentToolEvaluationAlwaysAllow) -> Self {
        Self::AlwaysAllow(value)
    }
}

impl From<BetaManagedAgentsAgentToolEvaluationAlwaysAsk> for BetaManagedAgentsAgentToolEvaluation {
    #[inline]
    fn from(value: BetaManagedAgentsAgentToolEvaluationAlwaysAsk) -> Self {
        Self::AlwaysAsk(value)
    }
}

impl From<BetaManagedAgentsAgentToolEvaluationAuto> for BetaManagedAgentsAgentToolEvaluation {
    #[inline]
    fn from(value: BetaManagedAgentsAgentToolEvaluationAuto) -> Self {
        Self::Auto(value)
    }
}

impl From<BetaManagedAgentsAgentToolEvaluationPreviouslyConfirmed>
    for BetaManagedAgentsAgentToolEvaluation
{
    #[inline]
    fn from(value: BetaManagedAgentsAgentToolEvaluationPreviouslyConfirmed) -> Self {
        Self::PreviouslyConfirmed(value)
    }
}

impl From<BetaManagedAgentsAgentToolEvaluationAskOnce> for BetaManagedAgentsAgentToolEvaluation {
    #[inline]
    fn from(value: BetaManagedAgentsAgentToolEvaluationAskOnce) -> Self {
        Self::AskOnce(value)
    }
}

/// The resolved permission_policy was always_allow; accompanies evaluated_permission "allow".
///
/// On the wire: a JSON object with `"type": "always_allow"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "always_allow")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentToolEvaluationAlwaysAllow {
    pub(crate) rest: Rest,
}

/// The resolved permission_policy was always_ask; accompanies evaluated_permission "ask".
///
/// On the wire: a JSON object with `"type": "always_ask"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "always_ask")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentToolEvaluationAlwaysAsk {
    pub(crate) rest: Rest,
}

/// This version of the MCP skill has no current approval in this session. The skill's permission_policy
/// is ask_once, so evaluated_permission is "ask".
///
/// On the wire: a JSON object with `"type": "ask_once"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "ask_once")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentToolEvaluationAskOnce {
    pub(crate) rest: Rest,
}

/// The resolved permission_policy was auto: the server judged this invocation individually.
///
/// On the wire: a JSON object with `"type": "auto"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "auto")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentToolEvaluationAuto {
    /// The server's judgement for this invocation.
    #[wire(lazy)]
    pub evaluated_permission: BetaManagedAgentsAgentAutoEvaluatedPermission,
    pub(crate) rest: Rest,
}

/// The client already approved this version of the MCP skill in this session. The agent can read the
/// skill, and evaluated_permission is "allow".
///
/// On the wire: a JSON object with `"type": "previously_confirmed"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "previously_confirmed")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentToolEvaluationPreviouslyConfirmed {
    /// The id of the `user.mcp_skill_confirmation` event that gave the approval.
    pub confirmation_id: String,
    pub(crate) rest: Rest,
}

/// Event representing the result of an agent tool execution.
///
/// On the wire: a JSON object with `"type": "agent.tool_result"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "agent.tool_result")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentToolResultEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Timestamp when this event was processed.
    pub processed_at: Option<Timestamp>,
    /// The id of the `agent.tool_use` event this result corresponds to.
    pub tool_use_id: String,
    /// The result content returned by the tool.
    #[wire(lazy)]
    pub content: Option<Vec<BetaManagedAgentsToolResultContentBlock>>,
    /// Whether the tool execution resulted in an error.
    pub is_error: Option<bool>,
    pub(crate) rest: Rest,
}

/// Event emitted when the agent invokes a built-in agent tool.
///
/// On the wire: a JSON object with `"type": "agent.tool_use"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "agent.tool_use")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentToolUseEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Input parameters for the tool call.
    pub input: Value,
    /// Name of the agent tool being used.
    pub name: String,
    /// Timestamp when this event was processed.
    pub processed_at: Option<Timestamp>,
    /// The evaluated permission policy for this tool invocation.
    pub evaluated_permission: Option<BetaManagedAgentsAgentEvaluatedPermission>,
    /// Which resolved permission_policy produced evaluated_permission: always_allow, always_ask, or
    /// auto (with the server's per-invocation judgement). Absent only when the server refused the call
    /// before any policy applied (for example, the named tool is not enabled in the session); such a
    /// refusal has evaluated_permission deny. An event recorded before this field existed reads as the
    /// arm its evaluated_permission implies (always_allow for allow, always_ask for ask).
    #[wire(lazy)]
    pub evaluation: Option<BetaManagedAgentsAgentToolEvaluation>,
    /// When set, this event was cross-posted from a subagent's thread to surface its permission request
    /// on the primary thread's stream. Empty on the thread's own events. Informational only: the server
    /// routes the matching `user.tool_confirmation` or `user.tool_result` by `tool_use_id`, so clients
    /// do not send it back.
    pub session_thread_id: Option<String>,
    pub(crate) rest: Rest,
}

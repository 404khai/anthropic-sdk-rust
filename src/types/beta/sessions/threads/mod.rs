// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{
    borrow::{Borrow, Cow},
    marker::PhantomData,
};

use serde_json::Value;
use wire_derive::{Object, StringEnum, Union};

use crate::{
    IntoParams, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{
        UnknownValue, UnknownVariant,
        beta::{
            AnthropicBeta, BetaMonetaryAmount,
            agents::{
                BetaManagedAgentsAdvisor, BetaManagedAgentsExecutionIdentity,
                BetaManagedAgentsModelConfig, BetaManagedAgentsSessionThreadAgent,
            },
            sessions::{
                BetaManagedAgentsBudget, BetaManagedAgentsCacheCreationUsage,
                BetaManagedAgentsDeltaEvent, BetaManagedAgentsServerToolUsage,
                BetaManagedAgentsSessionUpdatedEvent, BetaManagedAgentsSessionUsageEvent,
                BetaManagedAgentsStartEvent, BetaManagedAgentsSystemMessageEvent,
                BetaManagedAgentsUserToolResultEvent,
                events::{
                    BetaManagedAgentsAgentCustomToolUseEvent,
                    BetaManagedAgentsAgentEvaluatedPermission,
                    BetaManagedAgentsAgentMcpSkillReadEvent,
                    BetaManagedAgentsAgentMcpSkillReadResultEvent,
                    BetaManagedAgentsAgentMcpToolResultEvent,
                    BetaManagedAgentsAgentMcpToolUseEvent, BetaManagedAgentsAgentMessageEvent,
                    BetaManagedAgentsAgentThinkingEvent,
                    BetaManagedAgentsAgentThreadContextCompactedEvent,
                    BetaManagedAgentsAgentThreadMessageReceivedEvent,
                    BetaManagedAgentsAgentThreadMessageSentEvent,
                    BetaManagedAgentsAgentToolEvaluation, BetaManagedAgentsAgentToolResultEvent,
                    BetaManagedAgentsAgentToolUseEvent, BetaManagedAgentsInputEvent,
                    BetaManagedAgentsSessionDeletedEvent, BetaManagedAgentsSessionErrorEvent,
                    BetaManagedAgentsSessionEvent, BetaManagedAgentsSessionStatusIdleEvent,
                    BetaManagedAgentsSessionStatusRescheduledEvent,
                    BetaManagedAgentsSessionStatusRunningEvent,
                    BetaManagedAgentsSessionStatusTerminatedEvent,
                    BetaManagedAgentsSessionStopDetails,
                    BetaManagedAgentsSessionThreadCreatedEvent,
                    BetaManagedAgentsSessionThreadStatusIdleEvent,
                    BetaManagedAgentsSessionThreadStatusRescheduledEvent,
                    BetaManagedAgentsSessionThreadStatusRunningEvent,
                    BetaManagedAgentsSessionThreadStatusTerminatedEvent,
                    BetaManagedAgentsSpanModelRequestEndEvent,
                    BetaManagedAgentsSpanModelRequestStartEvent,
                    BetaManagedAgentsSpanOutcomeEvaluationEndEvent,
                    BetaManagedAgentsSpanOutcomeEvaluationOngoingEvent,
                    BetaManagedAgentsSpanOutcomeEvaluationStartEvent,
                    BetaManagedAgentsStreamSessionEvents,
                    BetaManagedAgentsUserCustomToolResultEvent,
                    BetaManagedAgentsUserDefineOutcomeEvent, BetaManagedAgentsUserInterruptEvent,
                    BetaManagedAgentsUserMcpSkillConfirmationEvent,
                    BetaManagedAgentsUserMessageEvent, BetaManagedAgentsUserToolConfirmationEvent,
                    BetaManagedAgentsWorkflowRunCreatedEvent,
                    BetaManagedAgentsWorkflowRunErrorEvent,
                    BetaManagedAgentsWorkflowRunPhaseEndedEvent,
                    BetaManagedAgentsWorkflowRunPhaseStartedEvent,
                    BetaManagedAgentsWorkflowRunStatusEndedEvent,
                    BetaManagedAgentsWorkflowRunStatusIdleEvent,
                    BetaManagedAgentsWorkflowRunStatusRunningEvent,
                },
            },
        },
    },
    wire::{Rest, Wire},
};

#[doc(no_inline)]
pub use crate::types::beta::agents::BetaManagedAgentsAgentTool;

#[doc(no_inline)]
pub use crate::types::beta::agents::BetaManagedAgentsMcpServer;

#[doc(no_inline)]
pub use crate::types::beta::agents::BetaManagedAgentsSkill;

/// Params and responses of `client.beta().sessions().threads().events()`.
///
/// - [`list`](crate::resources::beta::sessions::threads::events::Events::list) takes [`EventListParams`](crate::types::beta::sessions::threads::events::EventListParams) and returns pages of [`BetaManagedAgentsSessionEvent`](crate::types::beta::sessions::events::BetaManagedAgentsSessionEvent).
/// - [`stream`](crate::resources::beta::sessions::threads::events::Events::stream) takes [`EventStreamParams`](crate::types::beta::sessions::threads::events::EventStreamParams) and returns a stream of [`BetaManagedAgentsStreamSessionThreadEvents`](crate::types::beta::sessions::threads::BetaManagedAgentsStreamSessionThreadEvents).
pub mod events;

/// An agent that has no Agent resource, and so no `id` or `version`. It is defined inline, in a workflow
/// run's plan or when a session thread is spawned, and is not saved.
///
/// On the wire: a JSON object with `"type": "inline"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "inline")]
#[non_exhaustive]
pub struct BetaManagedAgentsInlineAgent {
    /// The `description` field.
    #[wire(required)]
    pub description: Option<String>,
    /// The session's execution principal.
    #[wire(lazy)]
    pub execution_identity: Option<BetaManagedAgentsExecutionIdentity>,
    /// The `mcp_servers` field.
    #[wire(lazy)]
    pub mcp_servers: Vec<BetaManagedAgentsMcpServer>,
    /// Model identifier and configuration.
    #[wire(lazy)]
    pub model: BetaManagedAgentsModelConfig,
    /// The name that the agent's definition gave, or one that the server assigned.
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
    pub(crate) rest: Rest,
}

/// An execution thread within a `session`. Each session has one primary thread plus zero or more child threads.
///
/// On the wire: a JSON object with `"type": "session_thread"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "session_thread")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionThread {
    /// Unique identifier for this thread.
    pub id: String,
    /// Resolved agent definition for this thread. Snapshot of the agent at thread creation time.
    #[wire(lazy)]
    pub agent: BetaManagedAgentsSessionThreadAgentEntry,
    /// When the thread was archived. Null if not archived.
    #[wire(required)]
    pub archived_at: Option<Timestamp>,
    /// When the thread was created.
    pub created_at: Timestamp,
    /// Parent thread that spawned this thread. Null for the primary thread.
    #[wire(required)]
    pub parent_thread_id: Option<String>,
    /// The session this thread belongs to.
    pub session_id: String,
    /// Timing statistics for this thread. Null until the thread's first status transition.
    #[wire(required, lazy)]
    pub stats: Option<BetaManagedAgentsSessionThreadStats>,
    /// Current execution status of the thread.
    pub status: BetaManagedAgentsSessionThreadStatus,
    /// When the thread was last updated.
    pub updated_at: Timestamp,
    /// Cumulative token usage for this thread. Null until the thread's first idle transition.
    #[wire(required, lazy)]
    pub usage: Option<BetaManagedAgentsSessionThreadUsage>,
    /// Identifier of the workflow run that created the thread, or `null` for any other thread.
    #[wire(required)]
    pub workflow_run_id: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsSessionThread {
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

/// The resolved agent a `session_thread` runs.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsSessionThreadAgentEntry {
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
    /// An agent that has no Agent resource, and so no `id` or `version`. It is defined inline, in a workflow
    /// run's plan or when a session thread is spawned, and is not saved.
    ///
    /// `"type": "inline"`
    #[wire("inline")]
    Inline(BetaManagedAgentsInlineAgent),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsSessionThreadAgentEntry {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Agent(_) => "agent",
            Self::Advisor(_) => "advisor",
            Self::Inline(_) => "inline",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `description` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn description(&self) -> Option<&str> {
        match self {
            Self::Agent(value) => value.description.as_deref(),
            Self::Inline(value) => value.description.as_deref(),
            Self::Unknown(value) => value.as_json()["description"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `execution_identity` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn execution_identity(&self) -> Option<Cow<'_, BetaManagedAgentsExecutionIdentity>> {
        match self {
            Self::Agent(value) => value.execution_identity.as_ref().map(Cow::Borrowed),
            Self::Inline(value) => value.execution_identity.as_ref().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["execution_identity"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `mcp_servers` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn mcp_servers(&self) -> Option<Cow<'_, [BetaManagedAgentsMcpServer]>> {
        match self {
            Self::Agent(value) => Some(Cow::Borrowed(&value.mcp_servers)),
            Self::Inline(value) => Some(Cow::Borrowed(&value.mcp_servers)),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["mcp_servers"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `model` field, or `None` if there is none or the field has a different type.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn model(&self) -> Option<Cow<'_, BetaManagedAgentsModelConfig>> {
        match self {
            Self::Agent(value) => Some(Cow::Borrowed(&value.model)),
            Self::Inline(value) => Some(Cow::Borrowed(&value.model)),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["model"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `name` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn name(&self) -> Option<&str> {
        match self {
            Self::Agent(value) => Some(value.name.as_str()),
            Self::Inline(value) => Some(value.name.as_str()),
            Self::Unknown(value) => value.as_json()["name"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `skills` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn skills(&self) -> Option<Cow<'_, [BetaManagedAgentsSkill]>> {
        match self {
            Self::Agent(value) => Some(Cow::Borrowed(&value.skills)),
            Self::Inline(value) => Some(Cow::Borrowed(&value.skills)),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["skills"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `system` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn system(&self) -> Option<&str> {
        match self {
            Self::Agent(value) => value.system.as_deref(),
            Self::Inline(value) => value.system.as_deref(),
            Self::Unknown(value) => value.as_json()["system"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `tools` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn tools(&self) -> Option<Cow<'_, [BetaManagedAgentsAgentTool]>> {
        match self {
            Self::Agent(value) => Some(Cow::Borrowed(&value.tools)),
            Self::Inline(value) => Some(Cow::Borrowed(&value.tools)),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["tools"]).map(Cow::Owned)
            }
            _ => None,
        }
    }
}

impl From<BetaManagedAgentsSessionThreadAgent> for BetaManagedAgentsSessionThreadAgentEntry {
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadAgent) -> Self {
        Self::Agent(value)
    }
}

impl From<BetaManagedAgentsAdvisor> for BetaManagedAgentsSessionThreadAgentEntry {
    #[inline]
    fn from(value: BetaManagedAgentsAdvisor) -> Self {
        Self::Advisor(value)
    }
}

impl From<BetaManagedAgentsInlineAgent> for BetaManagedAgentsSessionThreadAgentEntry {
    #[inline]
    fn from(value: BetaManagedAgentsInlineAgent) -> Self {
        Self::Inline(value)
    }
}

/// Timing statistics for a session thread.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionThreadStats {
    /// Cumulative time in seconds the thread spent actively running. Excludes idle time.
    pub active_seconds: Option<f64>,
    /// Elapsed time since thread creation in seconds. For archived threads, frozen at the final update.
    pub duration_seconds: Option<f64>,
    /// Time in seconds for the thread to begin running. Zero for child threads, which start immediately.
    pub startup_seconds: Option<f64>,
    pub(crate) rest: Rest,
}

/// The element type of the `statuses` parameter of [`ThreadListParams`].
///
/// Also the type of the [`BetaManagedAgentsSessionThread::status`] and [`BetaManagedAgentsBedrockSessionThread::status`] fields.
///
/// [`ThreadListParams`]: crate::types::beta::sessions::threads::ThreadListParams
/// [`BetaManagedAgentsSessionThread::status`]: field@crate::types::beta::sessions::threads::BetaManagedAgentsSessionThread::status
/// [`BetaManagedAgentsBedrockSessionThread::status`]: field@crate::types::beta::bedrock::sessions::threads::BetaManagedAgentsBedrockSessionThread::status
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaManagedAgentsSessionThreadStatus {
    /// Wire value: `running`.
    Running,
    /// Wire value: `idle`.
    Idle,
    /// Wire value: `rescheduling`.
    Rescheduling,
    /// Wire value: `terminated`.
    Terminated,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaManagedAgentsSessionThreadStatus {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Running => "running",
            Self::Idle => "idle",
            Self::Rescheduling => "rescheduling",
            Self::Terminated => "terminated",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["running", "idle", "rescheduling", "terminated"]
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
            "running" => Some(Self::Running),
            "idle" => Some(Self::Idle),
            "rescheduling" => Some(Self::Rescheduling),
            "terminated" => Some(Self::Terminated),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaManagedAgentsSessionThreadStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaManagedAgentsSessionThreadStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaManagedAgentsSessionThreadStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaManagedAgentsSessionThreadStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaManagedAgentsSessionThreadStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaManagedAgentsSessionThreadStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Cumulative token usage for a session thread across all turns.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionThreadUsage {
    /// Cumulative time in seconds this thread spent in running status. Equal to `stats.active_seconds`;
    /// surfaced here so a thread's usage carries every quantity its cost is priced on.
    pub active_seconds: Option<f64>,
    /// Tokens used to create prompt cache entries, broken down by cache TTL.
    #[wire(lazy)]
    pub cache_creation: Option<BetaManagedAgentsCacheCreationUsage>,
    /// Total tokens read from prompt cache.
    pub cache_read_input_tokens: Option<i64>,
    /// Total input tokens consumed across all turns.
    pub input_tokens: Option<i64>,
    /// Cumulative list cost of this thread across all turns, priced at public list rates. Absent until
    /// cost tracking is available for the thread. Each figure is rounded to the nearest cent independently
    /// and the session's aggregate `usage.list_cost` additionally includes session runtime, so per-thread
    /// costs do not sum exactly to the session figure; the session figure is authoritative and is what
    /// a budget is enforced against.
    #[wire(lazy)]
    pub list_cost: Option<BetaMonetaryAmount>,
    /// Total output tokens generated across all turns.
    pub output_tokens: Option<i64>,
    /// Cumulative server-executed tool usage across all turns of this thread. Absent until server-tool
    /// tracking is available for the thread.
    #[wire(lazy)]
    pub server_tool_use: Option<BetaManagedAgentsServerToolUsage>,
    pub(crate) rest: Rest,
}

/// Server-sent event in a single thread's stream.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsStreamSessionThreadEvents {
    /// A user message event in the session conversation.
    ///
    /// `"type": "user.message"`
    #[doc(alias = "user.message")]
    #[wire("user.message")]
    UserMessage(BetaManagedAgentsUserMessageEvent),
    /// An interrupt event that pauses agent execution and returns control to the user.
    ///
    /// `"type": "user.interrupt"`
    #[doc(alias = "user.interrupt")]
    #[wire("user.interrupt")]
    UserInterrupt(BetaManagedAgentsUserInterruptEvent),
    /// A tool confirmation event that approves or denies a pending tool execution.
    ///
    /// `"type": "user.tool_confirmation"`
    #[doc(alias = "user.tool_confirmation")]
    #[wire("user.tool_confirmation")]
    UserToolConfirmation(BetaManagedAgentsUserToolConfirmationEvent),
    /// Event sent by the client providing the result of a custom tool execution.
    ///
    /// `"type": "user.custom_tool_result"`
    #[doc(alias = "user.custom_tool_result")]
    #[wire("user.custom_tool_result")]
    UserCustomToolResult(BetaManagedAgentsUserCustomToolResultEvent),
    /// Event emitted when the agent calls a custom tool. When `evaluated_permission` is present, act
    /// on it as soon as this event arrives, without waiting for `session.status_idle`: on `allow`, run
    /// the tool and send `user.custom_tool_result`; on `ask`, send `user.tool_confirmation`; on `deny`,
    /// do not run the tool. The session stays `running` while it has other work to do, so an idle event
    /// for this call can come much later, or never. When `evaluated_permission` is absent, no decision
    /// is shown and the server may have refused the call: run it only once a `session.status_idle` lists
    /// its id in `stop_reason.event_ids`, even if that takes a long time or never happens. In either
    /// case, the server can close a call before the client answers it, for example at an interrupt: a
    /// result for this event's id that the client did not send then appears on the thread that made
    /// the call. The call is then over: do not start the tool, stop it if it is running, and send nothing
    /// more for this id.
    ///
    /// `"type": "agent.custom_tool_use"`
    #[doc(alias = "agent.custom_tool_use")]
    #[wire("agent.custom_tool_use")]
    AgentCustomToolUse(BetaManagedAgentsAgentCustomToolUseEvent),
    /// An agent response event in the session conversation.
    ///
    /// `"type": "agent.message"`
    #[doc(alias = "agent.message")]
    #[wire("agent.message")]
    AgentMessage(BetaManagedAgentsAgentMessageEvent),
    /// Indicates the agent is making forward progress via extended thinking. A progress signal, not
    /// a content carrier.
    ///
    /// `"type": "agent.thinking"`
    #[doc(alias = "agent.thinking")]
    #[wire("agent.thinking")]
    AgentThinking(BetaManagedAgentsAgentThinkingEvent),
    /// Event emitted when the agent invokes a tool provided by an MCP server.
    ///
    /// `"type": "agent.mcp_tool_use"`
    #[doc(alias = "agent.mcp_tool_use")]
    #[wire("agent.mcp_tool_use")]
    AgentMcpToolUse(BetaManagedAgentsAgentMcpToolUseEvent),
    /// Event representing the result of an MCP tool execution.
    ///
    /// `"type": "agent.mcp_tool_result"`
    #[doc(alias = "agent.mcp_tool_result")]
    #[wire("agent.mcp_tool_result")]
    AgentMcpToolResult(BetaManagedAgentsAgentMcpToolResultEvent),
    /// Event emitted when the agent invokes a built-in agent tool.
    ///
    /// `"type": "agent.tool_use"`
    #[doc(alias = "agent.tool_use")]
    #[wire("agent.tool_use")]
    AgentToolUse(BetaManagedAgentsAgentToolUseEvent),
    /// Event representing the result of an agent tool execution.
    ///
    /// `"type": "agent.tool_result"`
    #[doc(alias = "agent.tool_result")]
    #[wire("agent.tool_result")]
    AgentToolResult(BetaManagedAgentsAgentToolResultEvent),
    /// Delivery event written to the target thread's input stream when an agent-to-agent message arrives.
    ///
    /// `"type": "agent.thread_message_received"`
    #[doc(alias = "agent.thread_message_received")]
    #[wire("agent.thread_message_received")]
    AgentThreadMessageReceived(BetaManagedAgentsAgentThreadMessageReceivedEvent),
    /// Observability event emitted to the sender's output stream when an agent-to-agent message is sent.
    ///
    /// `"type": "agent.thread_message_sent"`
    #[doc(alias = "agent.thread_message_sent")]
    #[wire("agent.thread_message_sent")]
    AgentThreadMessageSent(BetaManagedAgentsAgentThreadMessageSentEvent),
    /// Indicates that context compaction (summarization) occurred during the session.
    ///
    /// `"type": "agent.thread_context_compacted"`
    #[doc(alias = "agent.thread_context_compacted")]
    #[wire("agent.thread_context_compacted")]
    AgentThreadContextCompacted(BetaManagedAgentsAgentThreadContextCompactedEvent),
    /// An error event indicating a problem occurred during session execution.
    ///
    /// `"type": "session.error"`
    #[doc(alias = "session.error")]
    #[wire("session.error")]
    SessionError(BetaManagedAgentsSessionErrorEvent),
    /// Indicates the session is recovering from an error state and is rescheduled for execution.
    ///
    /// `"type": "session.status_rescheduled"`
    #[doc(alias = "session.status_rescheduled")]
    #[wire("session.status_rescheduled")]
    SessionStatusRescheduled(BetaManagedAgentsSessionStatusRescheduledEvent),
    /// Indicates the session is actively running and the agent is working.
    ///
    /// `"type": "session.status_running"`
    #[doc(alias = "session.status_running")]
    #[wire("session.status_running")]
    SessionStatusRunning(BetaManagedAgentsSessionStatusRunningEvent),
    /// Indicates the agent has paused and is awaiting user input.
    ///
    /// `"type": "session.status_idle"`
    #[doc(alias = "session.status_idle")]
    #[wire("session.status_idle")]
    SessionStatusIdle(BetaManagedAgentsSessionStatusIdleEvent),
    /// Indicates the session has terminated, either due to an error or completion.
    ///
    /// `"type": "session.status_terminated"`
    #[doc(alias = "session.status_terminated")]
    #[wire("session.status_terminated")]
    SessionStatusTerminated(BetaManagedAgentsSessionStatusTerminatedEvent),
    /// Emitted when a child thread is created. Written to the parent thread's output stream so clients
    /// observing the session see child creation.
    ///
    /// `"type": "session.thread_created"`
    #[doc(alias = "session.thread_created")]
    #[wire("session.thread_created")]
    SessionThreadCreated(BetaManagedAgentsSessionThreadCreatedEvent),
    /// Emitted when an outcome evaluation cycle begins.
    ///
    /// `"type": "span.outcome_evaluation_start"`
    #[doc(alias = "span.outcome_evaluation_start")]
    #[wire("span.outcome_evaluation_start")]
    SpanOutcomeEvaluationStart(BetaManagedAgentsSpanOutcomeEvaluationStartEvent),
    /// Emitted when an outcome evaluation cycle completes. Carries the verdict and aggregate token usage.
    /// A verdict of `needs_revision` means another evaluation cycle follows; `satisfied`, `max_iterations_reached`,
    /// `failed`, or `interrupted` are terminal — no further evaluation cycles follow.
    ///
    /// `"type": "span.outcome_evaluation_end"`
    #[doc(alias = "span.outcome_evaluation_end")]
    #[wire("span.outcome_evaluation_end")]
    SpanOutcomeEvaluationEnd(BetaManagedAgentsSpanOutcomeEvaluationEndEvent),
    /// Emitted when a model request is initiated by the agent.
    ///
    /// `"type": "span.model_request_start"`
    #[doc(alias = "span.model_request_start")]
    #[wire("span.model_request_start")]
    SpanModelRequestStart(BetaManagedAgentsSpanModelRequestStartEvent),
    /// Emitted when a model request completes.
    ///
    /// `"type": "span.model_request_end"`
    #[doc(alias = "span.model_request_end")]
    #[wire("span.model_request_end")]
    SpanModelRequestEnd(BetaManagedAgentsSpanModelRequestEndEvent),
    /// Periodic heartbeat emitted while an outcome evaluation cycle is in progress. Distinguishes 'evaluation
    /// is actively running' from 'evaluation is stuck' between the corresponding `span.outcome_evaluation_start`
    /// and `span.outcome_evaluation_end` events.
    ///
    /// `"type": "span.outcome_evaluation_ongoing"`
    #[doc(alias = "span.outcome_evaluation_ongoing")]
    #[wire("span.outcome_evaluation_ongoing")]
    SpanOutcomeEvaluationOngoing(BetaManagedAgentsSpanOutcomeEvaluationOngoingEvent),
    /// Echo of a `user.define_outcome` input event. Carries the server-generated `outcome_id` that subsequent
    /// `span.outcome_evaluation_*` events reference.
    ///
    /// `"type": "user.define_outcome"`
    #[doc(alias = "user.define_outcome")]
    #[wire("user.define_outcome")]
    UserDefineOutcome(BetaManagedAgentsUserDefineOutcomeEvent),
    /// Emitted when a session has been deleted. Terminates any active event stream — no further events
    /// will be emitted for this session.
    ///
    /// `"type": "session.deleted"`
    #[doc(alias = "session.deleted")]
    #[wire("session.deleted")]
    SessionDeleted(BetaManagedAgentsSessionDeletedEvent),
    /// A session thread has begun executing. Emitted on the thread's own stream and cross-posted to the
    /// primary stream for child threads.
    ///
    /// `"type": "session.thread_status_running"`
    #[doc(alias = "session.thread_status_running")]
    #[wire("session.thread_status_running")]
    SessionThreadStatusRunning(BetaManagedAgentsSessionThreadStatusRunningEvent),
    /// A session thread has yielded and is awaiting input. Emitted on the thread's own stream and cross-posted
    /// to the primary stream for child threads.
    ///
    /// `"type": "session.thread_status_idle"`
    #[doc(alias = "session.thread_status_idle")]
    #[wire("session.thread_status_idle")]
    SessionThreadStatusIdle(BetaManagedAgentsSessionThreadStatusIdleEvent),
    /// A session thread has terminated and will accept no further input. Emitted on the thread's own
    /// stream and cross-posted to the primary stream for child threads.
    ///
    /// `"type": "session.thread_status_terminated"`
    #[doc(alias = "session.thread_status_terminated")]
    #[wire("session.thread_status_terminated")]
    SessionThreadStatusTerminated(BetaManagedAgentsSessionThreadStatusTerminatedEvent),
    /// Event sent by the client providing the result of an agent-toolset tool execution. Only valid on
    /// `self_hosted` environments, where sandbox-routed tools are executed by the client rather than
    /// the server.
    ///
    /// `"type": "user.tool_result"`
    #[doc(alias = "user.tool_result")]
    #[wire("user.tool_result")]
    UserToolResult(BetaManagedAgentsUserToolResultEvent),
    /// A session thread hit a transient error and is retrying automatically. Emitted on the thread's
    /// own stream and cross-posted to the primary stream for child threads.
    ///
    /// `"type": "session.thread_status_rescheduled"`
    #[doc(alias = "session.thread_status_rescheduled")]
    #[wire("session.thread_status_rescheduled")]
    SessionThreadStatusRescheduled(BetaManagedAgentsSessionThreadStatusRescheduledEvent),
    /// Emitted when an UpdateSession request changed at least one field. Carries only the fields that
    /// changed; absent fields were not part of the update. The new configuration applies from the next turn.
    ///
    /// `"type": "session.updated"`
    #[doc(alias = "session.updated")]
    #[wire("session.updated")]
    SessionUpdated(BetaManagedAgentsSessionUpdatedEvent),
    /// Opens a preview of a buffered event. Carries the previewed event's type and id only. Followed
    /// by zero or more event_delta events with the same event id, normally concluded by the buffered
    /// event carrying that id. If the producing model request ends without that event (an error or interrupt
    /// mid-stream), its terminal span.model_request_end closes the preview. Only sent on stream connections
    /// that opt in via event_deltas; never appears in event history.
    ///
    /// `"type": "event_start"`
    #[wire("event_start")]
    EventStart(BetaManagedAgentsStartEvent),
    /// An incremental update to an event that is still being streamed. Deltas are best-effort and may
    /// stop early; when the buffered event with id \== event_id is produced it carries the complete
    /// content. A model request that ends early (an error or interrupt) produces no buffered event —
    /// its terminal span.model_request_end closes the preview. Only sent on stream connections that
    /// opt in via event_deltas; never appears in event history.
    ///
    /// `"type": "event_delta"`
    #[wire("event_delta")]
    EventDelta(BetaManagedAgentsDeltaEvent),
    /// A mid-conversation system message event. Carries system-role content that is appended to the session
    /// as a `role: "system"` turn.
    ///
    /// `"type": "system.message"`
    #[doc(alias = "system.message")]
    #[wire("system.message")]
    SystemMessage(BetaManagedAgentsSystemMessageEvent),
    /// Periodic snapshot of the session's cumulative usage and tracked list cost.
    ///
    /// `"type": "session.usage"`
    #[doc(alias = "session.usage")]
    #[wire("session.usage")]
    SessionUsage(BetaManagedAgentsSessionUsageEvent),
    /// Event emitted when the agent asks to read one file of a skill from an MCP server.
    ///
    /// `"type": "agent.mcp_skill_read"`
    #[doc(alias = "agent.mcp_skill_read")]
    #[wire("agent.mcp_skill_read")]
    AgentMcpSkillRead(BetaManagedAgentsAgentMcpSkillReadEvent),
    /// Event representing the result of reading one file of a skill from an MCP server.
    ///
    /// `"type": "agent.mcp_skill_read_result"`
    #[doc(alias = "agent.mcp_skill_read_result")]
    #[wire("agent.mcp_skill_read_result")]
    AgentMcpSkillReadResult(BetaManagedAgentsAgentMcpSkillReadResultEvent),
    /// An event that approves or denies the agent's pending request to read a skill from an MCP server.
    ///
    /// `"type": "user.mcp_skill_confirmation"`
    #[doc(alias = "user.mcp_skill_confirmation")]
    #[wire("user.mcp_skill_confirmation")]
    UserMcpSkillConfirmation(BetaManagedAgentsUserMcpSkillConfirmationEvent),
    /// A workflow run was created. A workflow run is background work that the session's agent starts.
    /// Emitted once per run, before the run's other `workflow_run.*` events.
    ///
    /// `"type": "workflow_run.created"`
    #[doc(alias = "workflow_run.created")]
    #[wire("workflow_run.created")]
    WorkflowRunCreated(BetaManagedAgentsWorkflowRunCreatedEvent),
    /// A workflow run ended. Emitted once per run, as the last of the run's `workflow_run.*` events.
    ///
    /// `"type": "workflow_run.status_ended"`
    #[doc(alias = "workflow_run.status_ended")]
    #[wire("workflow_run.status_ended")]
    WorkflowRunStatusEnded(BetaManagedAgentsWorkflowRunStatusEndedEvent),
    /// A workflow run's plan entered a phase.
    ///
    /// `"type": "workflow_run.phase_started"`
    #[doc(alias = "workflow_run.phase_started")]
    #[wire("workflow_run.phase_started")]
    WorkflowRunPhaseStarted(BetaManagedAgentsWorkflowRunPhaseStartedEvent),
    /// A workflow run's plan left a phase, or the run's end closed it. Emitted once for every `workflow_run.phase_started`
    /// event, before the run's `workflow_run.status_ended` event. The event does not say whether the
    /// plan finished the phase's work, or why it left.
    ///
    /// `"type": "workflow_run.phase_ended"`
    #[doc(alias = "workflow_run.phase_ended")]
    #[wire("workflow_run.phase_ended")]
    WorkflowRunPhaseEnded(BetaManagedAgentsWorkflowRunPhaseEndedEvent),
    /// A workflow run is running. Emitted when the run starts to execute, and each time it resumes after
    /// being idle. A run that starts idle emits `workflow_run.status_idle` first.
    ///
    /// `"type": "workflow_run.status_running"`
    #[doc(alias = "workflow_run.status_running")]
    #[wire("workflow_run.status_running")]
    WorkflowRunStatusRunning(BetaManagedAgentsWorkflowRunStatusRunningEvent),
    /// A workflow run is idle. Emitted each time the run goes idle, whatever the cause. If the run ends
    /// while idle, no `workflow_run.status_running` comes between this event and its `workflow_run.status_ended`.
    ///
    /// `"type": "workflow_run.status_idle"`
    #[doc(alias = "workflow_run.status_idle")]
    #[wire("workflow_run.status_idle")]
    WorkflowRunStatusIdle(BetaManagedAgentsWorkflowRunStatusIdleEvent),
    /// A workflow run met an error, or an error kept a run from being created. A run that ends with
    /// a `result.type` of `error` emits this event before its `workflow_run.status_ended`, with the
    /// same `error`.
    ///
    /// `"type": "workflow_run.error"`
    #[doc(alias = "workflow_run.error")]
    #[wire("workflow_run.error")]
    WorkflowRunError(BetaManagedAgentsWorkflowRunErrorEvent),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsStreamSessionThreadEvents {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::UserMessage(_) => "user.message",
            Self::UserInterrupt(_) => "user.interrupt",
            Self::UserToolConfirmation(_) => "user.tool_confirmation",
            Self::UserCustomToolResult(_) => "user.custom_tool_result",
            Self::AgentCustomToolUse(_) => "agent.custom_tool_use",
            Self::AgentMessage(_) => "agent.message",
            Self::AgentThinking(_) => "agent.thinking",
            Self::AgentMcpToolUse(_) => "agent.mcp_tool_use",
            Self::AgentMcpToolResult(_) => "agent.mcp_tool_result",
            Self::AgentToolUse(_) => "agent.tool_use",
            Self::AgentToolResult(_) => "agent.tool_result",
            Self::AgentThreadMessageReceived(_) => "agent.thread_message_received",
            Self::AgentThreadMessageSent(_) => "agent.thread_message_sent",
            Self::AgentThreadContextCompacted(_) => "agent.thread_context_compacted",
            Self::SessionError(_) => "session.error",
            Self::SessionStatusRescheduled(_) => "session.status_rescheduled",
            Self::SessionStatusRunning(_) => "session.status_running",
            Self::SessionStatusIdle(_) => "session.status_idle",
            Self::SessionStatusTerminated(_) => "session.status_terminated",
            Self::SessionThreadCreated(_) => "session.thread_created",
            Self::SpanOutcomeEvaluationStart(_) => "span.outcome_evaluation_start",
            Self::SpanOutcomeEvaluationEnd(_) => "span.outcome_evaluation_end",
            Self::SpanModelRequestStart(_) => "span.model_request_start",
            Self::SpanModelRequestEnd(_) => "span.model_request_end",
            Self::SpanOutcomeEvaluationOngoing(_) => "span.outcome_evaluation_ongoing",
            Self::UserDefineOutcome(_) => "user.define_outcome",
            Self::SessionDeleted(_) => "session.deleted",
            Self::SessionThreadStatusRunning(_) => "session.thread_status_running",
            Self::SessionThreadStatusIdle(_) => "session.thread_status_idle",
            Self::SessionThreadStatusTerminated(_) => "session.thread_status_terminated",
            Self::UserToolResult(_) => "user.tool_result",
            Self::SessionThreadStatusRescheduled(_) => "session.thread_status_rescheduled",
            Self::SessionUpdated(_) => "session.updated",
            Self::EventStart(_) => "event_start",
            Self::EventDelta(_) => "event_delta",
            Self::SystemMessage(_) => "system.message",
            Self::SessionUsage(_) => "session.usage",
            Self::AgentMcpSkillRead(_) => "agent.mcp_skill_read",
            Self::AgentMcpSkillReadResult(_) => "agent.mcp_skill_read_result",
            Self::UserMcpSkillConfirmation(_) => "user.mcp_skill_confirmation",
            Self::WorkflowRunCreated(_) => "workflow_run.created",
            Self::WorkflowRunStatusEnded(_) => "workflow_run.status_ended",
            Self::WorkflowRunPhaseStarted(_) => "workflow_run.phase_started",
            Self::WorkflowRunPhaseEnded(_) => "workflow_run.phase_ended",
            Self::WorkflowRunStatusRunning(_) => "workflow_run.status_running",
            Self::WorkflowRunStatusIdle(_) => "workflow_run.status_idle",
            Self::WorkflowRunError(_) => "workflow_run.error",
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
            Self::UserMessage(value) => Some(value.id.as_str()),
            Self::UserInterrupt(value) => Some(value.id.as_str()),
            Self::UserToolConfirmation(value) => Some(value.id.as_str()),
            Self::UserCustomToolResult(value) => Some(value.id.as_str()),
            Self::AgentCustomToolUse(value) => Some(value.id.as_str()),
            Self::AgentMessage(value) => Some(value.id.as_str()),
            Self::AgentThinking(value) => Some(value.id.as_str()),
            Self::AgentMcpToolUse(value) => Some(value.id.as_str()),
            Self::AgentMcpToolResult(value) => Some(value.id.as_str()),
            Self::AgentToolUse(value) => Some(value.id.as_str()),
            Self::AgentToolResult(value) => Some(value.id.as_str()),
            Self::AgentThreadMessageReceived(value) => Some(value.id.as_str()),
            Self::AgentThreadMessageSent(value) => Some(value.id.as_str()),
            Self::AgentThreadContextCompacted(value) => Some(value.id.as_str()),
            Self::SessionError(value) => Some(value.id.as_str()),
            Self::SessionStatusRescheduled(value) => Some(value.id.as_str()),
            Self::SessionStatusRunning(value) => Some(value.id.as_str()),
            Self::SessionStatusIdle(value) => Some(value.id.as_str()),
            Self::SessionStatusTerminated(value) => Some(value.id.as_str()),
            Self::SessionThreadCreated(value) => Some(value.id.as_str()),
            Self::SpanOutcomeEvaluationStart(value) => Some(value.id.as_str()),
            Self::SpanOutcomeEvaluationEnd(value) => Some(value.id.as_str()),
            Self::SpanModelRequestStart(value) => Some(value.id.as_str()),
            Self::SpanModelRequestEnd(value) => Some(value.id.as_str()),
            Self::SpanOutcomeEvaluationOngoing(value) => Some(value.id.as_str()),
            Self::UserDefineOutcome(value) => Some(value.id.as_str()),
            Self::SessionDeleted(value) => Some(value.id.as_str()),
            Self::SessionThreadStatusRunning(value) => Some(value.id.as_str()),
            Self::SessionThreadStatusIdle(value) => Some(value.id.as_str()),
            Self::SessionThreadStatusTerminated(value) => Some(value.id.as_str()),
            Self::UserToolResult(value) => Some(value.id.as_str()),
            Self::SessionThreadStatusRescheduled(value) => Some(value.id.as_str()),
            Self::SessionUpdated(value) => Some(value.id.as_str()),
            Self::SystemMessage(value) => Some(value.id.as_str()),
            Self::SessionUsage(value) => Some(value.id.as_str()),
            Self::AgentMcpSkillRead(value) => Some(value.id.as_str()),
            Self::AgentMcpSkillReadResult(value) => Some(value.id.as_str()),
            Self::UserMcpSkillConfirmation(value) => Some(value.id.as_str()),
            Self::WorkflowRunCreated(value) => Some(value.id.as_str()),
            Self::WorkflowRunStatusEnded(value) => Some(value.id.as_str()),
            Self::WorkflowRunPhaseStarted(value) => Some(value.id.as_str()),
            Self::WorkflowRunPhaseEnded(value) => Some(value.id.as_str()),
            Self::WorkflowRunStatusRunning(value) => Some(value.id.as_str()),
            Self::WorkflowRunStatusIdle(value) => Some(value.id.as_str()),
            Self::WorkflowRunError(value) => Some(value.id.as_str()),
            Self::Unknown(value) => value.as_json()["id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `processed_at` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn processed_at(&self) -> Option<Timestamp> {
        match self {
            Self::UserMessage(value) => value.processed_at,
            Self::UserInterrupt(value) => value.processed_at,
            Self::UserToolConfirmation(value) => value.processed_at,
            Self::UserCustomToolResult(value) => value.processed_at,
            Self::AgentCustomToolUse(value) => value.processed_at,
            Self::AgentMessage(value) => value.processed_at,
            Self::AgentThinking(value) => value.processed_at,
            Self::AgentMcpToolUse(value) => value.processed_at,
            Self::AgentMcpToolResult(value) => value.processed_at,
            Self::AgentToolUse(value) => value.processed_at,
            Self::AgentToolResult(value) => value.processed_at,
            Self::AgentThreadMessageReceived(value) => value.processed_at,
            Self::AgentThreadMessageSent(value) => value.processed_at,
            Self::AgentThreadContextCompacted(value) => value.processed_at,
            Self::SessionError(value) => value.processed_at,
            Self::SessionStatusRescheduled(value) => value.processed_at,
            Self::SessionStatusRunning(value) => value.processed_at,
            Self::SessionStatusIdle(value) => value.processed_at,
            Self::SessionStatusTerminated(value) => value.processed_at,
            Self::SessionThreadCreated(value) => value.processed_at,
            Self::SpanOutcomeEvaluationStart(value) => value.processed_at,
            Self::SpanOutcomeEvaluationEnd(value) => value.processed_at,
            Self::SpanModelRequestStart(value) => value.processed_at,
            Self::SpanModelRequestEnd(value) => value.processed_at,
            Self::SpanOutcomeEvaluationOngoing(value) => value.processed_at,
            Self::UserDefineOutcome(value) => value.processed_at,
            Self::SessionDeleted(value) => value.processed_at,
            Self::SessionThreadStatusRunning(value) => value.processed_at,
            Self::SessionThreadStatusIdle(value) => value.processed_at,
            Self::SessionThreadStatusTerminated(value) => value.processed_at,
            Self::UserToolResult(value) => value.processed_at,
            Self::SessionThreadStatusRescheduled(value) => value.processed_at,
            Self::SessionUpdated(value) => value.processed_at,
            Self::SystemMessage(value) => value.processed_at,
            Self::SessionUsage(value) => value.processed_at,
            Self::AgentMcpSkillRead(value) => value.processed_at,
            Self::AgentMcpSkillReadResult(value) => value.processed_at,
            Self::UserMcpSkillConfirmation(value) => value.processed_at,
            Self::WorkflowRunCreated(value) => value.processed_at,
            Self::WorkflowRunStatusEnded(value) => value.processed_at,
            Self::WorkflowRunPhaseStarted(value) => value.processed_at,
            Self::WorkflowRunPhaseEnded(value) => value.processed_at,
            Self::WorkflowRunStatusRunning(value) => value.processed_at,
            Self::WorkflowRunStatusIdle(value) => value.processed_at,
            Self::WorkflowRunError(value) => value.processed_at,
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["processed_at"]),
            _ => None,
        }
    }

    /// Returns the variant's `session_thread_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn session_thread_id(&self) -> Option<&str> {
        match self {
            Self::UserInterrupt(value) => value.session_thread_id.as_deref(),
            Self::UserToolConfirmation(value) => value.session_thread_id.as_deref(),
            Self::UserCustomToolResult(value) => value.session_thread_id.as_deref(),
            Self::AgentCustomToolUse(value) => value.session_thread_id.as_deref(),
            Self::AgentMcpToolUse(value) => value.session_thread_id.as_deref(),
            Self::AgentToolUse(value) => value.session_thread_id.as_deref(),
            Self::SessionThreadCreated(value) => Some(value.session_thread_id.as_str()),
            Self::SessionThreadStatusRunning(value) => Some(value.session_thread_id.as_str()),
            Self::SessionThreadStatusIdle(value) => Some(value.session_thread_id.as_str()),
            Self::SessionThreadStatusTerminated(value) => Some(value.session_thread_id.as_str()),
            Self::UserToolResult(value) => value.session_thread_id.as_deref(),
            Self::SessionThreadStatusRescheduled(value) => Some(value.session_thread_id.as_str()),
            Self::AgentMcpSkillRead(value) => value.session_thread_id.as_deref(),
            Self::UserMcpSkillConfirmation(value) => value.session_thread_id.as_deref(),
            Self::Unknown(value) => value.as_json()["session_thread_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `tool_use_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn tool_use_id(&self) -> Option<&str> {
        match self {
            Self::UserToolConfirmation(value) => Some(value.tool_use_id.as_str()),
            Self::AgentToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::UserToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::Unknown(value) => value.as_json()["tool_use_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `is_error` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn is_error(&self) -> Option<bool> {
        match self {
            Self::UserCustomToolResult(value) => value.is_error,
            Self::AgentMcpToolResult(value) => value.is_error,
            Self::AgentToolResult(value) => value.is_error,
            Self::SpanModelRequestEnd(value) => value.is_error,
            Self::UserToolResult(value) => value.is_error,
            Self::AgentMcpSkillReadResult(value) => Some(value.is_error),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["is_error"]),
            _ => None,
        }
    }

    /// Returns the variant's `input` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn input(&self) -> Option<&Value> {
        match self {
            Self::AgentCustomToolUse(value) => Some(&value.input),
            Self::AgentMcpToolUse(value) => Some(&value.input),
            Self::AgentToolUse(value) => Some(&value.input),
            Self::Unknown(value) => value.as_json().get("input"),
            _ => None,
        }
    }

    /// Returns the variant's `name` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn name(&self) -> Option<&str> {
        match self {
            Self::AgentCustomToolUse(value) => Some(value.name.as_str()),
            Self::AgentMcpToolUse(value) => Some(value.name.as_str()),
            Self::AgentToolUse(value) => Some(value.name.as_str()),
            Self::WorkflowRunCreated(value) => Some(value.name.as_str()),
            Self::Unknown(value) => value.as_json()["name"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `evaluated_permission` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn evaluated_permission(
        &self,
    ) -> Option<Cow<'_, BetaManagedAgentsAgentEvaluatedPermission>> {
        match self {
            Self::AgentCustomToolUse(value) => {
                value.evaluated_permission.as_ref().map(Cow::Borrowed)
            }
            Self::AgentMcpToolUse(value) => value.evaluated_permission.as_ref().map(Cow::Borrowed),
            Self::AgentToolUse(value) => value.evaluated_permission.as_ref().map(Cow::Borrowed),
            Self::AgentMcpSkillRead(value) => Some(Cow::Borrowed(&value.evaluated_permission)),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["evaluated_permission"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `evaluation` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn evaluation(&self) -> Option<Cow<'_, BetaManagedAgentsAgentToolEvaluation>> {
        match self {
            Self::AgentCustomToolUse(value) => value.evaluation.as_ref().map(Cow::Borrowed),
            Self::AgentMcpToolUse(value) => value.evaluation.as_ref().map(Cow::Borrowed),
            Self::AgentToolUse(value) => value.evaluation.as_ref().map(Cow::Borrowed),
            Self::AgentMcpSkillRead(value) => value.evaluation.as_ref().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["evaluation"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `mcp_server_name` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn mcp_server_name(&self) -> Option<&str> {
        match self {
            Self::AgentMcpToolUse(value) => Some(value.mcp_server_name.as_str()),
            Self::AgentMcpSkillRead(value) => Some(value.mcp_server_name.as_str()),
            Self::Unknown(value) => value.as_json()["mcp_server_name"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `stop_details` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn stop_details(&self) -> Option<Cow<'_, BetaManagedAgentsSessionStopDetails>> {
        match self {
            Self::SessionStatusIdle(value) => value.stop_details.as_ref().map(Cow::Borrowed),
            Self::SessionThreadStatusIdle(value) => value.stop_details.as_ref().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["stop_details"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `agent_name` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn agent_name(&self) -> Option<&str> {
        match self {
            Self::SessionThreadCreated(value) => Some(value.agent_name.as_str()),
            Self::SessionThreadStatusRunning(value) => Some(value.agent_name.as_str()),
            Self::SessionThreadStatusIdle(value) => Some(value.agent_name.as_str()),
            Self::SessionThreadStatusTerminated(value) => Some(value.agent_name.as_str()),
            Self::SessionThreadStatusRescheduled(value) => Some(value.agent_name.as_str()),
            Self::Unknown(value) => value.as_json()["agent_name"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `workflow_run_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn workflow_run_id(&self) -> Option<&str> {
        match self {
            Self::SessionThreadCreated(value) => value.workflow_run_id.as_deref(),
            Self::WorkflowRunCreated(value) => Some(value.workflow_run_id.as_str()),
            Self::WorkflowRunStatusEnded(value) => Some(value.workflow_run_id.as_str()),
            Self::WorkflowRunPhaseStarted(value) => Some(value.workflow_run_id.as_str()),
            Self::WorkflowRunPhaseEnded(value) => Some(value.workflow_run_id.as_str()),
            Self::WorkflowRunStatusRunning(value) => Some(value.workflow_run_id.as_str()),
            Self::WorkflowRunStatusIdle(value) => Some(value.workflow_run_id.as_str()),
            Self::WorkflowRunError(value) => value.workflow_run_id.as_deref(),
            Self::Unknown(value) => value.as_json()["workflow_run_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `iteration` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn iteration(&self) -> Option<i32> {
        match self {
            Self::SpanOutcomeEvaluationStart(value) => Some(value.iteration),
            Self::SpanOutcomeEvaluationEnd(value) => Some(value.iteration),
            Self::SpanOutcomeEvaluationOngoing(value) => Some(value.iteration),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["iteration"]),
            _ => None,
        }
    }

    /// Returns the variant's `outcome_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn outcome_id(&self) -> Option<&str> {
        match self {
            Self::SpanOutcomeEvaluationStart(value) => Some(value.outcome_id.as_str()),
            Self::SpanOutcomeEvaluationEnd(value) => Some(value.outcome_id.as_str()),
            Self::SpanOutcomeEvaluationOngoing(value) => Some(value.outcome_id.as_str()),
            Self::UserDefineOutcome(value) => Some(value.outcome_id.as_str()),
            Self::Unknown(value) => value.as_json()["outcome_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `description` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn description(&self) -> Option<&str> {
        match self {
            Self::UserDefineOutcome(value) => Some(value.description.as_str()),
            Self::WorkflowRunCreated(value) => value.description.as_deref(),
            Self::Unknown(value) => value.as_json()["description"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `budget` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn budget(&self) -> Option<Cow<'_, BetaManagedAgentsBudget>> {
        match self {
            Self::SessionUpdated(value) => value.budget.as_ref().map(Cow::Borrowed),
            Self::SessionUsage(value) => value.budget.as_ref().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["budget"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `mcp_skill_read_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn mcp_skill_read_id(&self) -> Option<&str> {
        match self {
            Self::AgentMcpSkillReadResult(value) => Some(value.mcp_skill_read_id.as_str()),
            Self::UserMcpSkillConfirmation(value) => Some(value.mcp_skill_read_id.as_str()),
            Self::Unknown(value) => value.as_json()["mcp_skill_read_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `workflow_run_phase_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn workflow_run_phase_id(&self) -> Option<&str> {
        match self {
            Self::WorkflowRunPhaseStarted(value) => Some(value.workflow_run_phase_id.as_str()),
            Self::WorkflowRunPhaseEnded(value) => Some(value.workflow_run_phase_id.as_str()),
            Self::Unknown(value) => value.as_json()["workflow_run_phase_id"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaManagedAgentsUserMessageEvent> for BetaManagedAgentsStreamSessionThreadEvents {
    #[inline]
    fn from(value: BetaManagedAgentsUserMessageEvent) -> Self {
        Self::UserMessage(value)
    }
}

impl From<BetaManagedAgentsUserInterruptEvent> for BetaManagedAgentsStreamSessionThreadEvents {
    #[inline]
    fn from(value: BetaManagedAgentsUserInterruptEvent) -> Self {
        Self::UserInterrupt(value)
    }
}

impl From<BetaManagedAgentsUserToolConfirmationEvent>
    for BetaManagedAgentsStreamSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsUserToolConfirmationEvent) -> Self {
        Self::UserToolConfirmation(value)
    }
}

impl From<BetaManagedAgentsUserCustomToolResultEvent>
    for BetaManagedAgentsStreamSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsUserCustomToolResultEvent) -> Self {
        Self::UserCustomToolResult(value)
    }
}

impl From<BetaManagedAgentsAgentCustomToolUseEvent> for BetaManagedAgentsStreamSessionThreadEvents {
    #[inline]
    fn from(value: BetaManagedAgentsAgentCustomToolUseEvent) -> Self {
        Self::AgentCustomToolUse(value)
    }
}

impl From<BetaManagedAgentsAgentMessageEvent> for BetaManagedAgentsStreamSessionThreadEvents {
    #[inline]
    fn from(value: BetaManagedAgentsAgentMessageEvent) -> Self {
        Self::AgentMessage(value)
    }
}

impl From<BetaManagedAgentsAgentThinkingEvent> for BetaManagedAgentsStreamSessionThreadEvents {
    #[inline]
    fn from(value: BetaManagedAgentsAgentThinkingEvent) -> Self {
        Self::AgentThinking(value)
    }
}

impl From<BetaManagedAgentsAgentMcpToolUseEvent> for BetaManagedAgentsStreamSessionThreadEvents {
    #[inline]
    fn from(value: BetaManagedAgentsAgentMcpToolUseEvent) -> Self {
        Self::AgentMcpToolUse(value)
    }
}

impl From<BetaManagedAgentsAgentMcpToolResultEvent> for BetaManagedAgentsStreamSessionThreadEvents {
    #[inline]
    fn from(value: BetaManagedAgentsAgentMcpToolResultEvent) -> Self {
        Self::AgentMcpToolResult(value)
    }
}

impl From<BetaManagedAgentsAgentToolUseEvent> for BetaManagedAgentsStreamSessionThreadEvents {
    #[inline]
    fn from(value: BetaManagedAgentsAgentToolUseEvent) -> Self {
        Self::AgentToolUse(value)
    }
}

impl From<BetaManagedAgentsAgentToolResultEvent> for BetaManagedAgentsStreamSessionThreadEvents {
    #[inline]
    fn from(value: BetaManagedAgentsAgentToolResultEvent) -> Self {
        Self::AgentToolResult(value)
    }
}

impl From<BetaManagedAgentsAgentThreadMessageReceivedEvent>
    for BetaManagedAgentsStreamSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsAgentThreadMessageReceivedEvent) -> Self {
        Self::AgentThreadMessageReceived(value)
    }
}

impl From<BetaManagedAgentsAgentThreadMessageSentEvent>
    for BetaManagedAgentsStreamSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsAgentThreadMessageSentEvent) -> Self {
        Self::AgentThreadMessageSent(value)
    }
}

impl From<BetaManagedAgentsAgentThreadContextCompactedEvent>
    for BetaManagedAgentsStreamSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsAgentThreadContextCompactedEvent) -> Self {
        Self::AgentThreadContextCompacted(value)
    }
}

impl From<BetaManagedAgentsSessionErrorEvent> for BetaManagedAgentsStreamSessionThreadEvents {
    #[inline]
    fn from(value: BetaManagedAgentsSessionErrorEvent) -> Self {
        Self::SessionError(value)
    }
}

impl From<BetaManagedAgentsSessionStatusRescheduledEvent>
    for BetaManagedAgentsStreamSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionStatusRescheduledEvent) -> Self {
        Self::SessionStatusRescheduled(value)
    }
}

impl From<BetaManagedAgentsSessionStatusRunningEvent>
    for BetaManagedAgentsStreamSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionStatusRunningEvent) -> Self {
        Self::SessionStatusRunning(value)
    }
}

impl From<BetaManagedAgentsSessionStatusIdleEvent> for BetaManagedAgentsStreamSessionThreadEvents {
    #[inline]
    fn from(value: BetaManagedAgentsSessionStatusIdleEvent) -> Self {
        Self::SessionStatusIdle(value)
    }
}

impl From<BetaManagedAgentsSessionStatusTerminatedEvent>
    for BetaManagedAgentsStreamSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionStatusTerminatedEvent) -> Self {
        Self::SessionStatusTerminated(value)
    }
}

impl From<BetaManagedAgentsSessionThreadCreatedEvent>
    for BetaManagedAgentsStreamSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadCreatedEvent) -> Self {
        Self::SessionThreadCreated(value)
    }
}

impl From<BetaManagedAgentsSpanOutcomeEvaluationStartEvent>
    for BetaManagedAgentsStreamSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSpanOutcomeEvaluationStartEvent) -> Self {
        Self::SpanOutcomeEvaluationStart(value)
    }
}

impl From<BetaManagedAgentsSpanOutcomeEvaluationEndEvent>
    for BetaManagedAgentsStreamSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSpanOutcomeEvaluationEndEvent) -> Self {
        Self::SpanOutcomeEvaluationEnd(value)
    }
}

impl From<BetaManagedAgentsSpanModelRequestStartEvent>
    for BetaManagedAgentsStreamSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSpanModelRequestStartEvent) -> Self {
        Self::SpanModelRequestStart(value)
    }
}

impl From<BetaManagedAgentsSpanModelRequestEndEvent>
    for BetaManagedAgentsStreamSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSpanModelRequestEndEvent) -> Self {
        Self::SpanModelRequestEnd(value)
    }
}

impl From<BetaManagedAgentsSpanOutcomeEvaluationOngoingEvent>
    for BetaManagedAgentsStreamSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSpanOutcomeEvaluationOngoingEvent) -> Self {
        Self::SpanOutcomeEvaluationOngoing(value)
    }
}

impl From<BetaManagedAgentsUserDefineOutcomeEvent> for BetaManagedAgentsStreamSessionThreadEvents {
    #[inline]
    fn from(value: BetaManagedAgentsUserDefineOutcomeEvent) -> Self {
        Self::UserDefineOutcome(value)
    }
}

impl From<BetaManagedAgentsSessionDeletedEvent> for BetaManagedAgentsStreamSessionThreadEvents {
    #[inline]
    fn from(value: BetaManagedAgentsSessionDeletedEvent) -> Self {
        Self::SessionDeleted(value)
    }
}

impl From<BetaManagedAgentsSessionThreadStatusRunningEvent>
    for BetaManagedAgentsStreamSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadStatusRunningEvent) -> Self {
        Self::SessionThreadStatusRunning(value)
    }
}

impl From<BetaManagedAgentsSessionThreadStatusIdleEvent>
    for BetaManagedAgentsStreamSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadStatusIdleEvent) -> Self {
        Self::SessionThreadStatusIdle(value)
    }
}

impl From<BetaManagedAgentsSessionThreadStatusTerminatedEvent>
    for BetaManagedAgentsStreamSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadStatusTerminatedEvent) -> Self {
        Self::SessionThreadStatusTerminated(value)
    }
}

impl From<BetaManagedAgentsUserToolResultEvent> for BetaManagedAgentsStreamSessionThreadEvents {
    #[inline]
    fn from(value: BetaManagedAgentsUserToolResultEvent) -> Self {
        Self::UserToolResult(value)
    }
}

impl From<BetaManagedAgentsSessionThreadStatusRescheduledEvent>
    for BetaManagedAgentsStreamSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadStatusRescheduledEvent) -> Self {
        Self::SessionThreadStatusRescheduled(value)
    }
}

impl From<BetaManagedAgentsSessionUpdatedEvent> for BetaManagedAgentsStreamSessionThreadEvents {
    #[inline]
    fn from(value: BetaManagedAgentsSessionUpdatedEvent) -> Self {
        Self::SessionUpdated(value)
    }
}

impl From<BetaManagedAgentsStartEvent> for BetaManagedAgentsStreamSessionThreadEvents {
    #[inline]
    fn from(value: BetaManagedAgentsStartEvent) -> Self {
        Self::EventStart(value)
    }
}

impl From<BetaManagedAgentsDeltaEvent> for BetaManagedAgentsStreamSessionThreadEvents {
    #[inline]
    fn from(value: BetaManagedAgentsDeltaEvent) -> Self {
        Self::EventDelta(value)
    }
}

impl From<BetaManagedAgentsSystemMessageEvent> for BetaManagedAgentsStreamSessionThreadEvents {
    #[inline]
    fn from(value: BetaManagedAgentsSystemMessageEvent) -> Self {
        Self::SystemMessage(value)
    }
}

impl From<BetaManagedAgentsSessionUsageEvent> for BetaManagedAgentsStreamSessionThreadEvents {
    #[inline]
    fn from(value: BetaManagedAgentsSessionUsageEvent) -> Self {
        Self::SessionUsage(value)
    }
}

impl From<BetaManagedAgentsAgentMcpSkillReadEvent> for BetaManagedAgentsStreamSessionThreadEvents {
    #[inline]
    fn from(value: BetaManagedAgentsAgentMcpSkillReadEvent) -> Self {
        Self::AgentMcpSkillRead(value)
    }
}

impl From<BetaManagedAgentsAgentMcpSkillReadResultEvent>
    for BetaManagedAgentsStreamSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsAgentMcpSkillReadResultEvent) -> Self {
        Self::AgentMcpSkillReadResult(value)
    }
}

impl From<BetaManagedAgentsUserMcpSkillConfirmationEvent>
    for BetaManagedAgentsStreamSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsUserMcpSkillConfirmationEvent) -> Self {
        Self::UserMcpSkillConfirmation(value)
    }
}

impl From<BetaManagedAgentsWorkflowRunCreatedEvent> for BetaManagedAgentsStreamSessionThreadEvents {
    #[inline]
    fn from(value: BetaManagedAgentsWorkflowRunCreatedEvent) -> Self {
        Self::WorkflowRunCreated(value)
    }
}

impl From<BetaManagedAgentsWorkflowRunStatusEndedEvent>
    for BetaManagedAgentsStreamSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsWorkflowRunStatusEndedEvent) -> Self {
        Self::WorkflowRunStatusEnded(value)
    }
}

impl From<BetaManagedAgentsWorkflowRunPhaseStartedEvent>
    for BetaManagedAgentsStreamSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsWorkflowRunPhaseStartedEvent) -> Self {
        Self::WorkflowRunPhaseStarted(value)
    }
}

impl From<BetaManagedAgentsWorkflowRunPhaseEndedEvent>
    for BetaManagedAgentsStreamSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsWorkflowRunPhaseEndedEvent) -> Self {
        Self::WorkflowRunPhaseEnded(value)
    }
}

impl From<BetaManagedAgentsWorkflowRunStatusRunningEvent>
    for BetaManagedAgentsStreamSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsWorkflowRunStatusRunningEvent) -> Self {
        Self::WorkflowRunStatusRunning(value)
    }
}

impl From<BetaManagedAgentsWorkflowRunStatusIdleEvent>
    for BetaManagedAgentsStreamSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsWorkflowRunStatusIdleEvent) -> Self {
        Self::WorkflowRunStatusIdle(value)
    }
}

impl From<BetaManagedAgentsWorkflowRunErrorEvent> for BetaManagedAgentsStreamSessionThreadEvents {
    #[inline]
    fn from(value: BetaManagedAgentsWorkflowRunErrorEvent) -> Self {
        Self::WorkflowRunError(value)
    }
}

/// Converts into the matching variant. If there is none, the value becomes `Unknown`, which serializes
/// to the same JSON as the original.
impl From<BetaManagedAgentsInputEvent> for BetaManagedAgentsStreamSessionThreadEvents {
    #[inline]
    fn from(value: BetaManagedAgentsInputEvent) -> Self {
        match value {
            BetaManagedAgentsInputEvent::UserMessage(value) => Self::UserMessage(value),
            BetaManagedAgentsInputEvent::UserInterrupt(value) => Self::UserInterrupt(value),
            BetaManagedAgentsInputEvent::UserToolConfirmation(value) => {
                Self::UserToolConfirmation(value)
            }
            BetaManagedAgentsInputEvent::UserCustomToolResult(value) => {
                Self::UserCustomToolResult(value)
            }
            BetaManagedAgentsInputEvent::UserDefineOutcome(value) => Self::UserDefineOutcome(value),
            BetaManagedAgentsInputEvent::UserToolResult(value) => Self::UserToolResult(value),
            BetaManagedAgentsInputEvent::SystemMessage(value) => Self::SystemMessage(value),
            BetaManagedAgentsInputEvent::UserMcpSkillConfirmation(value) => {
                Self::UserMcpSkillConfirmation(value)
            }
            BetaManagedAgentsInputEvent::Unknown(value) => {
                crate::wire::from_value(value.as_json().clone())
            }
        }
    }
}

/// Converts into the matching variant. If there is none, the value becomes `Unknown`, which serializes
/// to the same JSON as the original.
impl From<BetaManagedAgentsSessionEvent> for BetaManagedAgentsStreamSessionThreadEvents {
    #[inline]
    fn from(value: BetaManagedAgentsSessionEvent) -> Self {
        match value {
            BetaManagedAgentsSessionEvent::UserMessage(value) => Self::UserMessage(value),
            BetaManagedAgentsSessionEvent::UserInterrupt(value) => Self::UserInterrupt(value),
            BetaManagedAgentsSessionEvent::UserToolConfirmation(value) => {
                Self::UserToolConfirmation(value)
            }
            BetaManagedAgentsSessionEvent::UserCustomToolResult(value) => {
                Self::UserCustomToolResult(value)
            }
            BetaManagedAgentsSessionEvent::AgentCustomToolUse(value) => {
                Self::AgentCustomToolUse(value)
            }
            BetaManagedAgentsSessionEvent::AgentMessage(value) => Self::AgentMessage(value),
            BetaManagedAgentsSessionEvent::AgentThinking(value) => Self::AgentThinking(value),
            BetaManagedAgentsSessionEvent::AgentMcpToolUse(value) => Self::AgentMcpToolUse(value),
            BetaManagedAgentsSessionEvent::AgentMcpToolResult(value) => {
                Self::AgentMcpToolResult(value)
            }
            BetaManagedAgentsSessionEvent::AgentToolUse(value) => Self::AgentToolUse(value),
            BetaManagedAgentsSessionEvent::AgentToolResult(value) => Self::AgentToolResult(value),
            BetaManagedAgentsSessionEvent::AgentThreadMessageReceived(value) => {
                Self::AgentThreadMessageReceived(value)
            }
            BetaManagedAgentsSessionEvent::AgentThreadMessageSent(value) => {
                Self::AgentThreadMessageSent(value)
            }
            BetaManagedAgentsSessionEvent::AgentThreadContextCompacted(value) => {
                Self::AgentThreadContextCompacted(value)
            }
            BetaManagedAgentsSessionEvent::SessionError(value) => Self::SessionError(value),
            BetaManagedAgentsSessionEvent::SessionStatusRescheduled(value) => {
                Self::SessionStatusRescheduled(value)
            }
            BetaManagedAgentsSessionEvent::SessionStatusRunning(value) => {
                Self::SessionStatusRunning(value)
            }
            BetaManagedAgentsSessionEvent::SessionStatusIdle(value) => {
                Self::SessionStatusIdle(value)
            }
            BetaManagedAgentsSessionEvent::SessionStatusTerminated(value) => {
                Self::SessionStatusTerminated(value)
            }
            BetaManagedAgentsSessionEvent::SessionThreadCreated(value) => {
                Self::SessionThreadCreated(value)
            }
            BetaManagedAgentsSessionEvent::SpanOutcomeEvaluationStart(value) => {
                Self::SpanOutcomeEvaluationStart(value)
            }
            BetaManagedAgentsSessionEvent::SpanOutcomeEvaluationEnd(value) => {
                Self::SpanOutcomeEvaluationEnd(value)
            }
            BetaManagedAgentsSessionEvent::SpanModelRequestStart(value) => {
                Self::SpanModelRequestStart(value)
            }
            BetaManagedAgentsSessionEvent::SpanModelRequestEnd(value) => {
                Self::SpanModelRequestEnd(value)
            }
            BetaManagedAgentsSessionEvent::SpanOutcomeEvaluationOngoing(value) => {
                Self::SpanOutcomeEvaluationOngoing(value)
            }
            BetaManagedAgentsSessionEvent::UserDefineOutcome(value) => {
                Self::UserDefineOutcome(value)
            }
            BetaManagedAgentsSessionEvent::SessionDeleted(value) => Self::SessionDeleted(value),
            BetaManagedAgentsSessionEvent::SessionThreadStatusRunning(value) => {
                Self::SessionThreadStatusRunning(value)
            }
            BetaManagedAgentsSessionEvent::SessionThreadStatusIdle(value) => {
                Self::SessionThreadStatusIdle(value)
            }
            BetaManagedAgentsSessionEvent::SessionThreadStatusTerminated(value) => {
                Self::SessionThreadStatusTerminated(value)
            }
            BetaManagedAgentsSessionEvent::UserToolResult(value) => Self::UserToolResult(value),
            BetaManagedAgentsSessionEvent::SessionThreadStatusRescheduled(value) => {
                Self::SessionThreadStatusRescheduled(value)
            }
            BetaManagedAgentsSessionEvent::SessionUpdated(value) => Self::SessionUpdated(value),
            BetaManagedAgentsSessionEvent::SystemMessage(value) => Self::SystemMessage(value),
            BetaManagedAgentsSessionEvent::SessionUsage(value) => Self::SessionUsage(value),
            BetaManagedAgentsSessionEvent::AgentMcpSkillRead(value) => {
                Self::AgentMcpSkillRead(value)
            }
            BetaManagedAgentsSessionEvent::AgentMcpSkillReadResult(value) => {
                Self::AgentMcpSkillReadResult(value)
            }
            BetaManagedAgentsSessionEvent::UserMcpSkillConfirmation(value) => {
                Self::UserMcpSkillConfirmation(value)
            }
            BetaManagedAgentsSessionEvent::WorkflowRunCreated(value) => {
                Self::WorkflowRunCreated(value)
            }
            BetaManagedAgentsSessionEvent::WorkflowRunStatusEnded(value) => {
                Self::WorkflowRunStatusEnded(value)
            }
            BetaManagedAgentsSessionEvent::WorkflowRunPhaseStarted(value) => {
                Self::WorkflowRunPhaseStarted(value)
            }
            BetaManagedAgentsSessionEvent::WorkflowRunPhaseEnded(value) => {
                Self::WorkflowRunPhaseEnded(value)
            }
            BetaManagedAgentsSessionEvent::WorkflowRunStatusRunning(value) => {
                Self::WorkflowRunStatusRunning(value)
            }
            BetaManagedAgentsSessionEvent::WorkflowRunStatusIdle(value) => {
                Self::WorkflowRunStatusIdle(value)
            }
            BetaManagedAgentsSessionEvent::WorkflowRunError(value) => Self::WorkflowRunError(value),
            BetaManagedAgentsSessionEvent::Unknown(value) => {
                crate::wire::from_value(value.as_json().clone())
            }
        }
    }
}

/// Converts into the matching variant. If there is none, the value becomes `Unknown`, which serializes
/// to the same JSON as the original.
impl From<BetaManagedAgentsStreamSessionEvents> for BetaManagedAgentsStreamSessionThreadEvents {
    #[inline]
    fn from(value: BetaManagedAgentsStreamSessionEvents) -> Self {
        match value {
            BetaManagedAgentsStreamSessionEvents::UserMessage(value) => Self::UserMessage(value),
            BetaManagedAgentsStreamSessionEvents::UserInterrupt(value) => {
                Self::UserInterrupt(value)
            }
            BetaManagedAgentsStreamSessionEvents::UserToolConfirmation(value) => {
                Self::UserToolConfirmation(value)
            }
            BetaManagedAgentsStreamSessionEvents::UserCustomToolResult(value) => {
                Self::UserCustomToolResult(value)
            }
            BetaManagedAgentsStreamSessionEvents::AgentCustomToolUse(value) => {
                Self::AgentCustomToolUse(value)
            }
            BetaManagedAgentsStreamSessionEvents::AgentMessage(value) => Self::AgentMessage(value),
            BetaManagedAgentsStreamSessionEvents::AgentThinking(value) => {
                Self::AgentThinking(value)
            }
            BetaManagedAgentsStreamSessionEvents::AgentMcpToolUse(value) => {
                Self::AgentMcpToolUse(value)
            }
            BetaManagedAgentsStreamSessionEvents::AgentMcpToolResult(value) => {
                Self::AgentMcpToolResult(value)
            }
            BetaManagedAgentsStreamSessionEvents::AgentToolUse(value) => Self::AgentToolUse(value),
            BetaManagedAgentsStreamSessionEvents::AgentToolResult(value) => {
                Self::AgentToolResult(value)
            }
            BetaManagedAgentsStreamSessionEvents::AgentThreadMessageReceived(value) => {
                Self::AgentThreadMessageReceived(value)
            }
            BetaManagedAgentsStreamSessionEvents::AgentThreadMessageSent(value) => {
                Self::AgentThreadMessageSent(value)
            }
            BetaManagedAgentsStreamSessionEvents::AgentThreadContextCompacted(value) => {
                Self::AgentThreadContextCompacted(value)
            }
            BetaManagedAgentsStreamSessionEvents::SessionError(value) => Self::SessionError(value),
            BetaManagedAgentsStreamSessionEvents::SessionStatusRescheduled(value) => {
                Self::SessionStatusRescheduled(value)
            }
            BetaManagedAgentsStreamSessionEvents::SessionStatusRunning(value) => {
                Self::SessionStatusRunning(value)
            }
            BetaManagedAgentsStreamSessionEvents::SessionStatusIdle(value) => {
                Self::SessionStatusIdle(value)
            }
            BetaManagedAgentsStreamSessionEvents::SessionStatusTerminated(value) => {
                Self::SessionStatusTerminated(value)
            }
            BetaManagedAgentsStreamSessionEvents::SessionThreadCreated(value) => {
                Self::SessionThreadCreated(value)
            }
            BetaManagedAgentsStreamSessionEvents::SpanOutcomeEvaluationStart(value) => {
                Self::SpanOutcomeEvaluationStart(value)
            }
            BetaManagedAgentsStreamSessionEvents::SpanOutcomeEvaluationEnd(value) => {
                Self::SpanOutcomeEvaluationEnd(value)
            }
            BetaManagedAgentsStreamSessionEvents::SpanModelRequestStart(value) => {
                Self::SpanModelRequestStart(value)
            }
            BetaManagedAgentsStreamSessionEvents::SpanModelRequestEnd(value) => {
                Self::SpanModelRequestEnd(value)
            }
            BetaManagedAgentsStreamSessionEvents::SpanOutcomeEvaluationOngoing(value) => {
                Self::SpanOutcomeEvaluationOngoing(value)
            }
            BetaManagedAgentsStreamSessionEvents::UserDefineOutcome(value) => {
                Self::UserDefineOutcome(value)
            }
            BetaManagedAgentsStreamSessionEvents::SessionDeleted(value) => {
                Self::SessionDeleted(value)
            }
            BetaManagedAgentsStreamSessionEvents::SessionThreadStatusRunning(value) => {
                Self::SessionThreadStatusRunning(value)
            }
            BetaManagedAgentsStreamSessionEvents::SessionThreadStatusIdle(value) => {
                Self::SessionThreadStatusIdle(value)
            }
            BetaManagedAgentsStreamSessionEvents::SessionThreadStatusTerminated(value) => {
                Self::SessionThreadStatusTerminated(value)
            }
            BetaManagedAgentsStreamSessionEvents::UserToolResult(value) => {
                Self::UserToolResult(value)
            }
            BetaManagedAgentsStreamSessionEvents::SessionThreadStatusRescheduled(value) => {
                Self::SessionThreadStatusRescheduled(value)
            }
            BetaManagedAgentsStreamSessionEvents::SessionUpdated(value) => {
                Self::SessionUpdated(value)
            }
            BetaManagedAgentsStreamSessionEvents::EventStart(value) => Self::EventStart(value),
            BetaManagedAgentsStreamSessionEvents::EventDelta(value) => Self::EventDelta(value),
            BetaManagedAgentsStreamSessionEvents::SystemMessage(value) => {
                Self::SystemMessage(value)
            }
            BetaManagedAgentsStreamSessionEvents::SessionUsage(value) => Self::SessionUsage(value),
            BetaManagedAgentsStreamSessionEvents::AgentMcpSkillRead(value) => {
                Self::AgentMcpSkillRead(value)
            }
            BetaManagedAgentsStreamSessionEvents::AgentMcpSkillReadResult(value) => {
                Self::AgentMcpSkillReadResult(value)
            }
            BetaManagedAgentsStreamSessionEvents::UserMcpSkillConfirmation(value) => {
                Self::UserMcpSkillConfirmation(value)
            }
            BetaManagedAgentsStreamSessionEvents::WorkflowRunCreated(value) => {
                Self::WorkflowRunCreated(value)
            }
            BetaManagedAgentsStreamSessionEvents::WorkflowRunStatusEnded(value) => {
                Self::WorkflowRunStatusEnded(value)
            }
            BetaManagedAgentsStreamSessionEvents::WorkflowRunPhaseStarted(value) => {
                Self::WorkflowRunPhaseStarted(value)
            }
            BetaManagedAgentsStreamSessionEvents::WorkflowRunPhaseEnded(value) => {
                Self::WorkflowRunPhaseEnded(value)
            }
            BetaManagedAgentsStreamSessionEvents::WorkflowRunStatusRunning(value) => {
                Self::WorkflowRunStatusRunning(value)
            }
            BetaManagedAgentsStreamSessionEvents::WorkflowRunStatusIdle(value) => {
                Self::WorkflowRunStatusIdle(value)
            }
            BetaManagedAgentsStreamSessionEvents::WorkflowRunError(value) => {
                Self::WorkflowRunError(value)
            }
            BetaManagedAgentsStreamSessionEvents::Unknown(value) => {
                crate::wire::from_value(value.as_json().clone())
            }
        }
    }
}

/// Parameters for [`Threads::retrieve`](crate::resources::beta::sessions::threads::Threads::retrieve).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ThreadRetrieveParams {
    /// The `session_id` field.
    pub session_id: String,
    /// The `thread_id` field.
    pub thread_id: String,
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

impl ThreadRetrieveParams {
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

/// A builder for [`ThreadRetrieveParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `session_id`
/// - `thread_id`
#[must_use]
pub struct ThreadRetrieveParamsBuilder<_S>(ThreadRetrieveParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum session_id {}

    #[derive(Debug)]
    pub enum thread_id {}

    impl ThreadRetrieveParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](ThreadRetrieveParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> ThreadRetrieveParamsBuilder<(Unset<session_id>, Unset<thread_id>)> {
            let blank = Self {
                session_id: Wire::empty(),
                thread_id: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
            };
            ThreadRetrieveParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> ThreadRetrieveParamsBuilder<(_S1, _S2)> {
    /// Sets [`session_id`](field@ThreadRetrieveParams::session_id).
    #[inline]
    pub fn session_id(
        mut self,
        value: impl Into<String>,
    ) -> ThreadRetrieveParamsBuilder<(Set, _S2)> {
        self.0.session_id = value.into();
        ThreadRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`thread_id`](field@ThreadRetrieveParams::thread_id).
    #[inline]
    pub fn thread_id(
        mut self,
        value: impl Into<String>,
    ) -> ThreadRetrieveParamsBuilder<(_S1, Set)> {
        self.0.thread_id = value.into();
        ThreadRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> ThreadRetrieveParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> ThreadRetrieveParamsBuilder<_S> {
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

    /// Appends to [`betas`](field@ThreadRetrieveParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for ThreadRetrieveParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for ThreadRetrieveParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("ThreadRetrieveParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Threads::list`](crate::resources::beta::sessions::threads::Threads::list).
///
/// `session_id` is the only required value, so the method also accepts it alone: `list("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ThreadListParams {
    /// The `session_id` field.
    pub session_id: String,
    /// Maximum results per page. Defaults to 1000\.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// Opaque pagination cursor from a previous response's `next_page`. Forward-only.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Return only threads that have one of these statuses.
    ///
    /// Repeat the parameter to give more than one status. Leave it out to return threads of every status.
    ///
    /// Sent as the `statuses[]` query parameter, once for each item.
    pub statuses: Option<Vec<BetaManagedAgentsSessionThreadStatus>>,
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

impl ThreadListParams {
    /// Creates the params from the required `session_id`.
    #[must_use]
    pub fn new(session_id: impl Into<String>) -> Self {
        Self {
            session_id: session_id.into(),
            limit: None,
            page: None,
            statuses: None,
            betas: None,
            workspace_id: None,
        }
    }

    /// Maximum results per page. Defaults to 1000\.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Opaque pagination cursor from a previous response's `next_page`. Forward-only.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Return only threads that have one of these statuses.
    ///
    /// See the [`statuses`](field@Self::statuses) field for details.
    #[must_use]
    pub fn statuses(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsSessionThreadStatus>>,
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
    pub fn add_status(mut self, value: impl Into<BetaManagedAgentsSessionThreadStatus>) -> Self {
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

impl IntoParams<ThreadListParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<ThreadListParams> {
        ThreadListParams::new(self)
    }
}

impl IntoParams<ThreadListParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<ThreadListParams> {
        ThreadListParams::new(self)
    }
}

impl IntoParams<ThreadListParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<ThreadListParams> {
        ThreadListParams::new(self)
    }
}

/// Parameters for [`Threads::archive`](crate::resources::beta::sessions::threads::Threads::archive).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ThreadArchiveParams {
    /// The `session_id` field.
    pub session_id: String,
    /// The `thread_id` field.
    pub thread_id: String,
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

impl ThreadArchiveParams {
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

/// A builder for [`ThreadArchiveParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `session_id`
/// - `thread_id`
#[must_use]
pub struct ThreadArchiveParamsBuilder<_S>(ThreadArchiveParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum session_id {}

    #[derive(Debug)]
    pub enum thread_id {}

    impl ThreadArchiveParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](ThreadArchiveParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> ThreadArchiveParamsBuilder<(Unset<session_id>, Unset<thread_id>)> {
            let blank = Self {
                session_id: Wire::empty(),
                thread_id: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
            };
            ThreadArchiveParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> ThreadArchiveParamsBuilder<(_S1, _S2)> {
    /// Sets [`session_id`](field@ThreadArchiveParams::session_id).
    #[inline]
    pub fn session_id(
        mut self,
        value: impl Into<String>,
    ) -> ThreadArchiveParamsBuilder<(Set, _S2)> {
        self.0.session_id = value.into();
        ThreadArchiveParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`thread_id`](field@ThreadArchiveParams::thread_id).
    #[inline]
    pub fn thread_id(mut self, value: impl Into<String>) -> ThreadArchiveParamsBuilder<(_S1, Set)> {
        self.0.thread_id = value.into();
        ThreadArchiveParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> ThreadArchiveParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> ThreadArchiveParamsBuilder<_S> {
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

    /// Appends to [`betas`](field@ThreadArchiveParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for ThreadArchiveParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for ThreadArchiveParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("ThreadArchiveParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl ThreadRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/sessions/{}/threads/{}",
            crate::dispatch::path_segment("session_id", &self.session_id)?,
            crate::dispatch::path_segment("thread_id", &self.thread_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.sessions.threads.retrieve",
                    "/v1/sessions/{session_id}/threads/{thread_id}",
                )
                .path_ids(&["anthropic.session.id", "anthropic.session.thread.id"])
            },
            http::Method::GET,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl ThreadListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/sessions/{}/threads",
            crate::dispatch::path_segment("session_id", &self.session_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.sessions.threads.list",
                    "/v1/sessions/{session_id}/threads",
                )
                .query(&["limit", "page", "statuses"])
                .path_ids(&["anthropic.session.id"])
            },
            http::Method::GET,
            path,
        )
        .query("limit", &self.limit)
        .query("page", &self.page)
        .query("statuses", &self.statuses)
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl ThreadArchiveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/sessions/{}/threads/{}/archive",
            crate::dispatch::path_segment("session_id", &self.session_id)?,
            crate::dispatch::path_segment("thread_id", &self.thread_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.sessions.threads.archive",
                    "/v1/sessions/{session_id}/threads/{thread_id}/archive",
                )
                .path_ids(&["anthropic.session.id", "anthropic.session.thread.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

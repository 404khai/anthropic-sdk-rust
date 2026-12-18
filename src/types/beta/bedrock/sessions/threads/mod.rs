// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{
    borrow::{Borrow, Cow},
    marker::PhantomData,
};

use serde_json::Value;
use wire_derive::{Object, Union};

use crate::{
    IntoParams, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{
        UnknownVariant,
        beta::{
            AnthropicBeta,
            bedrock::{
                agents::BetaManagedAgentsCallerIdentity,
                sessions::{
                    BetaManagedAgentsBedrockSessionThreadAgent,
                    BetaManagedAgentsBedrockSessionUpdatedEvent,
                    BetaManagedAgentsBedrockSystemMessageEvent,
                    events::{
                        BetaManagedAgentsBedrockAgentMcpElicitationEvent,
                        BetaManagedAgentsBedrockAgentMcpToolResultEvent,
                        BetaManagedAgentsBedrockAgentToolResultEvent,
                        BetaManagedAgentsBedrockInputEvent,
                        BetaManagedAgentsBedrockSessionErrorEvent,
                        BetaManagedAgentsBedrockSessionEvent,
                        BetaManagedAgentsBedrockUserCustomToolResultEvent,
                        BetaManagedAgentsBedrockUserDefineOutcomeEvent,
                        BetaManagedAgentsBedrockUserInterruptEvent,
                        BetaManagedAgentsBedrockUserMcpElicitationResponseEvent,
                        BetaManagedAgentsBedrockUserMessageEvent,
                        BetaManagedAgentsBedrockUserToolConfirmationEvent,
                        BetaManagedAgentsStreamBedrockSessionEvents,
                    },
                },
            },
            sessions::{
                BetaManagedAgentsBudget, BetaManagedAgentsDeltaEvent,
                BetaManagedAgentsSessionUsageEvent, BetaManagedAgentsStartEvent,
                BetaManagedAgentsUserToolResultEvent,
                events::{
                    BetaManagedAgentsAgentCustomToolUseEvent,
                    BetaManagedAgentsAgentEvaluatedPermission,
                    BetaManagedAgentsAgentMcpToolUseEvent, BetaManagedAgentsAgentMessageEvent,
                    BetaManagedAgentsAgentThinkingEvent,
                    BetaManagedAgentsAgentThreadContextCompactedEvent,
                    BetaManagedAgentsAgentThreadMessageReceivedEvent,
                    BetaManagedAgentsAgentThreadMessageSentEvent,
                    BetaManagedAgentsAgentToolEvaluation, BetaManagedAgentsAgentToolUseEvent,
                    BetaManagedAgentsSessionDeletedEvent, BetaManagedAgentsSessionStatusIdleEvent,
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
                },
                threads::{
                    BetaManagedAgentsSessionThreadStats, BetaManagedAgentsSessionThreadStatus,
                    BetaManagedAgentsSessionThreadUsage,
                },
            },
        },
    },
    wire::{Rest, Wire},
};

/// Params and responses of `anthropic::resources::beta::bedrock::Bedrock::new(client.clone()).sessions().threads().events()`.
///
/// - [`list`](crate::resources::beta::bedrock::sessions::threads::events::Events::list) takes [`BedrockEventListParams`](crate::types::beta::bedrock::sessions::threads::events::BedrockEventListParams) and returns pages of [`BetaManagedAgentsBedrockSessionEvent`](crate::types::beta::bedrock::sessions::events::BetaManagedAgentsBedrockSessionEvent).
/// - [`stream`](crate::resources::beta::bedrock::sessions::threads::events::Events::stream) takes [`BedrockEventStreamParams`](crate::types::beta::bedrock::sessions::threads::events::BedrockEventStreamParams) and returns a stream of [`BetaManagedAgentsStreamBedrockSessionThreadEvents`](crate::types::beta::bedrock::sessions::threads::BetaManagedAgentsStreamBedrockSessionThreadEvents).
#[doc(hidden)]
pub mod events;

/// An execution thread within a `session` on Amazon Bedrock. Each session has one primary thread plus
/// zero or more child threads.
///
/// On the wire: a JSON object with `"type": "session_thread"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "session_thread")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockSessionThread {
    /// Unique identifier for this thread.
    pub id: String,
    /// Resolved agent definition for this thread. Snapshot of the agent at thread creation time.
    #[wire(lazy)]
    pub agent: BetaManagedAgentsBedrockSessionThreadAgentEntry,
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
    /// Timing statistics for this thread. Null until the thread first runs.
    #[wire(required, lazy)]
    pub stats: Option<BetaManagedAgentsSessionThreadStats>,
    /// Current execution status of the thread.
    pub status: BetaManagedAgentsSessionThreadStatus,
    /// When the thread was last updated.
    pub updated_at: Timestamp,
    /// Cumulative token usage for this thread. Null until the thread first runs.
    #[wire(required, lazy)]
    pub usage: Option<BetaManagedAgentsSessionThreadUsage>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsBedrockSessionThread {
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
pub enum BetaManagedAgentsBedrockSessionThreadAgentEntry {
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

impl BetaManagedAgentsBedrockSessionThreadAgentEntry {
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
    for BetaManagedAgentsBedrockSessionThreadAgentEntry
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockSessionThreadAgent) -> Self {
        Self::Agent(value)
    }
}

/// Server-sent event in a single thread's stream.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsStreamBedrockSessionThreadEvents {
    /// A user message event in the session conversation.
    ///
    /// `"type": "user.message"`
    #[doc(alias = "user.message")]
    #[wire("user.message")]
    UserMessage(BetaManagedAgentsBedrockUserMessageEvent),
    /// An interrupt event that pauses agent execution and returns control to the user.
    ///
    /// `"type": "user.interrupt"`
    #[doc(alias = "user.interrupt")]
    #[wire("user.interrupt")]
    UserInterrupt(BetaManagedAgentsBedrockUserInterruptEvent),
    /// A tool confirmation event that approves or denies a pending tool execution.
    ///
    /// `"type": "user.tool_confirmation"`
    #[doc(alias = "user.tool_confirmation")]
    #[wire("user.tool_confirmation")]
    UserToolConfirmation(BetaManagedAgentsBedrockUserToolConfirmationEvent),
    /// Event sent by the client providing the result of a custom tool execution.
    ///
    /// `"type": "user.custom_tool_result"`
    #[doc(alias = "user.custom_tool_result")]
    #[wire("user.custom_tool_result")]
    UserCustomToolResult(BetaManagedAgentsBedrockUserCustomToolResultEvent),
    /// A stored `user.define_outcome` event. It holds the server-generated `outcome_id` that the `span.outcome_evaluation_*`
    /// events reference. Amazon Bedrock does not support outcomes: a request that sends this event fails
    /// with a 400 error. When the error has details, `error.details.error_code` is `feature_unsupported_on_platform`.
    ///
    /// `"type": "user.define_outcome"`
    #[doc(alias = "user.define_outcome")]
    #[wire("user.define_outcome")]
    UserDefineOutcome(BetaManagedAgentsBedrockUserDefineOutcomeEvent),
    /// Event sent by the client providing the result of an agent-toolset tool execution. Only valid on
    /// `self_hosted` environments, where sandbox-routed tools are executed by the client rather than
    /// the server.
    ///
    /// `"type": "user.tool_result"`
    #[doc(alias = "user.tool_result")]
    #[wire("user.tool_result")]
    UserToolResult(BetaManagedAgentsUserToolResultEvent),
    /// A mid-conversation system message event. Carries system-role content that is appended to the session
    /// as a `role: "system"` turn.
    ///
    /// `"type": "system.message"`
    #[doc(alias = "system.message")]
    #[wire("system.message")]
    SystemMessage(BetaManagedAgentsBedrockSystemMessageEvent),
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
    AgentMcpToolResult(BetaManagedAgentsBedrockAgentMcpToolResultEvent),
    /// Event emitted when the agent invokes a built-in agent tool.
    ///
    /// `"type": "agent.tool_use"`
    #[doc(alias = "agent.tool_use")]
    #[wire("agent.tool_use")]
    AgentToolUse(BetaManagedAgentsAgentToolUseEvent),
    /// The result of a tool call that the service ran or ended itself, such as a memory tool call, or
    /// a built-in tool call that was interrupted or denied. A call that goes to the sandbox normally
    /// gets a `user.tool_result` event instead, even when the sandbox does not start or stops answering.
    /// Clients cannot send either event.
    ///
    /// `"type": "agent.tool_result"`
    #[doc(alias = "agent.tool_result")]
    #[wire("agent.tool_result")]
    AgentToolResult(BetaManagedAgentsBedrockAgentToolResultEvent),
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
    SessionError(BetaManagedAgentsBedrockSessionErrorEvent),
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
    /// A session thread hit a transient error and is retrying automatically. Emitted on the thread's
    /// own stream and cross-posted to the primary stream for child threads.
    ///
    /// `"type": "session.thread_status_rescheduled"`
    #[doc(alias = "session.thread_status_rescheduled")]
    #[wire("session.thread_status_rescheduled")]
    SessionThreadStatusRescheduled(BetaManagedAgentsSessionThreadStatusRescheduledEvent),
    /// Emitted when a session update changed at least one field. The new configuration applies from the
    /// next turn.
    ///
    /// `"type": "session.updated"`
    #[doc(alias = "session.updated")]
    #[wire("session.updated")]
    SessionUpdated(BetaManagedAgentsBedrockSessionUpdatedEvent),
    /// Emitted when a session has been deleted. Terminates any active event stream — no further events
    /// will be emitted for this session.
    ///
    /// `"type": "session.deleted"`
    #[doc(alias = "session.deleted")]
    #[wire("session.deleted")]
    SessionDeleted(BetaManagedAgentsSessionDeletedEvent),
    /// Periodic snapshot of the session's cumulative usage and tracked list cost.
    ///
    /// `"type": "session.usage"`
    #[doc(alias = "session.usage")]
    #[wire("session.usage")]
    SessionUsage(BetaManagedAgentsSessionUsageEvent),
    /// An MCP server needs a person to act before it can finish a tool call, for example to sign in
    /// or give consent at a link. MCP calls this an elicitation. The person is the one who signed in
    /// through an identity provider and created the session: the `person_actor` in the session's `created_by`.
    /// The service sends this event only on a session that a person created and whose agent names a gateway
    /// that takes the person's token. On any other session, for example one whose `created_by` is a
    /// `role_actor`, a tool call whose MCP server asks ends with an error result.
    ///
    /// `"type": "agent.mcp_elicitation"`
    #[doc(alias = "agent.mcp_elicitation")]
    #[wire("agent.mcp_elicitation")]
    AgentMcpElicitation(BetaManagedAgentsBedrockAgentMcpElicitationEvent),
    /// An answer to an `agent.mcp_elicitation`, as the service returns it. The event list holds only
    /// the answer that the service applied. The response to your send-events request holds this event
    /// for every answer, even for an answer that the service did not apply.
    ///
    /// `"type": "user.mcp_elicitation_response"`
    #[doc(alias = "user.mcp_elicitation_response")]
    #[wire("user.mcp_elicitation_response")]
    UserMcpElicitationResponse(BetaManagedAgentsBedrockUserMcpElicitationResponseEvent),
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
    /// Emitted when an outcome evaluation cycle begins.
    ///
    /// `"type": "span.outcome_evaluation_start"`
    #[doc(alias = "span.outcome_evaluation_start")]
    #[wire("span.outcome_evaluation_start")]
    SpanOutcomeEvaluationStart(BetaManagedAgentsSpanOutcomeEvaluationStartEvent),
    /// Periodic heartbeat emitted while an outcome evaluation cycle is in progress. Distinguishes 'evaluation
    /// is actively running' from 'evaluation is stuck' between the corresponding `span.outcome_evaluation_start`
    /// and `span.outcome_evaluation_end` events.
    ///
    /// `"type": "span.outcome_evaluation_ongoing"`
    #[doc(alias = "span.outcome_evaluation_ongoing")]
    #[wire("span.outcome_evaluation_ongoing")]
    SpanOutcomeEvaluationOngoing(BetaManagedAgentsSpanOutcomeEvaluationOngoingEvent),
    /// Emitted when an outcome evaluation cycle completes. Carries the verdict and aggregate token usage.
    /// A verdict of `needs_revision` means another evaluation cycle follows; `satisfied`, `max_iterations_reached`,
    /// `failed`, or `interrupted` are terminal — no further evaluation cycles follow.
    ///
    /// `"type": "span.outcome_evaluation_end"`
    #[doc(alias = "span.outcome_evaluation_end")]
    #[wire("span.outcome_evaluation_end")]
    SpanOutcomeEvaluationEnd(BetaManagedAgentsSpanOutcomeEvaluationEndEvent),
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
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsStreamBedrockSessionThreadEvents {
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
            Self::UserDefineOutcome(_) => "user.define_outcome",
            Self::UserToolResult(_) => "user.tool_result",
            Self::SystemMessage(_) => "system.message",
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
            Self::SessionThreadStatusRunning(_) => "session.thread_status_running",
            Self::SessionThreadStatusIdle(_) => "session.thread_status_idle",
            Self::SessionThreadStatusTerminated(_) => "session.thread_status_terminated",
            Self::SessionThreadStatusRescheduled(_) => "session.thread_status_rescheduled",
            Self::SessionUpdated(_) => "session.updated",
            Self::SessionDeleted(_) => "session.deleted",
            Self::SessionUsage(_) => "session.usage",
            Self::AgentMcpElicitation(_) => "agent.mcp_elicitation",
            Self::UserMcpElicitationResponse(_) => "user.mcp_elicitation_response",
            Self::SpanModelRequestStart(_) => "span.model_request_start",
            Self::SpanModelRequestEnd(_) => "span.model_request_end",
            Self::SpanOutcomeEvaluationStart(_) => "span.outcome_evaluation_start",
            Self::SpanOutcomeEvaluationOngoing(_) => "span.outcome_evaluation_ongoing",
            Self::SpanOutcomeEvaluationEnd(_) => "span.outcome_evaluation_end",
            Self::EventStart(_) => "event_start",
            Self::EventDelta(_) => "event_delta",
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
            Self::UserDefineOutcome(value) => Some(value.id.as_str()),
            Self::UserToolResult(value) => Some(value.id.as_str()),
            Self::SystemMessage(value) => Some(value.id.as_str()),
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
            Self::SessionThreadStatusRunning(value) => Some(value.id.as_str()),
            Self::SessionThreadStatusIdle(value) => Some(value.id.as_str()),
            Self::SessionThreadStatusTerminated(value) => Some(value.id.as_str()),
            Self::SessionThreadStatusRescheduled(value) => Some(value.id.as_str()),
            Self::SessionUpdated(value) => Some(value.id.as_str()),
            Self::SessionDeleted(value) => Some(value.id.as_str()),
            Self::SessionUsage(value) => Some(value.id.as_str()),
            Self::AgentMcpElicitation(value) => Some(value.id.as_str()),
            Self::UserMcpElicitationResponse(value) => Some(value.id.as_str()),
            Self::SpanModelRequestStart(value) => Some(value.id.as_str()),
            Self::SpanModelRequestEnd(value) => Some(value.id.as_str()),
            Self::SpanOutcomeEvaluationStart(value) => Some(value.id.as_str()),
            Self::SpanOutcomeEvaluationOngoing(value) => Some(value.id.as_str()),
            Self::SpanOutcomeEvaluationEnd(value) => Some(value.id.as_str()),
            Self::Unknown(value) => value.as_json()["id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `sent_by` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn sent_by(&self) -> Option<Cow<'_, BetaManagedAgentsCallerIdentity>> {
        match self {
            Self::UserMessage(value) => value.sent_by.as_ref().map(Cow::Borrowed),
            Self::UserInterrupt(value) => value.sent_by.as_ref().map(Cow::Borrowed),
            Self::UserToolConfirmation(value) => value.sent_by.as_ref().map(Cow::Borrowed),
            Self::UserCustomToolResult(value) => value.sent_by.as_ref().map(Cow::Borrowed),
            Self::UserDefineOutcome(value) => value.sent_by.as_ref().map(Cow::Borrowed),
            Self::SystemMessage(value) => value.sent_by.as_ref().map(Cow::Borrowed),
            Self::SessionUpdated(value) => value.sent_by.as_ref().map(Cow::Borrowed),
            Self::UserMcpElicitationResponse(value) => value.sent_by.as_ref().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["sent_by"]).map(Cow::Owned)
            }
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
            Self::UserDefineOutcome(value) => Some(value.processed_at),
            Self::UserToolResult(value) => value.processed_at,
            Self::SystemMessage(value) => value.processed_at,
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
            Self::SessionError(value) => Some(value.processed_at),
            Self::SessionStatusRescheduled(value) => value.processed_at,
            Self::SessionStatusRunning(value) => value.processed_at,
            Self::SessionStatusIdle(value) => value.processed_at,
            Self::SessionStatusTerminated(value) => value.processed_at,
            Self::SessionThreadCreated(value) => value.processed_at,
            Self::SessionThreadStatusRunning(value) => value.processed_at,
            Self::SessionThreadStatusIdle(value) => value.processed_at,
            Self::SessionThreadStatusTerminated(value) => value.processed_at,
            Self::SessionThreadStatusRescheduled(value) => value.processed_at,
            Self::SessionUpdated(value) => Some(value.processed_at),
            Self::SessionDeleted(value) => value.processed_at,
            Self::SessionUsage(value) => value.processed_at,
            Self::AgentMcpElicitation(value) => Some(value.processed_at),
            Self::UserMcpElicitationResponse(value) => value.processed_at,
            Self::SpanModelRequestStart(value) => value.processed_at,
            Self::SpanModelRequestEnd(value) => value.processed_at,
            Self::SpanOutcomeEvaluationStart(value) => value.processed_at,
            Self::SpanOutcomeEvaluationOngoing(value) => value.processed_at,
            Self::SpanOutcomeEvaluationEnd(value) => value.processed_at,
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
            Self::UserToolResult(value) => value.session_thread_id.as_deref(),
            Self::AgentCustomToolUse(value) => value.session_thread_id.as_deref(),
            Self::AgentMcpToolUse(value) => value.session_thread_id.as_deref(),
            Self::AgentToolUse(value) => value.session_thread_id.as_deref(),
            Self::SessionThreadCreated(value) => Some(value.session_thread_id.as_str()),
            Self::SessionThreadStatusRunning(value) => Some(value.session_thread_id.as_str()),
            Self::SessionThreadStatusIdle(value) => Some(value.session_thread_id.as_str()),
            Self::SessionThreadStatusTerminated(value) => Some(value.session_thread_id.as_str()),
            Self::SessionThreadStatusRescheduled(value) => Some(value.session_thread_id.as_str()),
            Self::AgentMcpElicitation(value) => value.session_thread_id.as_deref(),
            Self::UserMcpElicitationResponse(value) => value.session_thread_id.as_deref(),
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
            Self::UserToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::AgentToolResult(value) => Some(value.tool_use_id.as_str()),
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
            Self::UserToolResult(value) => value.is_error,
            Self::AgentMcpToolResult(value) => Some(value.is_error),
            Self::AgentToolResult(value) => Some(value.is_error),
            Self::SpanModelRequestEnd(value) => value.is_error,
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["is_error"]),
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
            Self::UserDefineOutcome(value) => Some(value.outcome_id.as_str()),
            Self::SpanOutcomeEvaluationStart(value) => Some(value.outcome_id.as_str()),
            Self::SpanOutcomeEvaluationOngoing(value) => Some(value.outcome_id.as_str()),
            Self::SpanOutcomeEvaluationEnd(value) => Some(value.outcome_id.as_str()),
            Self::Unknown(value) => value.as_json()["outcome_id"].as_str(),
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
            Self::AgentMcpElicitation(value) => Some(value.mcp_server_name.as_str()),
            Self::Unknown(value) => value.as_json()["mcp_server_name"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `mcp_tool_use_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn mcp_tool_use_id(&self) -> Option<&str> {
        match self {
            Self::AgentMcpToolResult(value) => Some(value.mcp_tool_use_id.as_str()),
            Self::AgentMcpElicitation(value) => Some(value.mcp_tool_use_id.as_str()),
            Self::Unknown(value) => value.as_json()["mcp_tool_use_id"].as_str(),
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

    /// Returns the variant's `iteration` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn iteration(&self) -> Option<i32> {
        match self {
            Self::SpanOutcomeEvaluationStart(value) => Some(value.iteration),
            Self::SpanOutcomeEvaluationOngoing(value) => Some(value.iteration),
            Self::SpanOutcomeEvaluationEnd(value) => Some(value.iteration),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["iteration"]),
            _ => None,
        }
    }
}

impl From<BetaManagedAgentsBedrockUserMessageEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockUserMessageEvent) -> Self {
        Self::UserMessage(value)
    }
}

impl From<BetaManagedAgentsBedrockUserInterruptEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockUserInterruptEvent) -> Self {
        Self::UserInterrupt(value)
    }
}

impl From<BetaManagedAgentsBedrockUserToolConfirmationEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockUserToolConfirmationEvent) -> Self {
        Self::UserToolConfirmation(value)
    }
}

impl From<BetaManagedAgentsBedrockUserCustomToolResultEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockUserCustomToolResultEvent) -> Self {
        Self::UserCustomToolResult(value)
    }
}

impl From<BetaManagedAgentsBedrockUserDefineOutcomeEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockUserDefineOutcomeEvent) -> Self {
        Self::UserDefineOutcome(value)
    }
}

impl From<BetaManagedAgentsUserToolResultEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsUserToolResultEvent) -> Self {
        Self::UserToolResult(value)
    }
}

impl From<BetaManagedAgentsBedrockSystemMessageEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockSystemMessageEvent) -> Self {
        Self::SystemMessage(value)
    }
}

impl From<BetaManagedAgentsAgentCustomToolUseEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsAgentCustomToolUseEvent) -> Self {
        Self::AgentCustomToolUse(value)
    }
}

impl From<BetaManagedAgentsAgentMessageEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsAgentMessageEvent) -> Self {
        Self::AgentMessage(value)
    }
}

impl From<BetaManagedAgentsAgentThinkingEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsAgentThinkingEvent) -> Self {
        Self::AgentThinking(value)
    }
}

impl From<BetaManagedAgentsAgentMcpToolUseEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsAgentMcpToolUseEvent) -> Self {
        Self::AgentMcpToolUse(value)
    }
}

impl From<BetaManagedAgentsBedrockAgentMcpToolResultEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockAgentMcpToolResultEvent) -> Self {
        Self::AgentMcpToolResult(value)
    }
}

impl From<BetaManagedAgentsAgentToolUseEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsAgentToolUseEvent) -> Self {
        Self::AgentToolUse(value)
    }
}

impl From<BetaManagedAgentsBedrockAgentToolResultEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockAgentToolResultEvent) -> Self {
        Self::AgentToolResult(value)
    }
}

impl From<BetaManagedAgentsAgentThreadMessageReceivedEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsAgentThreadMessageReceivedEvent) -> Self {
        Self::AgentThreadMessageReceived(value)
    }
}

impl From<BetaManagedAgentsAgentThreadMessageSentEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsAgentThreadMessageSentEvent) -> Self {
        Self::AgentThreadMessageSent(value)
    }
}

impl From<BetaManagedAgentsAgentThreadContextCompactedEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsAgentThreadContextCompactedEvent) -> Self {
        Self::AgentThreadContextCompacted(value)
    }
}

impl From<BetaManagedAgentsBedrockSessionErrorEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockSessionErrorEvent) -> Self {
        Self::SessionError(value)
    }
}

impl From<BetaManagedAgentsSessionStatusRescheduledEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionStatusRescheduledEvent) -> Self {
        Self::SessionStatusRescheduled(value)
    }
}

impl From<BetaManagedAgentsSessionStatusRunningEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionStatusRunningEvent) -> Self {
        Self::SessionStatusRunning(value)
    }
}

impl From<BetaManagedAgentsSessionStatusIdleEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionStatusIdleEvent) -> Self {
        Self::SessionStatusIdle(value)
    }
}

impl From<BetaManagedAgentsSessionStatusTerminatedEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionStatusTerminatedEvent) -> Self {
        Self::SessionStatusTerminated(value)
    }
}

impl From<BetaManagedAgentsSessionThreadCreatedEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadCreatedEvent) -> Self {
        Self::SessionThreadCreated(value)
    }
}

impl From<BetaManagedAgentsSessionThreadStatusRunningEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadStatusRunningEvent) -> Self {
        Self::SessionThreadStatusRunning(value)
    }
}

impl From<BetaManagedAgentsSessionThreadStatusIdleEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadStatusIdleEvent) -> Self {
        Self::SessionThreadStatusIdle(value)
    }
}

impl From<BetaManagedAgentsSessionThreadStatusTerminatedEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadStatusTerminatedEvent) -> Self {
        Self::SessionThreadStatusTerminated(value)
    }
}

impl From<BetaManagedAgentsSessionThreadStatusRescheduledEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadStatusRescheduledEvent) -> Self {
        Self::SessionThreadStatusRescheduled(value)
    }
}

impl From<BetaManagedAgentsBedrockSessionUpdatedEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockSessionUpdatedEvent) -> Self {
        Self::SessionUpdated(value)
    }
}

impl From<BetaManagedAgentsSessionDeletedEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionDeletedEvent) -> Self {
        Self::SessionDeleted(value)
    }
}

impl From<BetaManagedAgentsSessionUsageEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionUsageEvent) -> Self {
        Self::SessionUsage(value)
    }
}

impl From<BetaManagedAgentsBedrockAgentMcpElicitationEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockAgentMcpElicitationEvent) -> Self {
        Self::AgentMcpElicitation(value)
    }
}

impl From<BetaManagedAgentsBedrockUserMcpElicitationResponseEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockUserMcpElicitationResponseEvent) -> Self {
        Self::UserMcpElicitationResponse(value)
    }
}

impl From<BetaManagedAgentsSpanModelRequestStartEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSpanModelRequestStartEvent) -> Self {
        Self::SpanModelRequestStart(value)
    }
}

impl From<BetaManagedAgentsSpanModelRequestEndEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSpanModelRequestEndEvent) -> Self {
        Self::SpanModelRequestEnd(value)
    }
}

impl From<BetaManagedAgentsSpanOutcomeEvaluationStartEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSpanOutcomeEvaluationStartEvent) -> Self {
        Self::SpanOutcomeEvaluationStart(value)
    }
}

impl From<BetaManagedAgentsSpanOutcomeEvaluationOngoingEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSpanOutcomeEvaluationOngoingEvent) -> Self {
        Self::SpanOutcomeEvaluationOngoing(value)
    }
}

impl From<BetaManagedAgentsSpanOutcomeEvaluationEndEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSpanOutcomeEvaluationEndEvent) -> Self {
        Self::SpanOutcomeEvaluationEnd(value)
    }
}

impl From<BetaManagedAgentsStartEvent> for BetaManagedAgentsStreamBedrockSessionThreadEvents {
    #[inline]
    fn from(value: BetaManagedAgentsStartEvent) -> Self {
        Self::EventStart(value)
    }
}

impl From<BetaManagedAgentsDeltaEvent> for BetaManagedAgentsStreamBedrockSessionThreadEvents {
    #[inline]
    fn from(value: BetaManagedAgentsDeltaEvent) -> Self {
        Self::EventDelta(value)
    }
}

/// Converts into the matching variant. If there is none, the value becomes `Unknown`, which serializes
/// to the same JSON as the original.
impl From<BetaManagedAgentsBedrockInputEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockInputEvent) -> Self {
        match value {
            BetaManagedAgentsBedrockInputEvent::UserMessage(value) => Self::UserMessage(value),
            BetaManagedAgentsBedrockInputEvent::UserInterrupt(value) => Self::UserInterrupt(value),
            BetaManagedAgentsBedrockInputEvent::UserToolConfirmation(value) => {
                Self::UserToolConfirmation(value)
            }
            BetaManagedAgentsBedrockInputEvent::UserCustomToolResult(value) => {
                Self::UserCustomToolResult(value)
            }
            BetaManagedAgentsBedrockInputEvent::SystemMessage(value) => Self::SystemMessage(value),
            BetaManagedAgentsBedrockInputEvent::UserMcpElicitationResponse(value) => {
                Self::UserMcpElicitationResponse(value)
            }
            BetaManagedAgentsBedrockInputEvent::Unknown(value) => {
                crate::wire::from_value(value.as_json().clone())
            }
        }
    }
}

/// Converts into the matching variant. If there is none, the value becomes `Unknown`, which serializes
/// to the same JSON as the original.
impl From<BetaManagedAgentsBedrockSessionEvent>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockSessionEvent) -> Self {
        match value {
            BetaManagedAgentsBedrockSessionEvent::UserMessage(value) => Self::UserMessage(value),
            BetaManagedAgentsBedrockSessionEvent::UserInterrupt(value) => {
                Self::UserInterrupt(value)
            }
            BetaManagedAgentsBedrockSessionEvent::UserToolConfirmation(value) => {
                Self::UserToolConfirmation(value)
            }
            BetaManagedAgentsBedrockSessionEvent::UserCustomToolResult(value) => {
                Self::UserCustomToolResult(value)
            }
            BetaManagedAgentsBedrockSessionEvent::UserDefineOutcome(value) => {
                Self::UserDefineOutcome(value)
            }
            BetaManagedAgentsBedrockSessionEvent::UserToolResult(value) => {
                Self::UserToolResult(value)
            }
            BetaManagedAgentsBedrockSessionEvent::SystemMessage(value) => {
                Self::SystemMessage(value)
            }
            BetaManagedAgentsBedrockSessionEvent::AgentCustomToolUse(value) => {
                Self::AgentCustomToolUse(value)
            }
            BetaManagedAgentsBedrockSessionEvent::AgentMessage(value) => Self::AgentMessage(value),
            BetaManagedAgentsBedrockSessionEvent::AgentThinking(value) => {
                Self::AgentThinking(value)
            }
            BetaManagedAgentsBedrockSessionEvent::AgentMcpToolUse(value) => {
                Self::AgentMcpToolUse(value)
            }
            BetaManagedAgentsBedrockSessionEvent::AgentMcpToolResult(value) => {
                Self::AgentMcpToolResult(value)
            }
            BetaManagedAgentsBedrockSessionEvent::AgentToolUse(value) => Self::AgentToolUse(value),
            BetaManagedAgentsBedrockSessionEvent::AgentToolResult(value) => {
                Self::AgentToolResult(value)
            }
            BetaManagedAgentsBedrockSessionEvent::AgentThreadMessageReceived(value) => {
                Self::AgentThreadMessageReceived(value)
            }
            BetaManagedAgentsBedrockSessionEvent::AgentThreadMessageSent(value) => {
                Self::AgentThreadMessageSent(value)
            }
            BetaManagedAgentsBedrockSessionEvent::AgentThreadContextCompacted(value) => {
                Self::AgentThreadContextCompacted(value)
            }
            BetaManagedAgentsBedrockSessionEvent::SessionError(value) => Self::SessionError(value),
            BetaManagedAgentsBedrockSessionEvent::SessionStatusRescheduled(value) => {
                Self::SessionStatusRescheduled(value)
            }
            BetaManagedAgentsBedrockSessionEvent::SessionStatusRunning(value) => {
                Self::SessionStatusRunning(value)
            }
            BetaManagedAgentsBedrockSessionEvent::SessionStatusIdle(value) => {
                Self::SessionStatusIdle(value)
            }
            BetaManagedAgentsBedrockSessionEvent::SessionStatusTerminated(value) => {
                Self::SessionStatusTerminated(value)
            }
            BetaManagedAgentsBedrockSessionEvent::SessionThreadCreated(value) => {
                Self::SessionThreadCreated(value)
            }
            BetaManagedAgentsBedrockSessionEvent::SessionThreadStatusRunning(value) => {
                Self::SessionThreadStatusRunning(value)
            }
            BetaManagedAgentsBedrockSessionEvent::SessionThreadStatusIdle(value) => {
                Self::SessionThreadStatusIdle(value)
            }
            BetaManagedAgentsBedrockSessionEvent::SessionThreadStatusTerminated(value) => {
                Self::SessionThreadStatusTerminated(value)
            }
            BetaManagedAgentsBedrockSessionEvent::SessionThreadStatusRescheduled(value) => {
                Self::SessionThreadStatusRescheduled(value)
            }
            BetaManagedAgentsBedrockSessionEvent::SessionUpdated(value) => {
                Self::SessionUpdated(value)
            }
            BetaManagedAgentsBedrockSessionEvent::SessionDeleted(value) => {
                Self::SessionDeleted(value)
            }
            BetaManagedAgentsBedrockSessionEvent::SessionUsage(value) => Self::SessionUsage(value),
            BetaManagedAgentsBedrockSessionEvent::AgentMcpElicitation(value) => {
                Self::AgentMcpElicitation(value)
            }
            BetaManagedAgentsBedrockSessionEvent::UserMcpElicitationResponse(value) => {
                Self::UserMcpElicitationResponse(value)
            }
            BetaManagedAgentsBedrockSessionEvent::SpanModelRequestStart(value) => {
                Self::SpanModelRequestStart(value)
            }
            BetaManagedAgentsBedrockSessionEvent::SpanModelRequestEnd(value) => {
                Self::SpanModelRequestEnd(value)
            }
            BetaManagedAgentsBedrockSessionEvent::SpanOutcomeEvaluationStart(value) => {
                Self::SpanOutcomeEvaluationStart(value)
            }
            BetaManagedAgentsBedrockSessionEvent::SpanOutcomeEvaluationOngoing(value) => {
                Self::SpanOutcomeEvaluationOngoing(value)
            }
            BetaManagedAgentsBedrockSessionEvent::SpanOutcomeEvaluationEnd(value) => {
                Self::SpanOutcomeEvaluationEnd(value)
            }
            BetaManagedAgentsBedrockSessionEvent::Unknown(value) => {
                crate::wire::from_value(value.as_json().clone())
            }
        }
    }
}

/// Converts into the matching variant. If there is none, the value becomes `Unknown`, which serializes
/// to the same JSON as the original.
impl From<BetaManagedAgentsStreamBedrockSessionEvents>
    for BetaManagedAgentsStreamBedrockSessionThreadEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsStreamBedrockSessionEvents) -> Self {
        match value {
            BetaManagedAgentsStreamBedrockSessionEvents::UserMessage(value) => {
                Self::UserMessage(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::UserInterrupt(value) => {
                Self::UserInterrupt(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::UserToolConfirmation(value) => {
                Self::UserToolConfirmation(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::UserCustomToolResult(value) => {
                Self::UserCustomToolResult(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::UserDefineOutcome(value) => {
                Self::UserDefineOutcome(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::UserToolResult(value) => {
                Self::UserToolResult(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::SystemMessage(value) => {
                Self::SystemMessage(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::AgentCustomToolUse(value) => {
                Self::AgentCustomToolUse(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::AgentMessage(value) => {
                Self::AgentMessage(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::AgentThinking(value) => {
                Self::AgentThinking(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::AgentMcpToolUse(value) => {
                Self::AgentMcpToolUse(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::AgentMcpToolResult(value) => {
                Self::AgentMcpToolResult(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::AgentToolUse(value) => {
                Self::AgentToolUse(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::AgentToolResult(value) => {
                Self::AgentToolResult(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::AgentThreadMessageReceived(value) => {
                Self::AgentThreadMessageReceived(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::AgentThreadMessageSent(value) => {
                Self::AgentThreadMessageSent(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::AgentThreadContextCompacted(value) => {
                Self::AgentThreadContextCompacted(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::SessionError(value) => {
                Self::SessionError(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::SessionStatusRescheduled(value) => {
                Self::SessionStatusRescheduled(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::SessionStatusRunning(value) => {
                Self::SessionStatusRunning(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::SessionStatusIdle(value) => {
                Self::SessionStatusIdle(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::SessionStatusTerminated(value) => {
                Self::SessionStatusTerminated(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::SessionThreadCreated(value) => {
                Self::SessionThreadCreated(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::SessionThreadStatusRunning(value) => {
                Self::SessionThreadStatusRunning(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::SessionThreadStatusIdle(value) => {
                Self::SessionThreadStatusIdle(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::SessionThreadStatusTerminated(value) => {
                Self::SessionThreadStatusTerminated(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::SessionThreadStatusRescheduled(value) => {
                Self::SessionThreadStatusRescheduled(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::SessionUpdated(value) => {
                Self::SessionUpdated(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::SessionDeleted(value) => {
                Self::SessionDeleted(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::SessionUsage(value) => {
                Self::SessionUsage(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::AgentMcpElicitation(value) => {
                Self::AgentMcpElicitation(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::UserMcpElicitationResponse(value) => {
                Self::UserMcpElicitationResponse(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::SpanModelRequestStart(value) => {
                Self::SpanModelRequestStart(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::SpanModelRequestEnd(value) => {
                Self::SpanModelRequestEnd(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::SpanOutcomeEvaluationStart(value) => {
                Self::SpanOutcomeEvaluationStart(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::SpanOutcomeEvaluationOngoing(value) => {
                Self::SpanOutcomeEvaluationOngoing(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::SpanOutcomeEvaluationEnd(value) => {
                Self::SpanOutcomeEvaluationEnd(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::EventStart(value) => {
                Self::EventStart(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::EventDelta(value) => {
                Self::EventDelta(value)
            }
            BetaManagedAgentsStreamBedrockSessionEvents::Unknown(value) => {
                crate::wire::from_value(value.as_json().clone())
            }
        }
    }
}

/// Parameters for [`Threads::retrieve`](crate::resources::beta::bedrock::sessions::threads::Threads::retrieve).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BedrockThreadRetrieveParams {
    /// Unique identifier of the session the thread belongs to.
    pub session_id: String,
    /// Unique identifier of the thread to retrieve.
    pub thread_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl BedrockThreadRetrieveParams {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

/// A builder for [`BedrockThreadRetrieveParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `session_id`
/// - `thread_id`
#[must_use]
pub struct BedrockThreadRetrieveParamsBuilder<_S>(
    BedrockThreadRetrieveParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum session_id {}

    #[derive(Debug)]
    pub enum thread_id {}

    impl BedrockThreadRetrieveParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BedrockThreadRetrieveParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BedrockThreadRetrieveParamsBuilder<(Unset<session_id>, Unset<thread_id>)>
        {
            let blank = Self {
                session_id: Wire::empty(),
                thread_id: Wire::empty(),
                betas: Wire::empty(),
            };
            BedrockThreadRetrieveParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BedrockThreadRetrieveParamsBuilder<(_S1, _S2)> {
    /// Sets [`session_id`](field@BedrockThreadRetrieveParams::session_id).
    #[inline]
    pub fn session_id(
        mut self,
        value: impl Into<String>,
    ) -> BedrockThreadRetrieveParamsBuilder<(Set, _S2)> {
        self.0.session_id = value.into();
        BedrockThreadRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`thread_id`](field@BedrockThreadRetrieveParams::thread_id).
    #[inline]
    pub fn thread_id(
        mut self,
        value: impl Into<String>,
    ) -> BedrockThreadRetrieveParamsBuilder<(_S1, Set)> {
        self.0.thread_id = value.into();
        BedrockThreadRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BedrockThreadRetrieveParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BedrockThreadRetrieveParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@BedrockThreadRetrieveParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for BedrockThreadRetrieveParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BedrockThreadRetrieveParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BedrockThreadRetrieveParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Threads::list`](crate::resources::beta::bedrock::sessions::threads::Threads::list).
///
/// `session_id` is the only required value, so the method also accepts it alone: `list("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BedrockThreadListParams {
    /// Session ID to list threads for.
    pub session_id: String,
    /// Maximum results per page, from 1 to 1000\. The default is not fixed, so send this field if you
    /// need a known page size.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// Opaque pagination cursor from a previous response's `next_page`. Forward-only.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl BedrockThreadListParams {
    /// Creates the params from the required `session_id`.
    #[must_use]
    pub fn new(session_id: impl Into<String>) -> Self {
        Self {
            session_id: session_id.into(),
            limit: None,
            page: None,
            betas: None,
        }
    }

    /// Maximum results per page, from 1 to 1000\. The default is not fixed, so send this field if you
    /// need a known page size.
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

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

impl IntoParams<BedrockThreadListParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockThreadListParams> {
        BedrockThreadListParams::new(self)
    }
}

impl IntoParams<BedrockThreadListParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockThreadListParams> {
        BedrockThreadListParams::new(self)
    }
}

impl IntoParams<BedrockThreadListParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockThreadListParams> {
        BedrockThreadListParams::new(self)
    }
}

/// Parameters for [`Threads::archive`](crate::resources::beta::bedrock::sessions::threads::Threads::archive).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BedrockThreadArchiveParams {
    /// Unique identifier of the session the thread belongs to.
    pub session_id: String,
    /// Unique identifier of the thread to archive.
    pub thread_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl BedrockThreadArchiveParams {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

/// A builder for [`BedrockThreadArchiveParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `session_id`
/// - `thread_id`
#[must_use]
pub struct BedrockThreadArchiveParamsBuilder<_S>(
    BedrockThreadArchiveParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum session_id {}

    #[derive(Debug)]
    pub enum thread_id {}

    impl BedrockThreadArchiveParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BedrockThreadArchiveParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BedrockThreadArchiveParamsBuilder<(Unset<session_id>, Unset<thread_id>)>
        {
            let blank = Self {
                session_id: Wire::empty(),
                thread_id: Wire::empty(),
                betas: Wire::empty(),
            };
            BedrockThreadArchiveParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BedrockThreadArchiveParamsBuilder<(_S1, _S2)> {
    /// Sets [`session_id`](field@BedrockThreadArchiveParams::session_id).
    #[inline]
    pub fn session_id(
        mut self,
        value: impl Into<String>,
    ) -> BedrockThreadArchiveParamsBuilder<(Set, _S2)> {
        self.0.session_id = value.into();
        BedrockThreadArchiveParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`thread_id`](field@BedrockThreadArchiveParams::thread_id).
    #[inline]
    pub fn thread_id(
        mut self,
        value: impl Into<String>,
    ) -> BedrockThreadArchiveParamsBuilder<(_S1, Set)> {
        self.0.thread_id = value.into();
        BedrockThreadArchiveParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BedrockThreadArchiveParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BedrockThreadArchiveParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@BedrockThreadArchiveParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for BedrockThreadArchiveParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BedrockThreadArchiveParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BedrockThreadArchiveParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl BedrockThreadRetrieveParams {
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
        .qualifiers(&[("beta", "true"), ("bedrock", "true")]))
    }
}

impl BedrockThreadListParams {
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
                .query(&["limit", "page"])
                .path_ids(&["anthropic.session.id"])
            },
            http::Method::GET,
            path,
        )
        .query("limit", &self.limit)
        .query("page", &self.page)
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .qualifiers(&[("beta", "true"), ("bedrock", "true")]))
    }
}

impl BedrockThreadArchiveParams {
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
        .qualifiers(&[("beta", "true"), ("bedrock", "true")]))
    }
}

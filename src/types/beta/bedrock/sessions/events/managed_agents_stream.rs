// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Server-sent event in the session stream.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsStreamBedrockSessionEvents {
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

impl BetaManagedAgentsStreamBedrockSessionEvents {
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
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockUserMessageEvent) -> Self {
        Self::UserMessage(value)
    }
}

impl From<BetaManagedAgentsBedrockUserInterruptEvent>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockUserInterruptEvent) -> Self {
        Self::UserInterrupt(value)
    }
}

impl From<BetaManagedAgentsBedrockUserToolConfirmationEvent>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockUserToolConfirmationEvent) -> Self {
        Self::UserToolConfirmation(value)
    }
}

impl From<BetaManagedAgentsBedrockUserCustomToolResultEvent>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockUserCustomToolResultEvent) -> Self {
        Self::UserCustomToolResult(value)
    }
}

impl From<BetaManagedAgentsBedrockUserDefineOutcomeEvent>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockUserDefineOutcomeEvent) -> Self {
        Self::UserDefineOutcome(value)
    }
}

impl From<BetaManagedAgentsUserToolResultEvent> for BetaManagedAgentsStreamBedrockSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsUserToolResultEvent) -> Self {
        Self::UserToolResult(value)
    }
}

impl From<BetaManagedAgentsBedrockSystemMessageEvent>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockSystemMessageEvent) -> Self {
        Self::SystemMessage(value)
    }
}

impl From<BetaManagedAgentsAgentCustomToolUseEvent>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsAgentCustomToolUseEvent) -> Self {
        Self::AgentCustomToolUse(value)
    }
}

impl From<BetaManagedAgentsAgentMessageEvent> for BetaManagedAgentsStreamBedrockSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsAgentMessageEvent) -> Self {
        Self::AgentMessage(value)
    }
}

impl From<BetaManagedAgentsAgentThinkingEvent> for BetaManagedAgentsStreamBedrockSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsAgentThinkingEvent) -> Self {
        Self::AgentThinking(value)
    }
}

impl From<BetaManagedAgentsAgentMcpToolUseEvent> for BetaManagedAgentsStreamBedrockSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsAgentMcpToolUseEvent) -> Self {
        Self::AgentMcpToolUse(value)
    }
}

impl From<BetaManagedAgentsBedrockAgentMcpToolResultEvent>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockAgentMcpToolResultEvent) -> Self {
        Self::AgentMcpToolResult(value)
    }
}

impl From<BetaManagedAgentsAgentToolUseEvent> for BetaManagedAgentsStreamBedrockSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsAgentToolUseEvent) -> Self {
        Self::AgentToolUse(value)
    }
}

impl From<BetaManagedAgentsBedrockAgentToolResultEvent>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockAgentToolResultEvent) -> Self {
        Self::AgentToolResult(value)
    }
}

impl From<BetaManagedAgentsAgentThreadMessageReceivedEvent>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsAgentThreadMessageReceivedEvent) -> Self {
        Self::AgentThreadMessageReceived(value)
    }
}

impl From<BetaManagedAgentsAgentThreadMessageSentEvent>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsAgentThreadMessageSentEvent) -> Self {
        Self::AgentThreadMessageSent(value)
    }
}

impl From<BetaManagedAgentsAgentThreadContextCompactedEvent>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsAgentThreadContextCompactedEvent) -> Self {
        Self::AgentThreadContextCompacted(value)
    }
}

impl From<BetaManagedAgentsBedrockSessionErrorEvent>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockSessionErrorEvent) -> Self {
        Self::SessionError(value)
    }
}

impl From<BetaManagedAgentsSessionStatusRescheduledEvent>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionStatusRescheduledEvent) -> Self {
        Self::SessionStatusRescheduled(value)
    }
}

impl From<BetaManagedAgentsSessionStatusRunningEvent>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionStatusRunningEvent) -> Self {
        Self::SessionStatusRunning(value)
    }
}

impl From<BetaManagedAgentsSessionStatusIdleEvent> for BetaManagedAgentsStreamBedrockSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsSessionStatusIdleEvent) -> Self {
        Self::SessionStatusIdle(value)
    }
}

impl From<BetaManagedAgentsSessionStatusTerminatedEvent>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionStatusTerminatedEvent) -> Self {
        Self::SessionStatusTerminated(value)
    }
}

impl From<BetaManagedAgentsSessionThreadCreatedEvent>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadCreatedEvent) -> Self {
        Self::SessionThreadCreated(value)
    }
}

impl From<BetaManagedAgentsSessionThreadStatusRunningEvent>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadStatusRunningEvent) -> Self {
        Self::SessionThreadStatusRunning(value)
    }
}

impl From<BetaManagedAgentsSessionThreadStatusIdleEvent>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadStatusIdleEvent) -> Self {
        Self::SessionThreadStatusIdle(value)
    }
}

impl From<BetaManagedAgentsSessionThreadStatusTerminatedEvent>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadStatusTerminatedEvent) -> Self {
        Self::SessionThreadStatusTerminated(value)
    }
}

impl From<BetaManagedAgentsSessionThreadStatusRescheduledEvent>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadStatusRescheduledEvent) -> Self {
        Self::SessionThreadStatusRescheduled(value)
    }
}

impl From<BetaManagedAgentsBedrockSessionUpdatedEvent>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockSessionUpdatedEvent) -> Self {
        Self::SessionUpdated(value)
    }
}

impl From<BetaManagedAgentsSessionDeletedEvent> for BetaManagedAgentsStreamBedrockSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsSessionDeletedEvent) -> Self {
        Self::SessionDeleted(value)
    }
}

impl From<BetaManagedAgentsSessionUsageEvent> for BetaManagedAgentsStreamBedrockSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsSessionUsageEvent) -> Self {
        Self::SessionUsage(value)
    }
}

impl From<BetaManagedAgentsBedrockAgentMcpElicitationEvent>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockAgentMcpElicitationEvent) -> Self {
        Self::AgentMcpElicitation(value)
    }
}

impl From<BetaManagedAgentsBedrockUserMcpElicitationResponseEvent>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockUserMcpElicitationResponseEvent) -> Self {
        Self::UserMcpElicitationResponse(value)
    }
}

impl From<BetaManagedAgentsSpanModelRequestStartEvent>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSpanModelRequestStartEvent) -> Self {
        Self::SpanModelRequestStart(value)
    }
}

impl From<BetaManagedAgentsSpanModelRequestEndEvent>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSpanModelRequestEndEvent) -> Self {
        Self::SpanModelRequestEnd(value)
    }
}

impl From<BetaManagedAgentsSpanOutcomeEvaluationStartEvent>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSpanOutcomeEvaluationStartEvent) -> Self {
        Self::SpanOutcomeEvaluationStart(value)
    }
}

impl From<BetaManagedAgentsSpanOutcomeEvaluationOngoingEvent>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSpanOutcomeEvaluationOngoingEvent) -> Self {
        Self::SpanOutcomeEvaluationOngoing(value)
    }
}

impl From<BetaManagedAgentsSpanOutcomeEvaluationEndEvent>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSpanOutcomeEvaluationEndEvent) -> Self {
        Self::SpanOutcomeEvaluationEnd(value)
    }
}

impl From<BetaManagedAgentsStartEvent> for BetaManagedAgentsStreamBedrockSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsStartEvent) -> Self {
        Self::EventStart(value)
    }
}

impl From<BetaManagedAgentsDeltaEvent> for BetaManagedAgentsStreamBedrockSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsDeltaEvent) -> Self {
        Self::EventDelta(value)
    }
}

/// Converts into the matching variant. If there is none, the value becomes `Unknown`, which serializes
/// to the same JSON as the original.
impl From<BetaManagedAgentsBedrockInputEvent> for BetaManagedAgentsStreamBedrockSessionEvents {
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
impl From<BetaManagedAgentsBedrockSessionEvent> for BetaManagedAgentsStreamBedrockSessionEvents {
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
impl From<BetaManagedAgentsStreamBedrockSessionThreadEvents>
    for BetaManagedAgentsStreamBedrockSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsStreamBedrockSessionThreadEvents) -> Self {
        match value {
            BetaManagedAgentsStreamBedrockSessionThreadEvents::UserMessage(value) => {
                Self::UserMessage(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::UserInterrupt(value) => {
                Self::UserInterrupt(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::UserToolConfirmation(value) => {
                Self::UserToolConfirmation(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::UserCustomToolResult(value) => {
                Self::UserCustomToolResult(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::UserDefineOutcome(value) => {
                Self::UserDefineOutcome(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::UserToolResult(value) => {
                Self::UserToolResult(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::SystemMessage(value) => {
                Self::SystemMessage(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::AgentCustomToolUse(value) => {
                Self::AgentCustomToolUse(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::AgentMessage(value) => {
                Self::AgentMessage(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::AgentThinking(value) => {
                Self::AgentThinking(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::AgentMcpToolUse(value) => {
                Self::AgentMcpToolUse(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::AgentMcpToolResult(value) => {
                Self::AgentMcpToolResult(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::AgentToolUse(value) => {
                Self::AgentToolUse(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::AgentToolResult(value) => {
                Self::AgentToolResult(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::AgentThreadMessageReceived(
                value,
            ) => Self::AgentThreadMessageReceived(value),
            BetaManagedAgentsStreamBedrockSessionThreadEvents::AgentThreadMessageSent(value) => {
                Self::AgentThreadMessageSent(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::AgentThreadContextCompacted(
                value,
            ) => Self::AgentThreadContextCompacted(value),
            BetaManagedAgentsStreamBedrockSessionThreadEvents::SessionError(value) => {
                Self::SessionError(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::SessionStatusRescheduled(value) => {
                Self::SessionStatusRescheduled(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::SessionStatusRunning(value) => {
                Self::SessionStatusRunning(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::SessionStatusIdle(value) => {
                Self::SessionStatusIdle(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::SessionStatusTerminated(value) => {
                Self::SessionStatusTerminated(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::SessionThreadCreated(value) => {
                Self::SessionThreadCreated(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::SessionThreadStatusRunning(
                value,
            ) => Self::SessionThreadStatusRunning(value),
            BetaManagedAgentsStreamBedrockSessionThreadEvents::SessionThreadStatusIdle(value) => {
                Self::SessionThreadStatusIdle(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::SessionThreadStatusTerminated(
                value,
            ) => Self::SessionThreadStatusTerminated(value),
            BetaManagedAgentsStreamBedrockSessionThreadEvents::SessionThreadStatusRescheduled(
                value,
            ) => Self::SessionThreadStatusRescheduled(value),
            BetaManagedAgentsStreamBedrockSessionThreadEvents::SessionUpdated(value) => {
                Self::SessionUpdated(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::SessionDeleted(value) => {
                Self::SessionDeleted(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::SessionUsage(value) => {
                Self::SessionUsage(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::AgentMcpElicitation(value) => {
                Self::AgentMcpElicitation(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::UserMcpElicitationResponse(
                value,
            ) => Self::UserMcpElicitationResponse(value),
            BetaManagedAgentsStreamBedrockSessionThreadEvents::SpanModelRequestStart(value) => {
                Self::SpanModelRequestStart(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::SpanModelRequestEnd(value) => {
                Self::SpanModelRequestEnd(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::SpanOutcomeEvaluationStart(
                value,
            ) => Self::SpanOutcomeEvaluationStart(value),
            BetaManagedAgentsStreamBedrockSessionThreadEvents::SpanOutcomeEvaluationOngoing(
                value,
            ) => Self::SpanOutcomeEvaluationOngoing(value),
            BetaManagedAgentsStreamBedrockSessionThreadEvents::SpanOutcomeEvaluationEnd(value) => {
                Self::SpanOutcomeEvaluationEnd(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::EventStart(value) => {
                Self::EventStart(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::EventDelta(value) => {
                Self::EventDelta(value)
            }
            BetaManagedAgentsStreamBedrockSessionThreadEvents::Unknown(value) => {
                crate::wire::from_value(value.as_json().clone())
            }
        }
    }
}

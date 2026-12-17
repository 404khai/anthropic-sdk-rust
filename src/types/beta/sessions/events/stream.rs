// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Server-sent event in the session stream.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsStreamSessionEvents {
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

impl BetaManagedAgentsStreamSessionEvents {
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

impl From<BetaManagedAgentsUserMessageEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsUserMessageEvent) -> Self {
        Self::UserMessage(value)
    }
}

impl From<BetaManagedAgentsUserInterruptEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsUserInterruptEvent) -> Self {
        Self::UserInterrupt(value)
    }
}

impl From<BetaManagedAgentsUserToolConfirmationEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsUserToolConfirmationEvent) -> Self {
        Self::UserToolConfirmation(value)
    }
}

impl From<BetaManagedAgentsUserCustomToolResultEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsUserCustomToolResultEvent) -> Self {
        Self::UserCustomToolResult(value)
    }
}

impl From<BetaManagedAgentsAgentCustomToolUseEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsAgentCustomToolUseEvent) -> Self {
        Self::AgentCustomToolUse(value)
    }
}

impl From<BetaManagedAgentsAgentMessageEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsAgentMessageEvent) -> Self {
        Self::AgentMessage(value)
    }
}

impl From<BetaManagedAgentsAgentThinkingEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsAgentThinkingEvent) -> Self {
        Self::AgentThinking(value)
    }
}

impl From<BetaManagedAgentsAgentMcpToolUseEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsAgentMcpToolUseEvent) -> Self {
        Self::AgentMcpToolUse(value)
    }
}

impl From<BetaManagedAgentsAgentMcpToolResultEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsAgentMcpToolResultEvent) -> Self {
        Self::AgentMcpToolResult(value)
    }
}

impl From<BetaManagedAgentsAgentToolUseEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsAgentToolUseEvent) -> Self {
        Self::AgentToolUse(value)
    }
}

impl From<BetaManagedAgentsAgentToolResultEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsAgentToolResultEvent) -> Self {
        Self::AgentToolResult(value)
    }
}

impl From<BetaManagedAgentsAgentThreadMessageReceivedEvent>
    for BetaManagedAgentsStreamSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsAgentThreadMessageReceivedEvent) -> Self {
        Self::AgentThreadMessageReceived(value)
    }
}

impl From<BetaManagedAgentsAgentThreadMessageSentEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsAgentThreadMessageSentEvent) -> Self {
        Self::AgentThreadMessageSent(value)
    }
}

impl From<BetaManagedAgentsAgentThreadContextCompactedEvent>
    for BetaManagedAgentsStreamSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsAgentThreadContextCompactedEvent) -> Self {
        Self::AgentThreadContextCompacted(value)
    }
}

impl From<BetaManagedAgentsSessionErrorEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsSessionErrorEvent) -> Self {
        Self::SessionError(value)
    }
}

impl From<BetaManagedAgentsSessionStatusRescheduledEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsSessionStatusRescheduledEvent) -> Self {
        Self::SessionStatusRescheduled(value)
    }
}

impl From<BetaManagedAgentsSessionStatusRunningEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsSessionStatusRunningEvent) -> Self {
        Self::SessionStatusRunning(value)
    }
}

impl From<BetaManagedAgentsSessionStatusIdleEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsSessionStatusIdleEvent) -> Self {
        Self::SessionStatusIdle(value)
    }
}

impl From<BetaManagedAgentsSessionStatusTerminatedEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsSessionStatusTerminatedEvent) -> Self {
        Self::SessionStatusTerminated(value)
    }
}

impl From<BetaManagedAgentsSessionThreadCreatedEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadCreatedEvent) -> Self {
        Self::SessionThreadCreated(value)
    }
}

impl From<BetaManagedAgentsSpanOutcomeEvaluationStartEvent>
    for BetaManagedAgentsStreamSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSpanOutcomeEvaluationStartEvent) -> Self {
        Self::SpanOutcomeEvaluationStart(value)
    }
}

impl From<BetaManagedAgentsSpanOutcomeEvaluationEndEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsSpanOutcomeEvaluationEndEvent) -> Self {
        Self::SpanOutcomeEvaluationEnd(value)
    }
}

impl From<BetaManagedAgentsSpanModelRequestStartEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsSpanModelRequestStartEvent) -> Self {
        Self::SpanModelRequestStart(value)
    }
}

impl From<BetaManagedAgentsSpanModelRequestEndEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsSpanModelRequestEndEvent) -> Self {
        Self::SpanModelRequestEnd(value)
    }
}

impl From<BetaManagedAgentsSpanOutcomeEvaluationOngoingEvent>
    for BetaManagedAgentsStreamSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSpanOutcomeEvaluationOngoingEvent) -> Self {
        Self::SpanOutcomeEvaluationOngoing(value)
    }
}

impl From<BetaManagedAgentsUserDefineOutcomeEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsUserDefineOutcomeEvent) -> Self {
        Self::UserDefineOutcome(value)
    }
}

impl From<BetaManagedAgentsSessionDeletedEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsSessionDeletedEvent) -> Self {
        Self::SessionDeleted(value)
    }
}

impl From<BetaManagedAgentsSessionThreadStatusRunningEvent>
    for BetaManagedAgentsStreamSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadStatusRunningEvent) -> Self {
        Self::SessionThreadStatusRunning(value)
    }
}

impl From<BetaManagedAgentsSessionThreadStatusIdleEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadStatusIdleEvent) -> Self {
        Self::SessionThreadStatusIdle(value)
    }
}

impl From<BetaManagedAgentsSessionThreadStatusTerminatedEvent>
    for BetaManagedAgentsStreamSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadStatusTerminatedEvent) -> Self {
        Self::SessionThreadStatusTerminated(value)
    }
}

impl From<BetaManagedAgentsUserToolResultEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsUserToolResultEvent) -> Self {
        Self::UserToolResult(value)
    }
}

impl From<BetaManagedAgentsSessionThreadStatusRescheduledEvent>
    for BetaManagedAgentsStreamSessionEvents
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadStatusRescheduledEvent) -> Self {
        Self::SessionThreadStatusRescheduled(value)
    }
}

impl From<BetaManagedAgentsSessionUpdatedEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsSessionUpdatedEvent) -> Self {
        Self::SessionUpdated(value)
    }
}

impl From<BetaManagedAgentsStartEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsStartEvent) -> Self {
        Self::EventStart(value)
    }
}

impl From<BetaManagedAgentsDeltaEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsDeltaEvent) -> Self {
        Self::EventDelta(value)
    }
}

impl From<BetaManagedAgentsSystemMessageEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsSystemMessageEvent) -> Self {
        Self::SystemMessage(value)
    }
}

impl From<BetaManagedAgentsSessionUsageEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsSessionUsageEvent) -> Self {
        Self::SessionUsage(value)
    }
}

impl From<BetaManagedAgentsAgentMcpSkillReadEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsAgentMcpSkillReadEvent) -> Self {
        Self::AgentMcpSkillRead(value)
    }
}

impl From<BetaManagedAgentsAgentMcpSkillReadResultEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsAgentMcpSkillReadResultEvent) -> Self {
        Self::AgentMcpSkillReadResult(value)
    }
}

impl From<BetaManagedAgentsUserMcpSkillConfirmationEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsUserMcpSkillConfirmationEvent) -> Self {
        Self::UserMcpSkillConfirmation(value)
    }
}

impl From<BetaManagedAgentsWorkflowRunCreatedEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsWorkflowRunCreatedEvent) -> Self {
        Self::WorkflowRunCreated(value)
    }
}

impl From<BetaManagedAgentsWorkflowRunStatusEndedEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsWorkflowRunStatusEndedEvent) -> Self {
        Self::WorkflowRunStatusEnded(value)
    }
}

impl From<BetaManagedAgentsWorkflowRunPhaseStartedEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsWorkflowRunPhaseStartedEvent) -> Self {
        Self::WorkflowRunPhaseStarted(value)
    }
}

impl From<BetaManagedAgentsWorkflowRunPhaseEndedEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsWorkflowRunPhaseEndedEvent) -> Self {
        Self::WorkflowRunPhaseEnded(value)
    }
}

impl From<BetaManagedAgentsWorkflowRunStatusRunningEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsWorkflowRunStatusRunningEvent) -> Self {
        Self::WorkflowRunStatusRunning(value)
    }
}

impl From<BetaManagedAgentsWorkflowRunStatusIdleEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsWorkflowRunStatusIdleEvent) -> Self {
        Self::WorkflowRunStatusIdle(value)
    }
}

impl From<BetaManagedAgentsWorkflowRunErrorEvent> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsWorkflowRunErrorEvent) -> Self {
        Self::WorkflowRunError(value)
    }
}

/// Converts into the matching variant. If there is none, the value becomes `Unknown`, which serializes
/// to the same JSON as the original.
impl From<BetaManagedAgentsInputEvent> for BetaManagedAgentsStreamSessionEvents {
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
impl From<BetaManagedAgentsSessionEvent> for BetaManagedAgentsStreamSessionEvents {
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
impl From<BetaManagedAgentsStreamSessionThreadEvents> for BetaManagedAgentsStreamSessionEvents {
    #[inline]
    fn from(value: BetaManagedAgentsStreamSessionThreadEvents) -> Self {
        match value {
            BetaManagedAgentsStreamSessionThreadEvents::UserMessage(value) => {
                Self::UserMessage(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::UserInterrupt(value) => {
                Self::UserInterrupt(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::UserToolConfirmation(value) => {
                Self::UserToolConfirmation(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::UserCustomToolResult(value) => {
                Self::UserCustomToolResult(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::AgentCustomToolUse(value) => {
                Self::AgentCustomToolUse(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::AgentMessage(value) => {
                Self::AgentMessage(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::AgentThinking(value) => {
                Self::AgentThinking(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::AgentMcpToolUse(value) => {
                Self::AgentMcpToolUse(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::AgentMcpToolResult(value) => {
                Self::AgentMcpToolResult(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::AgentToolUse(value) => {
                Self::AgentToolUse(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::AgentToolResult(value) => {
                Self::AgentToolResult(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::AgentThreadMessageReceived(value) => {
                Self::AgentThreadMessageReceived(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::AgentThreadMessageSent(value) => {
                Self::AgentThreadMessageSent(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::AgentThreadContextCompacted(value) => {
                Self::AgentThreadContextCompacted(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::SessionError(value) => {
                Self::SessionError(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::SessionStatusRescheduled(value) => {
                Self::SessionStatusRescheduled(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::SessionStatusRunning(value) => {
                Self::SessionStatusRunning(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::SessionStatusIdle(value) => {
                Self::SessionStatusIdle(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::SessionStatusTerminated(value) => {
                Self::SessionStatusTerminated(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::SessionThreadCreated(value) => {
                Self::SessionThreadCreated(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::SpanOutcomeEvaluationStart(value) => {
                Self::SpanOutcomeEvaluationStart(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::SpanOutcomeEvaluationEnd(value) => {
                Self::SpanOutcomeEvaluationEnd(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::SpanModelRequestStart(value) => {
                Self::SpanModelRequestStart(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::SpanModelRequestEnd(value) => {
                Self::SpanModelRequestEnd(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::SpanOutcomeEvaluationOngoing(value) => {
                Self::SpanOutcomeEvaluationOngoing(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::UserDefineOutcome(value) => {
                Self::UserDefineOutcome(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::SessionDeleted(value) => {
                Self::SessionDeleted(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::SessionThreadStatusRunning(value) => {
                Self::SessionThreadStatusRunning(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::SessionThreadStatusIdle(value) => {
                Self::SessionThreadStatusIdle(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::SessionThreadStatusTerminated(value) => {
                Self::SessionThreadStatusTerminated(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::UserToolResult(value) => {
                Self::UserToolResult(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::SessionThreadStatusRescheduled(value) => {
                Self::SessionThreadStatusRescheduled(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::SessionUpdated(value) => {
                Self::SessionUpdated(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::EventStart(value) => {
                Self::EventStart(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::EventDelta(value) => {
                Self::EventDelta(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::SystemMessage(value) => {
                Self::SystemMessage(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::SessionUsage(value) => {
                Self::SessionUsage(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::AgentMcpSkillRead(value) => {
                Self::AgentMcpSkillRead(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::AgentMcpSkillReadResult(value) => {
                Self::AgentMcpSkillReadResult(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::UserMcpSkillConfirmation(value) => {
                Self::UserMcpSkillConfirmation(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::WorkflowRunCreated(value) => {
                Self::WorkflowRunCreated(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::WorkflowRunStatusEnded(value) => {
                Self::WorkflowRunStatusEnded(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::WorkflowRunPhaseStarted(value) => {
                Self::WorkflowRunPhaseStarted(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::WorkflowRunPhaseEnded(value) => {
                Self::WorkflowRunPhaseEnded(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::WorkflowRunStatusRunning(value) => {
                Self::WorkflowRunStatusRunning(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::WorkflowRunStatusIdle(value) => {
                Self::WorkflowRunStatusIdle(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::WorkflowRunError(value) => {
                Self::WorkflowRunError(value)
            }
            BetaManagedAgentsStreamSessionThreadEvents::Unknown(value) => {
                crate::wire::from_value(value.as_json().clone())
            }
        }
    }
}

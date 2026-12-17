// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Union type for events that can be sent to a session.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsInputEvent {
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
    /// Echo of a `user.define_outcome` input event. Carries the server-generated `outcome_id` that subsequent
    /// `span.outcome_evaluation_*` events reference.
    ///
    /// `"type": "user.define_outcome"`
    #[doc(alias = "user.define_outcome")]
    #[wire("user.define_outcome")]
    UserDefineOutcome(BetaManagedAgentsUserDefineOutcomeEvent),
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
    SystemMessage(BetaManagedAgentsSystemMessageEvent),
    /// An event that approves or denies the agent's pending request to read a skill from an MCP server.
    ///
    /// `"type": "user.mcp_skill_confirmation"`
    #[doc(alias = "user.mcp_skill_confirmation")]
    #[wire("user.mcp_skill_confirmation")]
    UserMcpSkillConfirmation(BetaManagedAgentsUserMcpSkillConfirmationEvent),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsInputEvent {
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
            Self::UserMcpSkillConfirmation(_) => "user.mcp_skill_confirmation",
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
            Self::UserMcpSkillConfirmation(value) => Some(value.id.as_str()),
            Self::Unknown(value) => value.as_json()["id"].as_str(),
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
            Self::UserDefineOutcome(value) => value.processed_at,
            Self::UserToolResult(value) => value.processed_at,
            Self::SystemMessage(value) => value.processed_at,
            Self::UserMcpSkillConfirmation(value) => value.processed_at,
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["processed_at"]),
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
            Self::UserToolResult(value) => value.is_error,
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["is_error"]),
            _ => None,
        }
    }
}

impl From<BetaManagedAgentsUserMessageEvent> for BetaManagedAgentsInputEvent {
    #[inline]
    fn from(value: BetaManagedAgentsUserMessageEvent) -> Self {
        Self::UserMessage(value)
    }
}

impl From<BetaManagedAgentsUserInterruptEvent> for BetaManagedAgentsInputEvent {
    #[inline]
    fn from(value: BetaManagedAgentsUserInterruptEvent) -> Self {
        Self::UserInterrupt(value)
    }
}

impl From<BetaManagedAgentsUserToolConfirmationEvent> for BetaManagedAgentsInputEvent {
    #[inline]
    fn from(value: BetaManagedAgentsUserToolConfirmationEvent) -> Self {
        Self::UserToolConfirmation(value)
    }
}

impl From<BetaManagedAgentsUserCustomToolResultEvent> for BetaManagedAgentsInputEvent {
    #[inline]
    fn from(value: BetaManagedAgentsUserCustomToolResultEvent) -> Self {
        Self::UserCustomToolResult(value)
    }
}

impl From<BetaManagedAgentsUserDefineOutcomeEvent> for BetaManagedAgentsInputEvent {
    #[inline]
    fn from(value: BetaManagedAgentsUserDefineOutcomeEvent) -> Self {
        Self::UserDefineOutcome(value)
    }
}

impl From<BetaManagedAgentsUserToolResultEvent> for BetaManagedAgentsInputEvent {
    #[inline]
    fn from(value: BetaManagedAgentsUserToolResultEvent) -> Self {
        Self::UserToolResult(value)
    }
}

impl From<BetaManagedAgentsSystemMessageEvent> for BetaManagedAgentsInputEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSystemMessageEvent) -> Self {
        Self::SystemMessage(value)
    }
}

impl From<BetaManagedAgentsUserMcpSkillConfirmationEvent> for BetaManagedAgentsInputEvent {
    #[inline]
    fn from(value: BetaManagedAgentsUserMcpSkillConfirmationEvent) -> Self {
        Self::UserMcpSkillConfirmation(value)
    }
}

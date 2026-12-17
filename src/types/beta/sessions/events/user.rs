// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Content block in a user message. Can be `text`, `image`, or `document`.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(both, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsUserContentBlock {
    /// Regular text content.
    ///
    /// `"type": "text"`
    #[wire("text")]
    Text(BetaManagedAgentsTextBlock),
    /// Image content specified directly as base64 data or as a reference via a URL.
    ///
    /// `"type": "image"`
    #[wire("image")]
    Image(BetaManagedAgentsImageBlock),
    /// Document content, either specified directly as base64 data, as text, or as a reference via a URL.
    ///
    /// `"type": "document"`
    #[wire("document")]
    Document(BetaManagedAgentsDocumentBlock),
    /// Placeholder for content withheld by Anthropic model policy.
    ///
    /// `"type": "redacted"`
    #[wire("redacted")]
    Redacted(BetaManagedAgentsRedactedBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsUserContentBlock {
    /// Creates a value whose `type` field is `text`.
    ///
    /// Regular text content.
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text(BetaManagedAgentsTextBlock::new(text))
    }

    /// Creates a value whose `type` field is `image`.
    ///
    /// Image content specified directly as base64 data or as a reference via a URL.
    #[must_use]
    pub fn image(source: impl Into<BetaManagedAgentsImageSource>) -> Self {
        Self::Image(BetaManagedAgentsImageBlock::new(source))
    }

    /// Creates a value whose `type` field is `document`.
    ///
    /// Document content, either specified directly as base64 data, as text, or as a reference via a URL.
    #[must_use]
    pub fn document(source: impl Into<BetaManagedAgentsDocumentSource>) -> Self {
        Self::Document(BetaManagedAgentsDocumentBlock::new(source))
    }

    /// Creates a value whose `type` field is `redacted`.
    ///
    /// Placeholder for content withheld by Anthropic model policy.
    #[must_use]
    #[inline]
    pub fn redacted() -> Self {
        Self::Redacted(BetaManagedAgentsRedactedBlock::new())
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Text(_) => "text",
            Self::Image(_) => "image",
            Self::Document(_) => "document",
            Self::Redacted(_) => "redacted",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<String> for BetaManagedAgentsUserContentBlock {
    #[inline]
    fn from(value: String) -> Self {
        Self::Text(value.into())
    }
}

impl From<&str> for BetaManagedAgentsUserContentBlock {
    #[inline]
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}

impl From<&String> for BetaManagedAgentsUserContentBlock {
    #[inline]
    fn from(value: &String) -> Self {
        Self::Text(value.into())
    }
}

impl From<BetaManagedAgentsTextBlock> for BetaManagedAgentsUserContentBlock {
    #[inline]
    fn from(value: BetaManagedAgentsTextBlock) -> Self {
        Self::Text(value)
    }
}

impl From<BetaManagedAgentsImageBlock> for BetaManagedAgentsUserContentBlock {
    #[inline]
    fn from(value: BetaManagedAgentsImageBlock) -> Self {
        Self::Image(value)
    }
}

impl From<BetaManagedAgentsDocumentBlock> for BetaManagedAgentsUserContentBlock {
    #[inline]
    fn from(value: BetaManagedAgentsDocumentBlock) -> Self {
        Self::Document(value)
    }
}

impl From<BetaManagedAgentsRedactedBlock> for BetaManagedAgentsUserContentBlock {
    #[inline]
    fn from(value: BetaManagedAgentsRedactedBlock) -> Self {
        Self::Redacted(value)
    }
}

impl TryFrom<Value> for BetaManagedAgentsUserContentBlock {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

/// Event sent by the client providing the result of a custom tool execution.
///
/// On the wire: a JSON object with `"type": "user.custom_tool_result"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "user.custom_tool_result")]
#[non_exhaustive]
pub struct BetaManagedAgentsUserCustomToolResultEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// The id of the `agent.custom_tool_use` event this result corresponds to. A `session.status_idle`
    /// [event's](https://platform.claude.com/docs/en/api/beta/sessions/events/list#beta_managed_agents_session_requires_action.event_ids)
    /// `stop_reason.event_ids` field can also list the id, but that event can come much later, or never.
    pub custom_tool_use_id: String,
    /// The result content returned by the tool.
    #[wire(lazy)]
    pub content: Option<Vec<BetaManagedAgentsToolResultContentBlock>>,
    /// Whether the tool execution resulted in an error.
    pub is_error: Option<bool>,
    /// Timestamp when this result was processed.
    pub processed_at: Option<Timestamp>,
    /// Set by the server to the subagent thread this result was routed to. Omitted when it was routed
    /// to the primary thread.
    pub session_thread_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Parameters for providing the result of a custom tool execution.
///
/// On the wire: a JSON object with `"type": "user.custom_tool_result"`.
#[derive(Clone, Object)]
#[wire(request, tag = "user.custom_tool_result")]
#[non_exhaustive]
pub struct BetaManagedAgentsUserCustomToolResultEventParams {
    /// The id of the `agent.custom_tool_use` event this result corresponds to. A `session.status_idle`
    /// [event's](https://platform.claude.com/docs/en/api/beta/sessions/events/list#beta_managed_agents_session_requires_action.event_ids)
    /// `stop_reason.event_ids` field can also list the id, but that event can come much later, or never.
    pub custom_tool_use_id: String,
    /// The result content returned by the tool.
    pub content: Option<Vec<BetaManagedAgentsToolResultContentBlock>>,
    /// Whether the tool execution resulted in an error.
    pub is_error: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsUserCustomToolResultEventParams {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(custom_tool_use_id: impl Into<String>) -> Self {
        Self {
            custom_tool_use_id: custom_tool_use_id.into(),
            content: None,
            is_error: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Appends to [`content`](field@Self::content).
    #[must_use]
    pub fn add_content(
        mut self,
        value: impl Into<BetaManagedAgentsToolResultContentBlock>,
    ) -> Self {
        self.content.get_or_insert_default().push(value.into());
        self
    }

    /// The result content returned by the tool.
    #[must_use]
    pub fn content(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsToolResultContentBlock>>,
    ) -> Self {
        self.content = value.into_option();
        self
    }

    /// Whether the tool execution resulted in an error.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn is_error(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.is_error = value.into();
        self
    }
}

/// Echo of a `user.define_outcome` input event. Carries the server-generated `outcome_id` that subsequent
/// `span.outcome_evaluation_*` events reference.
///
/// On the wire: a JSON object with `"type": "user.define_outcome"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "user.define_outcome")]
#[non_exhaustive]
pub struct BetaManagedAgentsUserDefineOutcomeEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// What the agent should produce. Copied from the input event.
    pub description: String,
    /// Evaluate-then-revise cycles before giving up. Default 3, max 20\.
    #[wire(required)]
    pub max_iterations: Option<i32>,
    /// Server-generated `outc_` ID for this outcome. Referenced by `span.outcome_evaluation_*` events
    /// and the session's `outcome_evaluations` list.
    pub outcome_id: String,
    /// Timestamp when the outcome was accepted.
    pub processed_at: Option<Timestamp>,
    /// How to grade the outcome. File rubrics are currently resolved to their text content; clients should
    /// handle both variants.
    #[wire(lazy)]
    pub rubric: BetaManagedAgentsRubric,
    pub(crate) rest: Rest,
}

/// Parameters for defining an outcome the agent should work toward. The agent begins work on receipt.
///
/// On the wire: a JSON object with `"type": "user.define_outcome"`.
#[derive(Clone, Object)]
#[wire(request, tag = "user.define_outcome")]
#[non_exhaustive]
pub struct BetaManagedAgentsUserDefineOutcomeEventParams {
    /// What the agent should produce. This is the task specification.
    pub description: String,
    /// How to grade the outcome. Text or file reference.
    pub rubric: BetaManagedAgentsRubricParams,
    /// Eval→revision cycles before giving up. Default 3, max 20\.
    pub max_iterations: Nullable<i32>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsUserDefineOutcomeEventParams {
    /// Eval→revision cycles before giving up. Default 3, max 20\.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn max_iterations(mut self, value: impl crate::IntoNullable<i32>) -> Self {
        self.max_iterations = value.into();
        self
    }
}

/// A builder for [`BetaManagedAgentsUserDefineOutcomeEventParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `description`
/// - `rubric`
#[must_use]
pub struct BetaManagedAgentsUserDefineOutcomeEventParamsBuilder<_S>(
    BetaManagedAgentsUserDefineOutcomeEventParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum description {}

    #[derive(Debug)]
    pub enum rubric {}

    impl BetaManagedAgentsUserDefineOutcomeEventParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaManagedAgentsUserDefineOutcomeEventParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BetaManagedAgentsUserDefineOutcomeEventParamsBuilder<(Unset<description>, Unset<rubric>)>
        {
            let blank = Self {
                description: Wire::empty(),
                rubric: Wire::empty(),
                max_iterations: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaManagedAgentsUserDefineOutcomeEventParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaManagedAgentsUserDefineOutcomeEventParamsBuilder<(_S1, _S2)> {
    /// What the agent should produce. This is the task specification.
    #[inline]
    pub fn description(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsUserDefineOutcomeEventParamsBuilder<(Set, _S2)> {
        self.0.description = value.into();
        BetaManagedAgentsUserDefineOutcomeEventParamsBuilder(self.0, PhantomData)
    }

    /// How to grade the outcome. Text or file reference.
    #[inline]
    pub fn rubric(
        mut self,
        value: impl Into<BetaManagedAgentsRubricParams>,
    ) -> BetaManagedAgentsUserDefineOutcomeEventParamsBuilder<(_S1, Set)> {
        self.0.rubric = value.into();
        BetaManagedAgentsUserDefineOutcomeEventParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaManagedAgentsUserDefineOutcomeEventParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaManagedAgentsUserDefineOutcomeEventParamsBuilder<_S> {
    /// Eval→revision cycles before giving up. Default 3, max 20\.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn max_iterations(mut self, value: impl crate::IntoNullable<i32>) -> Self {
        self.0 = self.0.max_iterations(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaManagedAgentsUserDefineOutcomeEventParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaManagedAgentsUserDefineOutcomeEventParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaManagedAgentsUserDefineOutcomeEventParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaManagedAgentsUserDefineOutcomeEventParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// An interrupt event that pauses agent execution and returns control to the user.
///
/// On the wire: a JSON object with `"type": "user.interrupt"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "user.interrupt")]
#[non_exhaustive]
pub struct BetaManagedAgentsUserInterruptEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Timestamp when the interrupt was processed.
    pub processed_at: Option<Timestamp>,
    /// If absent, interrupts every non-archived thread in a multiagent session (or the primary alone
    /// in a single-agent session). If present, interrupts only the named thread.
    pub session_thread_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Parameters for sending an interrupt to pause the agent.
///
/// On the wire: a JSON object with `"type": "user.interrupt"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "user.interrupt")]
#[non_exhaustive]
pub struct BetaManagedAgentsUserInterruptEventParams {
    /// If absent, interrupts every non-archived thread in a multiagent session (or the primary alone
    /// in a single-agent session). If present, interrupts only the named thread.
    pub session_thread_id: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsUserInterruptEventParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// If absent, interrupts every non-archived thread in a multiagent session (or the primary alone
    /// in a single-agent session). If present, interrupts only the named thread.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn session_thread_id(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.session_thread_id = value.into();
        self
    }
}

/// An event that approves or denies the agent's pending request to read a skill from an MCP server.
///
/// On the wire: a JSON object with `"type": "user.mcp_skill_confirmation"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "user.mcp_skill_confirmation")]
#[non_exhaustive]
pub struct BetaManagedAgentsUserMcpSkillConfirmationEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Whether the read was allowed or denied.
    #[wire(lazy)]
    pub decision: BetaManagedAgentsMcpSkillDecision,
    /// The id of the `agent.mcp_skill_read` event this confirmation answers. That event has `evaluated_permission` `ask`.
    pub mcp_skill_read_id: String,
    /// Timestamp when the confirmation was processed. Null while it is queued.
    pub processed_at: Option<Timestamp>,
    /// The subagent thread this confirmation was routed to. Null when it was routed to the primary thread.
    #[wire(required)]
    pub session_thread_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Parameters for approving or denying a pending request to read a skill. If that request has a `skill_version`,
/// the approval covers every file in that version for this session. The approval expires if the MCP server
/// is removed or its `url` or `skills` field changes. It can also expire once the session has many newer approvals.
///
/// On the wire: a JSON object with `"type": "user.mcp_skill_confirmation"`.
#[derive(Clone, Object)]
#[wire(request, tag = "user.mcp_skill_confirmation")]
#[non_exhaustive]
pub struct BetaManagedAgentsUserMcpSkillConfirmationEventParams {
    /// Whether to allow or deny the read.
    pub decision: BetaManagedAgentsMcpSkillDecisionParams,
    /// The id of the `agent.mcp_skill_read` event this confirmation answers. That event has `evaluated_permission` `ask`.
    pub mcp_skill_read_id: String,
    pub(crate) rest: Rest,
}

/// A builder for [`BetaManagedAgentsUserMcpSkillConfirmationEventParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `mcp_skill_read_id`
/// - `decision`
#[must_use]
pub struct BetaManagedAgentsUserMcpSkillConfirmationEventParamsBuilder<_S>(
    BetaManagedAgentsUserMcpSkillConfirmationEventParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum mcp_skill_read_id {}

    #[derive(Debug)]
    pub enum decision {}

    impl BetaManagedAgentsUserMcpSkillConfirmationEventParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaManagedAgentsUserMcpSkillConfirmationEventParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaManagedAgentsUserMcpSkillConfirmationEventParamsBuilder<(
            Unset<mcp_skill_read_id>,
            Unset<decision>,
        )> {
            let blank = Self {
                decision: Wire::empty(),
                mcp_skill_read_id: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaManagedAgentsUserMcpSkillConfirmationEventParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaManagedAgentsUserMcpSkillConfirmationEventParamsBuilder<(_S1, _S2)> {
    /// Whether to allow or deny the read.
    #[inline]
    pub fn decision(
        mut self,
        value: impl Into<BetaManagedAgentsMcpSkillDecisionParams>,
    ) -> BetaManagedAgentsUserMcpSkillConfirmationEventParamsBuilder<(_S1, Set)> {
        self.0.decision = value.into();
        BetaManagedAgentsUserMcpSkillConfirmationEventParamsBuilder(self.0, PhantomData)
    }

    /// The id of the `agent.mcp_skill_read` event this confirmation answers. That event has `evaluated_permission` `ask`.
    #[inline]
    pub fn mcp_skill_read_id(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsUserMcpSkillConfirmationEventParamsBuilder<(Set, _S2)> {
        self.0.mcp_skill_read_id = value.into();
        BetaManagedAgentsUserMcpSkillConfirmationEventParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaManagedAgentsUserMcpSkillConfirmationEventParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaManagedAgentsUserMcpSkillConfirmationEventParamsBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaManagedAgentsUserMcpSkillConfirmationEventParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaManagedAgentsUserMcpSkillConfirmationEventParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaManagedAgentsUserMcpSkillConfirmationEventParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaManagedAgentsUserMcpSkillConfirmationEventParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// A user message event in the session conversation.
///
/// On the wire: a JSON object with `"type": "user.message"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "user.message")]
#[non_exhaustive]
pub struct BetaManagedAgentsUserMessageEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Array of content blocks comprising the user message.
    #[wire(lazy)]
    pub content: Vec<BetaManagedAgentsUserContentBlock>,
    /// Timestamp when the agent finished processing this message.
    pub processed_at: Option<Timestamp>,
    pub(crate) rest: Rest,
}

/// Parameters for sending a user message to the session.
///
/// On the wire: a JSON object with `"type": "user.message"`.
#[derive(Clone, Object)]
#[wire(request, tag = "user.message")]
#[non_exhaustive]
pub struct BetaManagedAgentsUserMessageEventParams {
    /// Array of content blocks for the user message.
    pub content: Vec<BetaManagedAgentsUserContentBlock>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsUserMessageEventParams {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(content: impl crate::types::TextOrList<BetaManagedAgentsUserContentBlock>) -> Self {
        Self {
            content: content.into_list(),
            rest: Rest::NONE,
        }
    }

    /// Appends to [`content`](field@Self::content).
    #[must_use]
    pub fn add_content(mut self, value: impl Into<BetaManagedAgentsUserContentBlock>) -> Self {
        self.content.push(value.into());
        self
    }
}

/// A tool confirmation event that approves or denies a pending tool execution.
///
/// On the wire: a JSON object with `"type": "user.tool_confirmation"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "user.tool_confirmation")]
#[non_exhaustive]
pub struct BetaManagedAgentsUserToolConfirmationEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// The confirmation result: 'allow' or 'deny'.
    pub result: BetaManagedAgentsUserToolConfirmationResult,
    /// The id of the `agent.tool_use`, `agent.mcp_tool_use` or `agent.custom_tool_use` event this confirmation
    /// answers. That event has `evaluated_permission` `ask`. A `session.status_idle` [event's](https://platform.claude.com/docs/en/api/beta/sessions/events/list#beta_managed_agents_session_requires_action.event_ids)
    /// `stop_reason.event_ids` field can also list the id, but that event can come much later, or never.
    pub tool_use_id: String,
    /// Optional message providing context for a 'deny' decision. Only allowed when result is 'deny'.
    pub deny_message: Option<String>,
    /// Timestamp when the confirmation was processed.
    pub processed_at: Option<Timestamp>,
    /// Set by the server to the subagent thread this confirmation was routed to. Omitted when it was
    /// routed to the primary thread.
    pub session_thread_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Parameters for confirming or denying a tool execution request.
///
/// On the wire: a JSON object with `"type": "user.tool_confirmation"`.
#[derive(Clone, Object)]
#[wire(request, tag = "user.tool_confirmation")]
#[non_exhaustive]
pub struct BetaManagedAgentsUserToolConfirmationEventParams {
    /// The confirmation result: 'allow' or 'deny'.
    pub result: BetaManagedAgentsUserToolConfirmationResult,
    /// The id of the `agent.tool_use`, `agent.mcp_tool_use` or `agent.custom_tool_use` event this confirmation
    /// answers. That event has `evaluated_permission` `ask`. Answer as soon as it arrives. A `session.status_idle`
    /// [event's](https://platform.claude.com/docs/en/api/beta/sessions/events/list#beta_managed_agents_session_requires_action.event_ids)
    /// `stop_reason.event_ids` field can also list the id, but that event can come much later, or never.
    pub tool_use_id: String,
    /// Optional message providing context for a 'deny' decision. Only allowed when result is 'deny'.
    pub deny_message: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsUserToolConfirmationEventParams {
    /// Optional message providing context for a 'deny' decision. Only allowed when result is 'deny'.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn deny_message(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.deny_message = value.into();
        self
    }
}

/// A builder for [`BetaManagedAgentsUserToolConfirmationEventParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `tool_use_id`
/// - `result`
#[must_use]
pub struct BetaManagedAgentsUserToolConfirmationEventParamsBuilder<_S>(
    BetaManagedAgentsUserToolConfirmationEventParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum tool_use_id {}

    #[derive(Debug)]
    pub enum result {}

    impl BetaManagedAgentsUserToolConfirmationEventParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaManagedAgentsUserToolConfirmationEventParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaManagedAgentsUserToolConfirmationEventParamsBuilder<(
            Unset<tool_use_id>,
            Unset<result>,
        )> {
            let blank = Self {
                result: Wire::empty(),
                tool_use_id: Wire::empty(),
                deny_message: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaManagedAgentsUserToolConfirmationEventParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaManagedAgentsUserToolConfirmationEventParamsBuilder<(_S1, _S2)> {
    /// The confirmation result: 'allow' or 'deny'.
    #[inline]
    pub fn result(
        mut self,
        value: impl Into<BetaManagedAgentsUserToolConfirmationResult>,
    ) -> BetaManagedAgentsUserToolConfirmationEventParamsBuilder<(_S1, Set)> {
        self.0.result = value.into();
        BetaManagedAgentsUserToolConfirmationEventParamsBuilder(self.0, PhantomData)
    }

    /// The id of the `agent.tool_use`, `agent.mcp_tool_use` or `agent.custom_tool_use` event this confirmation
    /// answers. That event has `evaluated_permission` `ask`. Answer as soon as it arrives. A `session.status_idle`
    /// [event's](https://platform.claude.com/docs/en/api/beta/sessions/events/list#beta_managed_agents_session_requires_action.event_ids)
    /// `stop_reason.event_ids` field can also list the id, but that event can come much later, or never.
    #[inline]
    pub fn tool_use_id(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsUserToolConfirmationEventParamsBuilder<(Set, _S2)> {
        self.0.tool_use_id = value.into();
        BetaManagedAgentsUserToolConfirmationEventParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaManagedAgentsUserToolConfirmationEventParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaManagedAgentsUserToolConfirmationEventParamsBuilder<_S> {
    /// Optional message providing context for a 'deny' decision. Only allowed when result is 'deny'.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn deny_message(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.deny_message(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaManagedAgentsUserToolConfirmationEventParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaManagedAgentsUserToolConfirmationEventParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaManagedAgentsUserToolConfirmationEventParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaManagedAgentsUserToolConfirmationEventParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// The type of the [`BetaManagedAgentsUserToolConfirmationEvent::result`], [`BetaManagedAgentsUserToolConfirmationEventParams::result`],
/// and [`BetaManagedAgentsBedrockUserToolConfirmationEvent::result`] fields.
///
/// [`BetaManagedAgentsUserToolConfirmationEvent::result`]: field@crate::types::beta::sessions::events::BetaManagedAgentsUserToolConfirmationEvent::result
/// [`BetaManagedAgentsUserToolConfirmationEventParams::result`]: field@crate::types::beta::sessions::events::BetaManagedAgentsUserToolConfirmationEventParams::result
/// [`BetaManagedAgentsBedrockUserToolConfirmationEvent::result`]: field@crate::types::beta::bedrock::sessions::events::BetaManagedAgentsBedrockUserToolConfirmationEvent::result
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaManagedAgentsUserToolConfirmationResult {
    /// Wire value: `allow`.
    Allow,
    /// Wire value: `deny`.
    Deny,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaManagedAgentsUserToolConfirmationResult {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Allow => "allow",
            Self::Deny => "deny",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["allow", "deny"]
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
            "deny" => Some(Self::Deny),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaManagedAgentsUserToolConfirmationResult {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaManagedAgentsUserToolConfirmationResult {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaManagedAgentsUserToolConfirmationResult {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaManagedAgentsUserToolConfirmationResult {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaManagedAgentsUserToolConfirmationResult {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaManagedAgentsUserToolConfirmationResult {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Parameters for providing the result of an agent-toolset tool execution. Only valid on `self_hosted`
/// environments, where sandbox-routed tools are executed by the client rather than the server.
///
/// On the wire: a JSON object with `"type": "user.tool_result"`.
#[derive(Clone, Object)]
#[wire(request, tag = "user.tool_result")]
#[non_exhaustive]
pub struct BetaManagedAgentsUserToolResultEventParams {
    /// The id of the `agent.tool_use` event this result corresponds to, which can be found in the last
    /// `session.status_idle` [event's](https://platform.claude.com/docs/en/api/beta/sessions/events/list#beta_managed_agents_session_requires_action.event_ids)
    /// `stop_reason.event_ids` field. If the session has `async_tools` enabled, the session may never
    /// enter the idle state, so watch for `agent.tool_use` events and not session status. Run a call
    /// only if its `evaluated_permission` is `allow`, or after a `user.tool_confirmation` allows it.
    pub tool_use_id: String,
    /// The result content returned by the tool.
    pub content: Option<Vec<BetaManagedAgentsToolResultContentBlock>>,
    /// Whether the tool execution resulted in an error.
    pub is_error: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsUserToolResultEventParams {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(tool_use_id: impl Into<String>) -> Self {
        Self {
            tool_use_id: tool_use_id.into(),
            content: None,
            is_error: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Appends to [`content`](field@Self::content).
    #[must_use]
    pub fn add_content(
        mut self,
        value: impl Into<BetaManagedAgentsToolResultContentBlock>,
    ) -> Self {
        self.content.get_or_insert_default().push(value.into());
        self
    }

    /// The result content returned by the tool.
    #[must_use]
    pub fn content(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsToolResultContentBlock>>,
    ) -> Self {
        self.content = value.into_option();
        self
    }

    /// Whether the tool execution resulted in an error.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn is_error(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.is_error = value.into();
        self
    }
}

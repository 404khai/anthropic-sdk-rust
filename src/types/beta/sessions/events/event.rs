// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Union type for event parameters that can be sent to a session.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsEventParams {
    /// Parameters for sending a user message to the session.
    ///
    /// `"type": "user.message"`
    #[doc(alias = "user.message")]
    #[wire("user.message")]
    UserMessage(BetaManagedAgentsUserMessageEventParams),
    /// Parameters for sending an interrupt to pause the agent.
    ///
    /// `"type": "user.interrupt"`
    #[doc(alias = "user.interrupt")]
    #[wire("user.interrupt")]
    UserInterrupt(BetaManagedAgentsUserInterruptEventParams),
    /// Parameters for confirming or denying a tool execution request.
    ///
    /// `"type": "user.tool_confirmation"`
    #[doc(alias = "user.tool_confirmation")]
    #[wire("user.tool_confirmation")]
    UserToolConfirmation(BetaManagedAgentsUserToolConfirmationEventParams),
    /// Parameters for providing the result of a custom tool execution.
    ///
    /// `"type": "user.custom_tool_result"`
    #[doc(alias = "user.custom_tool_result")]
    #[wire("user.custom_tool_result")]
    UserCustomToolResult(BetaManagedAgentsUserCustomToolResultEventParams),
    /// Parameters for defining an outcome the agent should work toward. The agent begins work on receipt.
    ///
    /// `"type": "user.define_outcome"`
    #[doc(alias = "user.define_outcome")]
    #[wire("user.define_outcome")]
    UserDefineOutcome(BetaManagedAgentsUserDefineOutcomeEventParams),
    /// Parameters for providing the result of an agent-toolset tool execution. Only valid on `self_hosted`
    /// environments, where sandbox-routed tools are executed by the client rather than the server.
    ///
    /// `"type": "user.tool_result"`
    #[doc(alias = "user.tool_result")]
    #[wire("user.tool_result")]
    UserToolResult(BetaManagedAgentsUserToolResultEventParams),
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
    /// Parameters for approving or denying a pending request to read a skill. If that request has a `skill_version`,
    /// the approval covers every file in that version for this session. The approval expires if the
    /// MCP server is removed or its `url` or `skills` field changes. It can also expire once the session
    /// has many newer approvals.
    ///
    /// `"type": "user.mcp_skill_confirmation"`
    #[doc(alias = "user.mcp_skill_confirmation")]
    #[wire("user.mcp_skill_confirmation")]
    UserMcpSkillConfirmation(BetaManagedAgentsUserMcpSkillConfirmationEventParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsEventParams {
    /// Creates a value whose `type` field is `user.message`.
    ///
    /// Parameters for sending a user message to the session.
    #[must_use]
    pub fn user_message(
        content: impl crate::types::TextOrList<BetaManagedAgentsUserContentBlock>,
    ) -> Self {
        Self::UserMessage(BetaManagedAgentsUserMessageEventParams::new(content))
    }

    /// Creates a value whose `type` field is `user.interrupt`.
    ///
    /// Parameters for sending an interrupt to pause the agent.
    #[must_use]
    #[inline]
    pub fn user_interrupt() -> Self {
        Self::UserInterrupt(BetaManagedAgentsUserInterruptEventParams::new())
    }

    /// Creates a value whose `type` field is `user.tool_confirmation`.
    ///
    /// Parameters for confirming or denying a tool execution request.
    #[must_use]
    pub fn user_tool_confirmation(
        tool_use_id: impl Into<String>,
        result: impl Into<BetaManagedAgentsUserToolConfirmationResult>,
    ) -> Self {
        Self::UserToolConfirmation(
            BetaManagedAgentsUserToolConfirmationEventParams::builder()
                .tool_use_id(tool_use_id)
                .result(result)
                .build(),
        )
    }

    /// Creates a value whose `type` field is `user.custom_tool_result`.
    ///
    /// Parameters for providing the result of a custom tool execution.
    #[must_use]
    pub fn user_custom_tool_result(
        custom_tool_use_id: impl Into<String>,
        content: impl crate::IntoOption<Vec<BetaManagedAgentsToolResultContentBlock>>,
    ) -> Self {
        Self::UserCustomToolResult(
            BetaManagedAgentsUserCustomToolResultEventParams::new(custom_tool_use_id)
                .content(content),
        )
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

    /// Creates a value whose `type` field is `user.tool_result`.
    ///
    /// Parameters for providing the result of an agent-toolset tool execution. Only valid on `self_hosted`
    /// environments, where sandbox-routed tools are executed by the client rather than the server.
    #[must_use]
    pub fn user_tool_result(
        tool_use_id: impl Into<String>,
        content: impl crate::IntoOption<Vec<BetaManagedAgentsToolResultContentBlock>>,
    ) -> Self {
        Self::UserToolResult(
            BetaManagedAgentsUserToolResultEventParams::new(tool_use_id).content(content),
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

    /// Creates a value whose `type` field is `user.mcp_skill_confirmation`.
    ///
    /// Parameters for approving or denying a pending request to read a skill. If that request has a `skill_version`,
    /// the approval covers every file in that version for this session. The approval expires if the
    /// MCP server is removed or its `url` or `skills` field changes. It can also expire once the session
    /// has many newer approvals.
    #[must_use]
    pub fn user_mcp_skill_confirmation(
        mcp_skill_read_id: impl Into<String>,
        decision: impl Into<BetaManagedAgentsMcpSkillDecisionParams>,
    ) -> Self {
        Self::UserMcpSkillConfirmation(
            BetaManagedAgentsUserMcpSkillConfirmationEventParams::builder()
                .mcp_skill_read_id(mcp_skill_read_id)
                .decision(decision)
                .build(),
        )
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
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn is_error(&self) -> Option<bool> {
        match self {
            Self::UserCustomToolResult(value) => value.is_error.into_option(),
            Self::UserToolResult(value) => value.is_error.into_option(),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["is_error"]),
            _ => None,
        }
    }
}

impl From<BetaManagedAgentsUserMessageEventParams> for BetaManagedAgentsEventParams {
    #[inline]
    fn from(value: BetaManagedAgentsUserMessageEventParams) -> Self {
        Self::UserMessage(value)
    }
}

impl From<BetaManagedAgentsUserInterruptEventParams> for BetaManagedAgentsEventParams {
    #[inline]
    fn from(value: BetaManagedAgentsUserInterruptEventParams) -> Self {
        Self::UserInterrupt(value)
    }
}

impl From<BetaManagedAgentsUserToolConfirmationEventParams> for BetaManagedAgentsEventParams {
    #[inline]
    fn from(value: BetaManagedAgentsUserToolConfirmationEventParams) -> Self {
        Self::UserToolConfirmation(value)
    }
}

impl From<BetaManagedAgentsUserCustomToolResultEventParams> for BetaManagedAgentsEventParams {
    #[inline]
    fn from(value: BetaManagedAgentsUserCustomToolResultEventParams) -> Self {
        Self::UserCustomToolResult(value)
    }
}

impl From<BetaManagedAgentsUserDefineOutcomeEventParams> for BetaManagedAgentsEventParams {
    #[inline]
    fn from(value: BetaManagedAgentsUserDefineOutcomeEventParams) -> Self {
        Self::UserDefineOutcome(value)
    }
}

impl From<BetaManagedAgentsUserToolResultEventParams> for BetaManagedAgentsEventParams {
    #[inline]
    fn from(value: BetaManagedAgentsUserToolResultEventParams) -> Self {
        Self::UserToolResult(value)
    }
}

impl From<BetaManagedAgentsSystemMessageEventParams> for BetaManagedAgentsEventParams {
    #[inline]
    fn from(value: BetaManagedAgentsSystemMessageEventParams) -> Self {
        Self::SystemMessage(value)
    }
}

impl From<BetaManagedAgentsUserMcpSkillConfirmationEventParams> for BetaManagedAgentsEventParams {
    #[inline]
    fn from(value: BetaManagedAgentsUserMcpSkillConfirmationEventParams) -> Self {
        Self::UserMcpSkillConfirmation(value)
    }
}

impl TryFrom<Value> for BetaManagedAgentsEventParams {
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

/// Parameters for [`Events::list`](crate::resources::beta::sessions::events::Events::list).
///
/// `session_id` is the only required value, so the method also accepts it alone: `list("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct EventListParams {
    /// The `session_id` field.
    pub session_id: String,
    /// Return events created after this time (exclusive). Compared against the event's `processed_at` value.
    ///
    /// Sent as the `created_at[gt]` query parameter.
    pub created_at_gt: Option<Timestamp>,
    /// Return events created at or after this time (inclusive). Compared against the event's `processed_at` value.
    ///
    /// Sent as the `created_at[gte]` query parameter.
    pub created_at_gte: Option<Timestamp>,
    /// Return events created before this time (exclusive). Compared against the event's `processed_at` value.
    ///
    /// Sent as the `created_at[lt]` query parameter.
    pub created_at_lt: Option<Timestamp>,
    /// Return events created at or before this time (inclusive). Compared against the event's `processed_at` value.
    ///
    /// Sent as the `created_at[lte]` query parameter.
    pub created_at_lte: Option<Timestamp>,
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// Sort direction for results, ordered by the event's `processed_at`. Defaults to `asc` (chronological).
    ///
    /// Sent as the `order` query parameter.
    pub order: Option<BetaManagedAgentsListOrder>,
    /// Opaque pagination cursor from a previous response's `next_page`.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Filter by event type. Values match the `type` field on returned events (for example, `user.message`
    /// or `agent.tool_use`). Omit to return all event types.
    ///
    /// Sent as the `types[]` query parameter, once for each item.
    pub types: Option<Vec<BetaManagedAgentsSessionEventType>>,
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

impl EventListParams {
    /// Creates the params from the required `session_id`.
    #[must_use]
    pub fn new(session_id: impl Into<String>) -> Self {
        Self {
            session_id: session_id.into(),
            created_at_gt: None,
            created_at_gte: None,
            created_at_lt: None,
            created_at_lte: None,
            limit: None,
            order: None,
            page: None,
            types: None,
            betas: None,
            workspace_id: None,
        }
    }

    /// Return events created after this time (exclusive). Compared against the event's `processed_at` value.
    #[must_use]
    pub fn created_at_gt(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_gt = value.into_option();
        self
    }

    /// Return events created at or after this time (inclusive). Compared against the event's `processed_at` value.
    #[must_use]
    pub fn created_at_gte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_gte = value.into_option();
        self
    }

    /// Return events created before this time (exclusive). Compared against the event's `processed_at` value.
    #[must_use]
    pub fn created_at_lt(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_lt = value.into_option();
        self
    }

    /// Return events created at or before this time (inclusive). Compared against the event's `processed_at` value.
    #[must_use]
    pub fn created_at_lte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_lte = value.into_option();
        self
    }

    /// Sets [`limit`](field@Self::limit).
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Sort direction for results, ordered by the event's `processed_at`. Defaults to `asc` (chronological).
    #[must_use]
    pub fn order(mut self, value: impl crate::IntoOption<BetaManagedAgentsListOrder>) -> Self {
        self.order = value.into_option();
        self
    }

    /// Opaque pagination cursor from a previous response's `next_page`.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Filter by event type. Values match the `type` field on returned events (for example, `user.message`
    /// or `agent.tool_use`). Omit to return all event types.
    #[must_use]
    pub fn types(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsSessionEventType>>,
    ) -> Self {
        self.types = value.into_option();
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

    /// Appends to [`types`](field@Self::types).
    #[must_use]
    pub fn add_type(mut self, value: impl Into<BetaManagedAgentsSessionEventType>) -> Self {
        self.types.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<EventListParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<EventListParams> {
        EventListParams::new(self)
    }
}

impl IntoParams<EventListParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<EventListParams> {
        EventListParams::new(self)
    }
}

impl IntoParams<EventListParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<EventListParams> {
        EventListParams::new(self)
    }
}

/// Parameters for [`Events::send`](crate::resources::beta::sessions::events::Events::send).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct EventSendParams {
    /// The `session_id` field.
    #[wire(beside)]
    pub session_id: String,
    /// Events to send to the `session`.
    pub events: Vec<BetaManagedAgentsEventParams>,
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

impl EventSendParams {
    /// Events to send to the `session`.
    #[must_use]
    pub fn events(mut self, value: impl IntoIterator<Item = BetaManagedAgentsEventParams>) -> Self {
        self.events = value.into_iter().collect();
        self.rest.reset(Self::SHAPE, "events");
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

    /// Appends to [`events`](field@Self::events).
    #[must_use]
    pub fn add_event(mut self, value: impl Into<BetaManagedAgentsEventParams>) -> Self {
        self.events.push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// A builder for [`EventSendParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `session_id`
/// - `events`
#[must_use]
pub struct EventSendParamsBuilder<_S>(EventSendParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum session_id {}

    #[derive(Debug)]
    pub enum events {}

    impl EventSendParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](EventSendParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> EventSendParamsBuilder<(Unset<session_id>, Unset<events>)> {
            let blank = Self {
                session_id: Wire::empty(),
                events: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
                rest: Rest::NONE,
            };
            EventSendParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> EventSendParamsBuilder<(_S1, _S2)> {
    /// Sets [`session_id`](field@EventSendParams::session_id).
    #[inline]
    pub fn session_id(mut self, value: impl Into<String>) -> EventSendParamsBuilder<(Set, _S2)> {
        self.0.session_id = value.into();
        EventSendParamsBuilder(self.0, PhantomData)
    }

    /// Events to send to the `session`.
    #[inline]
    pub fn events(
        mut self,
        value: impl IntoIterator<Item = BetaManagedAgentsEventParams>,
    ) -> EventSendParamsBuilder<(_S1, Set)> {
        self.0 = self.0.events(value);
        EventSendParamsBuilder(self.0, PhantomData)
    }

    /// Appends to [`events`](field@EventSendParams::events).
    #[inline]
    pub fn add_event(
        mut self,
        value: impl Into<BetaManagedAgentsEventParams>,
    ) -> EventSendParamsBuilder<(_S1, Set)> {
        self.0 = self.0.add_event(value);
        EventSendParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> EventSendParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> EventSendParamsBuilder<_S> {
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

    /// Appends to [`betas`](field@EventSendParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`EventSendParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for EventSendParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for EventSendParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("EventSendParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Events::stream`](crate::resources::beta::sessions::events::Events::stream).
///
/// `session_id` is the only required value, so the method also accepts it alone: `stream("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct EventStreamParams {
    /// The `session_id` field.
    pub session_id: String,
    /// When set, this connection also receives streaming deltas (`event_start`, `event_delta`) while
    /// an event is being produced, before the event itself arrives. Deltas are best-effort; when the
    /// final event is produced it carries the complete content. A model request that ends early (an
    /// error or interrupt) produces no final event — its terminal `span.model_request_end` closes the
    /// preview. Accepts one or more event types to preview and may be repeated: `agent.message` streams
    /// `content_delta` fragments; `agent.thinking` is start-only — a signal that the agent has begun
    /// extended thinking, concluded by the `agent.thinking` event itself. Only previews of the requested
    /// event types are sent.
    ///
    /// Sent as the `event_deltas[]` query parameter, once for each item.
    pub event_deltas: Option<Vec<BetaManagedAgentsDeltaType>>,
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

impl EventStreamParams {
    /// Creates the params from the required `session_id`.
    #[must_use]
    pub fn new(session_id: impl Into<String>) -> Self {
        Self {
            session_id: session_id.into(),
            event_deltas: None,
            betas: None,
            workspace_id: None,
        }
    }

    /// When set, this connection also receives streaming deltas (`event_start`, `event_delta`) while
    /// an event is being produced, before the event itself arrives. Deltas are best-effort; when the
    /// final event is produced it carries the complete content. A model request that ends early (an
    /// error or interrupt) produces no final event — its terminal `span.model_request_end` closes the
    /// preview. Accepts one or more event types to preview and may be repeated: `agent.message` streams
    /// `content_delta` fragments; `agent.thinking` is start-only — a signal that the agent has begun
    /// extended thinking, concluded by the `agent.thinking` event itself. Only previews of the requested
    /// event types are sent.
    #[must_use]
    pub fn event_deltas(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsDeltaType>>,
    ) -> Self {
        self.event_deltas = value.into_option();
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

    /// Appends to [`event_deltas`](field@Self::event_deltas).
    #[must_use]
    pub fn add_event_delta(mut self, value: impl Into<BetaManagedAgentsDeltaType>) -> Self {
        self.event_deltas.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<EventStreamParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<EventStreamParams> {
        EventStreamParams::new(self)
    }
}

impl IntoParams<EventStreamParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<EventStreamParams> {
        EventStreamParams::new(self)
    }
}

impl IntoParams<EventStreamParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<EventStreamParams> {
        EventStreamParams::new(self)
    }
}

impl EventListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/sessions/{}/events",
            crate::dispatch::path_segment("session_id", &self.session_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.sessions.events.list",
                    "/v1/sessions/{session_id}/events",
                )
                .query(&[
                    "created_at[gt]",
                    "created_at[gte]",
                    "created_at[lt]",
                    "created_at[lte]",
                    "limit",
                    "order",
                    "page",
                    "types",
                ])
                .path_ids(&["anthropic.session.id"])
            },
            http::Method::GET,
            path,
        )
        .query("created_at[gt]", &self.created_at_gt)
        .query("created_at[gte]", &self.created_at_gte)
        .query("created_at[lt]", &self.created_at_lt)
        .query("created_at[lte]", &self.created_at_lte)
        .query("limit", &self.limit)
        .query("order", &self.order)
        .query("page", &self.page)
        .query("types", &self.types)
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl EventSendParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/sessions/{}/events",
            crate::dispatch::path_segment("session_id", &self.session_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.sessions.events.send",
                    "/v1/sessions/{session_id}/events",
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

impl EventStreamParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/sessions/{}/events/stream",
            crate::dispatch::path_segment("session_id", &self.session_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.sessions.events.stream",
                    "/v1/sessions/{session_id}/events/stream",
                )
                .query(&["event_deltas"])
                .path_ids(&["anthropic.session.id"])
            },
            http::Method::GET,
            path,
        )
        .query("event_deltas", &self.event_deltas)
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

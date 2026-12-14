// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Parameters for [`Events::list`](crate::resources::beta::bedrock::sessions::events::Events::list).
///
/// `session_id` is the only required value, so the method also accepts it alone: `list("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BedrockEventListParams {
    /// Session ID to list events for.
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
    /// Maximum results per page. Default 1000, maximum 1000\.
    ///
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
    /// or `agent.tool_use`). Omit to return all event types. If the service does not support MCP elicitation,
    /// a request that names `agent.mcp_elicitation` or `user.mcp_elicitation_response` fails with a 400
    /// error. Send the request again without those types.
    ///
    /// Sent as the `types[]` query parameter, once for each item.
    pub types: Option<Vec<BetaManagedAgentsBedrockSessionEventType>>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl BedrockEventListParams {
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

    /// Maximum results per page. Default 1000, maximum 1000\.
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
    /// or `agent.tool_use`). Omit to return all event types. If the service does not support MCP elicitation,
    /// a request that names `agent.mcp_elicitation` or `user.mcp_elicitation_response` fails with a 400
    /// error. Send the request again without those types.
    #[must_use]
    pub fn types(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsBedrockSessionEventType>>,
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

    /// Appends to [`types`](field@Self::types).
    #[must_use]
    pub fn add_type(mut self, value: impl Into<BetaManagedAgentsBedrockSessionEventType>) -> Self {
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

impl IntoParams<BedrockEventListParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockEventListParams> {
        BedrockEventListParams::new(self)
    }
}

impl IntoParams<BedrockEventListParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockEventListParams> {
        BedrockEventListParams::new(self)
    }
}

impl IntoParams<BedrockEventListParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockEventListParams> {
        BedrockEventListParams::new(self)
    }
}

/// Parameters for [`Events::send`](crate::resources::beta::bedrock::sessions::events::Events::send).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct BedrockEventSendParams {
    /// Session ID to send events to.
    #[wire(beside)]
    pub session_id: String,
    /// Events to send to the `session`, applied in order. Maximum 1000 events.
    pub events: Vec<BetaManagedAgentsBedrockEventParams>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl BedrockEventSendParams {
    /// Events to send to the `session`, applied in order. Maximum 1000 events.
    #[must_use]
    pub fn events(
        mut self,
        value: impl IntoIterator<Item = BetaManagedAgentsBedrockEventParams>,
    ) -> Self {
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

    /// Appends to [`events`](field@Self::events).
    #[must_use]
    pub fn add_event(mut self, value: impl Into<BetaManagedAgentsBedrockEventParams>) -> Self {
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

/// A builder for [`BedrockEventSendParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `session_id`
/// - `events`
#[must_use]
pub struct BedrockEventSendParamsBuilder<_S>(BedrockEventSendParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum session_id {}

    #[derive(Debug)]
    pub enum events {}

    impl BedrockEventSendParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BedrockEventSendParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BedrockEventSendParamsBuilder<(Unset<session_id>, Unset<events>)> {
            let blank = Self {
                session_id: Wire::empty(),
                events: Wire::empty(),
                betas: Wire::empty(),
                rest: Rest::NONE,
            };
            BedrockEventSendParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BedrockEventSendParamsBuilder<(_S1, _S2)> {
    /// Sets [`session_id`](field@BedrockEventSendParams::session_id).
    #[inline]
    pub fn session_id(
        mut self,
        value: impl Into<String>,
    ) -> BedrockEventSendParamsBuilder<(Set, _S2)> {
        self.0.session_id = value.into();
        BedrockEventSendParamsBuilder(self.0, PhantomData)
    }

    /// Events to send to the `session`, applied in order. Maximum 1000 events.
    #[inline]
    pub fn events(
        mut self,
        value: impl IntoIterator<Item = BetaManagedAgentsBedrockEventParams>,
    ) -> BedrockEventSendParamsBuilder<(_S1, Set)> {
        self.0 = self.0.events(value);
        BedrockEventSendParamsBuilder(self.0, PhantomData)
    }

    /// Appends to [`events`](field@BedrockEventSendParams::events).
    #[inline]
    pub fn add_event(
        mut self,
        value: impl Into<BetaManagedAgentsBedrockEventParams>,
    ) -> BedrockEventSendParamsBuilder<(_S1, Set)> {
        self.0 = self.0.add_event(value);
        BedrockEventSendParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BedrockEventSendParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BedrockEventSendParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@BedrockEventSendParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`BedrockEventSendParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BedrockEventSendParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BedrockEventSendParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BedrockEventSendParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Events::stream`](crate::resources::beta::bedrock::sessions::events::Events::stream).
///
/// `session_id` is the only required value, so the method also accepts it alone: `stream("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BedrockEventStreamParams {
    /// Session ID to stream events from.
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
    pub event_deltas: Option<Vec<BetaManagedAgentsBedrockDeltaType>>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl BedrockEventStreamParams {
    /// Creates the params from the required `session_id`.
    #[must_use]
    pub fn new(session_id: impl Into<String>) -> Self {
        Self {
            session_id: session_id.into(),
            event_deltas: None,
            betas: None,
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
        value: impl crate::IntoOption<Vec<BetaManagedAgentsBedrockDeltaType>>,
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

    /// Appends to [`event_deltas`](field@Self::event_deltas).
    #[must_use]
    pub fn add_event_delta(mut self, value: impl Into<BetaManagedAgentsBedrockDeltaType>) -> Self {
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

impl IntoParams<BedrockEventStreamParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockEventStreamParams> {
        BedrockEventStreamParams::new(self)
    }
}

impl IntoParams<BedrockEventStreamParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockEventStreamParams> {
        BedrockEventStreamParams::new(self)
    }
}

impl IntoParams<BedrockEventStreamParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockEventStreamParams> {
        BedrockEventStreamParams::new(self)
    }
}

impl BedrockEventListParams {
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
        .qualifiers(&[("beta", "true"), ("bedrock", "true")]))
    }
}

impl BedrockEventSendParams {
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
        .qualifiers(&[("beta", "true"), ("bedrock", "true")])
        .json(self))
    }
}

impl BedrockEventStreamParams {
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
        .qualifiers(&[("beta", "true"), ("bedrock", "true")]))
    }
}

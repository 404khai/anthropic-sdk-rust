// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::marker::PhantomData;

use crate::{
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::beta::{AnthropicBeta, bedrock::sessions::BetaManagedAgentsBedrockDeltaType},
    wire::Wire,
};

/// Parameters for [`Events::list`](crate::resources::beta::bedrock::sessions::threads::events::Events::list).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BedrockEventListParams {
    /// Unique identifier of the session the thread belongs to.
    pub session_id: String,
    /// Thread ID to list events for.
    pub thread_id: String,
    /// Maximum results per page. Default 1000, maximum 1000\.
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

impl BedrockEventListParams {
    /// Maximum results per page. Default 1000, maximum 1000\.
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

/// A builder for [`BedrockEventListParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `session_id`
/// - `thread_id`
#[must_use]
pub struct BedrockEventListParamsBuilder<_S>(BedrockEventListParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum session_id {}

    #[derive(Debug)]
    pub enum thread_id {}

    impl BedrockEventListParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BedrockEventListParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BedrockEventListParamsBuilder<(Unset<session_id>, Unset<thread_id>)> {
            let blank = Self {
                session_id: Wire::empty(),
                thread_id: Wire::empty(),
                limit: Wire::empty(),
                page: Wire::empty(),
                betas: Wire::empty(),
            };
            BedrockEventListParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BedrockEventListParamsBuilder<(_S1, _S2)> {
    /// Sets [`session_id`](field@BedrockEventListParams::session_id).
    #[inline]
    pub fn session_id(
        mut self,
        value: impl Into<String>,
    ) -> BedrockEventListParamsBuilder<(Set, _S2)> {
        self.0.session_id = value.into();
        BedrockEventListParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`thread_id`](field@BedrockEventListParams::thread_id).
    #[inline]
    pub fn thread_id(
        mut self,
        value: impl Into<String>,
    ) -> BedrockEventListParamsBuilder<(_S1, Set)> {
        self.0.thread_id = value.into();
        BedrockEventListParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BedrockEventListParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BedrockEventListParamsBuilder<_S> {
    /// Maximum results per page. Default 1000, maximum 1000\.
    #[inline]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.0 = self.0.limit(value);
        self
    }

    /// Opaque pagination cursor from a previous response's `next_page`. Forward-only.
    #[inline]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.page(value);
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@BedrockEventListParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for BedrockEventListParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BedrockEventListParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BedrockEventListParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Events::stream`](crate::resources::beta::bedrock::sessions::threads::events::Events::stream).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BedrockEventStreamParams {
    /// Unique identifier of the session the thread belongs to.
    pub session_id: String,
    /// Thread ID to stream events from.
    pub thread_id: String,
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

/// A builder for [`BedrockEventStreamParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `session_id`
/// - `thread_id`
#[must_use]
pub struct BedrockEventStreamParamsBuilder<_S>(BedrockEventStreamParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum session_id {}

    #[derive(Debug)]
    pub enum thread_id {}

    impl BedrockEventStreamParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BedrockEventStreamParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BedrockEventStreamParamsBuilder<(Unset<session_id>, Unset<thread_id>)> {
            let blank = Self {
                session_id: Wire::empty(),
                thread_id: Wire::empty(),
                event_deltas: Wire::empty(),
                betas: Wire::empty(),
            };
            BedrockEventStreamParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BedrockEventStreamParamsBuilder<(_S1, _S2)> {
    /// Sets [`session_id`](field@BedrockEventStreamParams::session_id).
    #[inline]
    pub fn session_id(
        mut self,
        value: impl Into<String>,
    ) -> BedrockEventStreamParamsBuilder<(Set, _S2)> {
        self.0.session_id = value.into();
        BedrockEventStreamParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`thread_id`](field@BedrockEventStreamParams::thread_id).
    #[inline]
    pub fn thread_id(
        mut self,
        value: impl Into<String>,
    ) -> BedrockEventStreamParamsBuilder<(_S1, Set)> {
        self.0.thread_id = value.into();
        BedrockEventStreamParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BedrockEventStreamParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BedrockEventStreamParamsBuilder<_S> {
    /// When set, this connection also receives streaming deltas (`event_start`, `event_delta`) while
    /// an event is being produced, before the event itself arrives. Deltas are best-effort; when the
    /// final event is produced it carries the complete content. A model request that ends early (an
    /// error or interrupt) produces no final event — its terminal `span.model_request_end` closes the
    /// preview. Accepts one or more event types to preview and may be repeated: `agent.message` streams
    /// `content_delta` fragments; `agent.thinking` is start-only — a signal that the agent has begun
    /// extended thinking, concluded by the `agent.thinking` event itself. Only previews of the requested
    /// event types are sent.
    #[inline]
    pub fn event_deltas(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsBedrockDeltaType>>,
    ) -> Self {
        self.0 = self.0.event_deltas(value);
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`event_deltas`](field@BedrockEventStreamParams::event_deltas).
    #[inline]
    pub fn add_event_delta(mut self, value: impl Into<BetaManagedAgentsBedrockDeltaType>) -> Self {
        self.0 = self.0.add_event_delta(value);
        self
    }

    /// Appends to [`betas`](field@BedrockEventStreamParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for BedrockEventStreamParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BedrockEventStreamParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BedrockEventStreamParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl BedrockEventListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/sessions/{}/threads/{}/events",
            crate::dispatch::path_segment("session_id", &self.session_id)?,
            crate::dispatch::path_segment("thread_id", &self.thread_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.sessions.threads.events.list",
                    "/v1/sessions/{session_id}/threads/{thread_id}/events",
                )
                .query(&["limit", "page"])
                .path_ids(&["anthropic.session.id", "anthropic.session.thread.id"])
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

impl BedrockEventStreamParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/sessions/{}/threads/{}/stream",
            crate::dispatch::path_segment("session_id", &self.session_id)?,
            crate::dispatch::path_segment("thread_id", &self.thread_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.sessions.threads.events.stream",
                    "/v1/sessions/{session_id}/threads/{thread_id}/stream",
                )
                .query(&["event_deltas"])
                .path_ids(&["anthropic.session.id", "anthropic.session.thread.id"])
            },
            http::Method::GET,
            path,
        )
        .query("event_deltas", &self.event_deltas)
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .qualifiers(&[("beta", "true"), ("bedrock", "true")]))
    }
}

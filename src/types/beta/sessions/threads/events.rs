// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::marker::PhantomData;

use crate::{
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::beta::{AnthropicBeta, sessions::BetaManagedAgentsDeltaType},
    wire::Wire,
};

/// Parameters for [`Events::list`](crate::resources::beta::sessions::threads::events::Events::list).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct EventListParams {
    /// The `session_id` field.
    pub session_id: String,
    /// The `thread_id` field.
    pub thread_id: String,
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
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
    /// Sets [`limit`](field@Self::limit).
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Sets [`page`](field@Self::page).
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

/// A builder for [`EventListParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `session_id`
/// - `thread_id`
#[must_use]
pub struct EventListParamsBuilder<_S>(EventListParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum session_id {}

    #[derive(Debug)]
    pub enum thread_id {}

    impl EventListParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](EventListParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> EventListParamsBuilder<(Unset<session_id>, Unset<thread_id>)> {
            let blank = Self {
                session_id: Wire::empty(),
                thread_id: Wire::empty(),
                limit: Wire::empty(),
                page: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
            };
            EventListParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> EventListParamsBuilder<(_S1, _S2)> {
    /// Sets [`session_id`](field@EventListParams::session_id).
    #[inline]
    pub fn session_id(mut self, value: impl Into<String>) -> EventListParamsBuilder<(Set, _S2)> {
        self.0.session_id = value.into();
        EventListParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`thread_id`](field@EventListParams::thread_id).
    #[inline]
    pub fn thread_id(mut self, value: impl Into<String>) -> EventListParamsBuilder<(_S1, Set)> {
        self.0.thread_id = value.into();
        EventListParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> EventListParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> EventListParamsBuilder<_S> {
    /// Sets [`limit`](field@EventListParams::limit).
    #[inline]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.0 = self.0.limit(value);
        self
    }

    /// Sets [`page`](field@EventListParams::page).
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

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    #[inline]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.workspace_id(value);
        self
    }

    /// Appends to [`betas`](field@EventListParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for EventListParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for EventListParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("EventListParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Events::stream`](crate::resources::beta::sessions::threads::events::Events::stream).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct EventStreamParams {
    /// The `session_id` field.
    pub session_id: String,
    /// The `thread_id` field.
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

/// A builder for [`EventStreamParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `session_id`
/// - `thread_id`
#[must_use]
pub struct EventStreamParamsBuilder<_S>(EventStreamParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum session_id {}

    #[derive(Debug)]
    pub enum thread_id {}

    impl EventStreamParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](EventStreamParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> EventStreamParamsBuilder<(Unset<session_id>, Unset<thread_id>)> {
            let blank = Self {
                session_id: Wire::empty(),
                thread_id: Wire::empty(),
                event_deltas: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
            };
            EventStreamParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> EventStreamParamsBuilder<(_S1, _S2)> {
    /// Sets [`session_id`](field@EventStreamParams::session_id).
    #[inline]
    pub fn session_id(mut self, value: impl Into<String>) -> EventStreamParamsBuilder<(Set, _S2)> {
        self.0.session_id = value.into();
        EventStreamParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`thread_id`](field@EventStreamParams::thread_id).
    #[inline]
    pub fn thread_id(mut self, value: impl Into<String>) -> EventStreamParamsBuilder<(_S1, Set)> {
        self.0.thread_id = value.into();
        EventStreamParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> EventStreamParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> EventStreamParamsBuilder<_S> {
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
        value: impl crate::IntoOption<Vec<BetaManagedAgentsDeltaType>>,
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

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    #[inline]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.workspace_id(value);
        self
    }

    /// Appends to [`event_deltas`](field@EventStreamParams::event_deltas).
    #[inline]
    pub fn add_event_delta(mut self, value: impl Into<BetaManagedAgentsDeltaType>) -> Self {
        self.0 = self.0.add_event_delta(value);
        self
    }

    /// Appends to [`betas`](field@EventStreamParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for EventStreamParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for EventStreamParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("EventStreamParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl EventListParams {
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
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl EventStreamParams {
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
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

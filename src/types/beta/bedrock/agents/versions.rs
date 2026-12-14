// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{IntoParams, dispatch::RequestParts, types::beta::AnthropicBeta};

/// Parameters for [`Versions::list`](crate::resources::beta::bedrock::agents::versions::Versions::list).
///
/// `agent_id` is the only required value, so the method also accepts it alone: `list("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BedrockVersionListParams {
    /// Agent ID to list versions for.
    pub agent_id: String,
    /// Maximum results per page. Default 20, maximum 100\.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// Opaque pagination cursor.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl BedrockVersionListParams {
    /// Creates the params from the required `agent_id`.
    #[must_use]
    pub fn new(agent_id: impl Into<String>) -> Self {
        Self {
            agent_id: agent_id.into(),
            limit: None,
            page: None,
            betas: None,
        }
    }

    /// Maximum results per page. Default 20, maximum 100\.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Opaque pagination cursor.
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

impl IntoParams<BedrockVersionListParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockVersionListParams> {
        BedrockVersionListParams::new(self)
    }
}

impl IntoParams<BedrockVersionListParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockVersionListParams> {
        BedrockVersionListParams::new(self)
    }
}

impl IntoParams<BedrockVersionListParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockVersionListParams> {
        BedrockVersionListParams::new(self)
    }
}

impl BedrockVersionListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/agents/{}/versions",
            crate::dispatch::path_segment("agent_id", &self.agent_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.agents.versions.list",
                    "/v1/agents/{agent_id}/versions",
                )
                .query(&["limit", "page"])
                .path_ids(&["gen_ai.agent.id"])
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

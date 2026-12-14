// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::workspaces::rate_limits::{
        BetaWorkspaceRateLimit, RateLimitListParams, RateLimitUpdateParams,
    },
};

/// The `beta.organization.workspaces.rate_limits` resource.
///
/// This handle is returned by `client.beta().organization().workspaces().rate_limits()`.
#[derive(Clone, Debug)]
pub struct RateLimits {
    pub(crate) client: Client,
}

impl RateLimits {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Sets or clears rate-limit overrides for one rate-limit group in a workspace.
    ///
    /// Only the limiter types named in `limits` change: an integer `value` sets that type's override
    /// and `null` clears it. Types not named keep their current value. A value above the organization's
    /// own limit is stored, but the organization limit still applies, so the lower of the two is enforced.
    ///
    /// Returns the targeted group's entry with this request applied, in the shape `GET /v1/organizations/workspaces/{workspace_id}/rate_limits`
    /// returns. Changes take effect within about an hour.
    ///
    /// `POST /v1/organizations/workspaces/{workspace_id}/rate_limits/{rate_limit_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::workspaces::rate_limits::{
    ///     BetaWorkspaceRateLimitType, BetaWorkspaceRateLimitUpdateValue, RateLimitUpdateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = RateLimitUpdateParams::builder()
    ///     .workspace_id("workspace_id")
    ///     .rate_limit_id("rate_limit_id")
    ///     .limits([BetaWorkspaceRateLimitUpdateValue::builder()
    ///         .limit_type(BetaWorkspaceRateLimitType::FastItpmca)
    ///         .value(0)
    ///         .build()])
    ///     .build();
    /// let workspace_rate_limit = client
    ///     .beta()
    ///     .organization()
    ///     .workspaces()
    ///     .rate_limits()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<RateLimitUpdateParams>,
    ) -> Call<BetaWorkspaceRateLimit> {
        Call::new_json(
            &self.client,
            Borrow::<RateLimitUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists a workspace's rate limits.
    ///
    /// By default, returns only the groups and limiter types that have a workspace-level override. With
    /// `include_inherited=true`, returns every group with organization-level limits the workspace can
    /// see, listing for each the values it inherits from the organization as well as its own overrides.
    /// Each value's `source` says which it is.
    ///
    /// When `limit` is omitted, every matching entry is returned in a single page; when `limit` truncates
    /// the result, follow `next_page` to fetch the remaining entries.
    ///
    /// `GET /v1/organizations/workspaces/{workspace_id}/rate_limits`
    ///
    /// Accepts [`RateLimitListParams`], or `workspace_id` alone instead of the struct, as in `list("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .workspaces()
    ///     .rate_limits()
    ///     .list("workspace_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<RateLimitListParams>,
    ) -> Call<Page<BetaWorkspaceRateLimit>> {
        Call::new_page(
            &self.client,
            Borrow::<RateLimitListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }
}

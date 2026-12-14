// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::rate_limits::{BetaOrganizationRateLimit, RateLimitListParams},
};

/// The `beta.organization.rate_limits` resource.
///
/// This handle is returned by `client.beta().organization().rate_limits()`.
#[derive(Clone, Debug)]
pub struct RateLimits {
    pub(crate) client: Client,
}

impl RateLimits {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Lists Messages API rate limits for your organization.
    ///
    /// Each entry corresponds to one rate-limit group (either a model family or an API-surface category
    /// such as the Message Batches API or the web search tool) and contains the set of limiter values
    /// that apply to it.
    ///
    /// When `limit` is omitted, every matching entry is returned in a single page; when `limit` truncates
    /// the result, follow `next_page` to fetch the remaining entries.
    ///
    /// `GET /v1/organizations/rate_limits`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::rate_limits::RateLimitListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .rate_limits()
    ///     .list(RateLimitListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<RateLimitListParams>,
    ) -> Call<Page<BetaOrganizationRateLimit>> {
        Call::new_page(
            &self.client,
            Borrow::<RateLimitListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }
}

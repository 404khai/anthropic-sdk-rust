// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::analytics::{BetaAnalyticsSkillActivity, skills::SkillListParams},
};

/// The `beta.organization.analytics.skills` resource.
///
/// This handle is returned by `client.beta().organization().analytics().skills()`.
#[derive(Clone, Debug)]
pub struct Skills {
    pub(crate) client: Client,
}

impl Skills {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Gets per-skill usage for a given day, with cursor-based pagination.
    ///
    /// Returns skill usage metrics for the organization, sorted by skill name. Use `group_by[]` to break
    /// usage out per member, per RBAC group, or per product surface, and `filter[]` to scope results;
    /// the parameter descriptions list the supported dimensions. Available to organizations on a Claude
    /// Enterprise plan. Requires an API key with the `read:analytics` scope.
    ///
    /// `GET /v1/organizations/analytics/skills`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::analytics::skills::SkillListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .analytics()
    ///     .skills()
    ///     .list(SkillListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<SkillListParams>,
    ) -> Call<Page<BetaAnalyticsSkillActivity>> {
        Call::new_page(
            &self.client,
            Borrow::<SkillListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }
}

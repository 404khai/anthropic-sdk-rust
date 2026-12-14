// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::analytics::{
        BetaAnalyticsPluginActivity, plugins::PluginListParams,
    },
};

/// The `beta.organization.analytics.plugins` resource.
///
/// This handle is returned by `client.beta().organization().analytics().plugins()`.
#[derive(Clone, Debug)]
pub struct Plugins {
    pub(crate) client: Client,
}

impl Plugins {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Gets per-plugin install \+ invocation usage for a given day, with pagination.
    ///
    /// Returns plugin usage metrics for the organization across Claude Code, Cowork, and Chat and Cowork
    /// unified (Cowork's features inside claude.ai chat), sorted by plugin name. The `plugin_name` value
    /// `third-party` is an aggregate bucket, not a plugin: it collects plugin activity, from any surface,
    /// for which the reporting client did not provide a plugin name — so an organization's own plugins
    /// can contribute both to their own named rows and to this bucket.
    ///
    /// The `plugin_name` value `anthropic-skills` is usually not a plugin that members installed. It
    /// collects use of skills that the Claude desktop app adds to some of the Cowork and Claude Code
    /// sessions it runs, such as Anthropic's built-in skills and skills enabled on a member's account.
    /// Skills used in chat or in cloud sessions almost never add to this row. So it can fall even when
    /// skill use does not, for example when work moves to chat or cloud sessions after Chat and Cowork
    /// unified is turned on.
    ///
    /// Skill use recorded without any plugin is in no `/plugins` row. `third-party` does not collect
    /// it, because that row is for plugins whose name was not provided. Outside those desktop sessions,
    /// this can include skills enabled on a member's account. Use `/skills` to track skill use.
    ///
    /// Use `group_by[]` to break usage out per member, per RBAC group, or per product surface, and `filter[]`
    /// to scope results; the parameter descriptions list the supported dimensions. Requires an API key
    /// with the `read:analytics` scope. `starting_date` / `ending_date` select range-rollup mode like `/skills`.
    ///
    /// `GET /v1/organizations/analytics/plugins`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::analytics::plugins::PluginListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .analytics()
    ///     .plugins()
    ///     .list(PluginListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<PluginListParams>,
    ) -> Call<Page<BetaAnalyticsPluginActivity>> {
        Call::new_page(
            &self.client,
            Borrow::<PluginListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }
}

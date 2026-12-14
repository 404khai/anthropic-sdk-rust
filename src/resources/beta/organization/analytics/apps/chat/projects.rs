// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::analytics::{
        BetaAnalyticsProjectActivity, apps::chat::projects::ProjectListParams,
    },
};

/// The `beta.organization.analytics.apps.chat.projects` resource.
///
/// This handle is returned by `client.beta().organization().analytics().apps().chat().projects()`.
#[derive(Clone, Debug)]
pub struct Projects {
    pub(crate) client: Client,
}

impl Projects {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Gets per-project activity for a given day, with cursor-based pagination.
    ///
    /// Returns activity metrics for each project in the organization, sorted by project ID. Use `group_by[]`
    /// to break projects out per member or per RBAC group, and `filter[]` to scope results; the parameter
    /// descriptions list the supported dimensions. Available to organizations on a Claude Enterprise
    /// plan. Requires an API key with the `read:analytics` scope.
    ///
    /// `GET /v1/organizations/analytics/apps/chat/projects`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::analytics::apps::chat::projects::ProjectListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .analytics()
    ///     .apps()
    ///     .chat()
    ///     .projects()
    ///     .list(ProjectListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<ProjectListParams>,
    ) -> Call<Page<BetaAnalyticsProjectActivity>> {
        Call::new_page(
            &self.client,
            Borrow::<ProjectListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }
}

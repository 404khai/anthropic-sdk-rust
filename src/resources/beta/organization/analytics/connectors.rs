// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::analytics::{
        BetaAnalyticsConnectorActivity, connectors::ConnectorListParams,
    },
};

/// The `beta.organization.analytics.connectors` resource.
///
/// This handle is returned by `client.beta().organization().analytics().connectors()`.
#[derive(Clone, Debug)]
pub struct Connectors {
    pub(crate) client: Client,
}

impl Connectors {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Gets per-connector usage for a given day, with cursor-based pagination.
    ///
    /// Returns connector usage metrics for the organization, sorted by connector name. Connector names
    /// are normalized from their various sources — for example, "Atlassian MCP server" and "mcp-atlassian"
    /// both appear as "atlassian". Use `group_by[]` to break usage out per member, per RBAC group, or
    /// per product surface, and `filter[]` to scope results; the parameter descriptions list the supported
    /// dimensions. Available to organizations on a Claude Enterprise plan. Requires an API key with the
    /// `read:analytics` scope.
    ///
    /// `GET /v1/organizations/analytics/connectors`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::analytics::connectors::ConnectorListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .analytics()
    ///     .connectors()
    ///     .list(ConnectorListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<ConnectorListParams>,
    ) -> Call<Page<BetaAnalyticsConnectorActivity>> {
        Call::new_page(
            &self.client,
            Borrow::<ConnectorListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }
}

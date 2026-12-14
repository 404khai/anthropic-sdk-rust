// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::analytics::{
        BetaAnalyticsArtifactActivity, artifacts::ArtifactListParams,
    },
};

/// The `beta.organization.analytics.artifacts` resource.
///
/// This handle is returned by `client.beta().organization().analytics().artifacts()`.
#[derive(Clone, Debug)]
pub struct Artifacts {
    pub(crate) client: Client,
}

impl Artifacts {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Gets artifact-creation activity for a given day, broken out by MIME type.
    ///
    /// Returns the full (`artifact_type`, `is_shared`) cube for the organization; `next_page` is null
    /// except for grouped queries, which paginate. The cube can be broken out per product, per member,
    /// or per RBAC group via `group_by[]`, and scoped via `filter[]`. Requires an API key with the `read:analytics` scope.
    ///
    /// `GET /v1/organizations/analytics/artifacts`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::{
    ///     Date, types::beta::organization::analytics::artifacts::ArtifactListParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = ArtifactListParams::builder()
    ///     .date(Date::try_from("2026-09-01")?)
    ///     .build();
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .analytics()
    ///     .artifacts()
    ///     .list(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<ArtifactListParams>,
    ) -> Call<Page<BetaAnalyticsArtifactActivity>> {
        Call::new_page(
            &self.client,
            Borrow::<ArtifactListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }
}

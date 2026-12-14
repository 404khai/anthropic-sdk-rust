// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::analytics::{BetaAnalyticsUserActivity, users::UserListParams},
};

/// The `beta.organization.analytics.users` resource.
///
/// This handle is returned by `client.beta().organization().analytics().users()`.
#[derive(Clone, Debug)]
pub struct Users {
    pub(crate) client: Client,
}

impl Users {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Gets per-user activity for a given day, with cursor-based pagination.
    ///
    /// Returns activity metrics for each user in the organization, sorted by email address. Use `group_by[]`
    /// for per-RBAC-group aggregates, or `filter[]` to scope results to specific members, groups, or
    /// a chat project. Available to organizations on a Claude Enterprise plan. Requires an API key with
    /// the `read:analytics` scope.
    ///
    /// `GET /v1/organizations/analytics/users`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::analytics::users::UserListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .analytics()
    ///     .users()
    ///     .list(UserListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<UserListParams>,
    ) -> Call<Page<BetaAnalyticsUserActivity>> {
        Call::new_page(
            &self.client,
            Borrow::<UserListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }
}

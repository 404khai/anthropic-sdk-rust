// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::spend_limits::{BetaSpendSummary, effective::EffectiveListParams},
};

/// The `beta.organization.spend_limits.effective` resource.
///
/// This handle is returned by `client.beta().organization().spend_limits().effective()`.
#[derive(Clone, Debug)]
pub struct Effective {
    pub(crate) client: Client,
}

impl Effective {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Lists each member's effective spend limit and period-to-date spend.
    ///
    /// Returns one row per (member, period) the member resolves a spend limit for, with the `source`
    /// scope the spend limit was inherited from. Paginates by member, so a member's periods never split
    /// across pages. Supported for Claude Enterprise organizations only, not for Claude Console organizations.
    ///
    /// `GET /v1/organizations/spend_limits/effective`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::spend_limits::effective::EffectiveListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .spend_limits()
    ///     .effective()
    ///     .list(EffectiveListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<EffectiveListParams>,
    ) -> Call<Page<BetaSpendSummary>> {
        Call::new_page(
            &self.client,
            Borrow::<EffectiveListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }
}

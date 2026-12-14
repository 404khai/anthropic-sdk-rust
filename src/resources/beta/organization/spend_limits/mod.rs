// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    resources::beta::organization::spend_limits::{
        effective::Effective, increase_requests::IncreaseRequests,
    },
    types::beta::organization::spend_limits::{
        BetaSpendLimit, SpendLimitDeleteParams, SpendLimitDeleteResponse, SpendLimitListParams,
        SpendLimitRetrieveParams, SpendLimitSetParams,
    },
};

/// The `beta.organization.spend_limits.effective` resource.
pub mod effective;
/// The `beta.organization.spend_limits.increase_requests` resource.
pub mod increase_requests;

/// The `beta.organization.spend_limits` resource.
///
/// This handle is returned by `client.beta().organization().spend_limits()`.
#[derive(Clone, Debug)]
pub struct SpendLimits {
    pub(crate) client: Client,
}

impl SpendLimits {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.organization.spend_limits.effective` resource.
    #[must_use]
    #[inline]
    pub fn effective(&self) -> Effective {
        Effective::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.spend_limits.increase_requests` resource.
    #[must_use]
    #[inline]
    pub fn increase_requests(&self) -> IncreaseRequests {
        IncreaseRequests::new(self.client.clone())
    }

    /// Retrieves a spend limit by ID.
    ///
    /// `GET /v1/organizations/spend_limits/{spend_limit_id}`
    ///
    /// Accepts [`SpendLimitRetrieveParams`], or `spend_limit_id` alone instead of the struct, as in `retrieve("…")`.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let spend_limit = client
    ///     .beta()
    ///     .organization()
    ///     .spend_limits()
    ///     .retrieve("spend_limit_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<SpendLimitRetrieveParams>,
    ) -> Call<BetaSpendLimit> {
        Call::new_json(
            &self.client,
            Borrow::<SpendLimitRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists the organization's spend limits.
    ///
    /// A Claude Console organization's limits, including any read-only `usage_tier` limit, come newest
    /// first. Listing them is in an early access preview. To request access, contact your Anthropic account
    /// team. A Claude Enterprise organization's limits are grouped by scope type, in the order `organization`,
    /// `seat_tier`, `rbac_group`, `organization_service`, `user`; within a type they come in a fixed
    /// order that is not creation order.
    ///
    /// `GET /v1/organizations/spend_limits`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::spend_limits::SpendLimitListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .spend_limits()
    ///     .list(SpendLimitListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<SpendLimitListParams>,
    ) -> Call<Page<BetaSpendLimit>> {
        Call::new_page(
            &self.client,
            Borrow::<SpendLimitListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Deletes a spend limit.
    ///
    /// For a Claude Enterprise organization, this deletes a per-user override, and the member falls
    /// back to any inherited spend limit at that period. Its seat-tier, group, and organization-level
    /// rows cannot be deleted via this endpoint. A Claude Console organization deletes its organization
    /// and workspace limits, but not its `usage_tier` limit. Deleting organization and workspace limits
    /// through the API is in an early access preview.
    ///
    /// `DELETE /v1/organizations/spend_limits/{spend_limit_id}`
    ///
    /// Accepts [`SpendLimitDeleteParams`], or `spend_limit_id` alone instead of the struct, as in `delete("…")`.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let spend_limit = client
    ///     .beta()
    ///     .organization()
    ///     .spend_limits()
    ///     .delete("spend_limit_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(
        &self,
        params: impl IntoParams<SpendLimitDeleteParams>,
    ) -> Call<SpendLimitDeleteResponse> {
        Call::new_json(
            &self.client,
            Borrow::<SpendLimitDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Sets a spend limit.
    ///
    /// Upsert keyed on (scope, period): setting a limit that already exists overwrites it in place. A
    /// Claude Enterprise organization sets `user` limits. Its seat-tier, group, and organization-level
    /// defaults are configured in claude.ai. A Claude Console organization sets `organization` and `workspace`
    /// limits, which are monthly and always carry an amount. Setting those limits is in an early access
    /// preview. To request access, contact your Anthropic account team.
    ///
    /// `POST /v1/organizations/spend_limits`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::spend_limits::{
    ///     SpendLimitSetParams, SpendLimitSetScope,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = SpendLimitSetParams::builder()
    ///     .amount("50000")
    ///     .scope(SpendLimitSetScope::user("user_01WxYzAbCdEfGhJkMnPqRsTu"))
    ///     .build();
    /// let spend_limit = client
    ///     .beta()
    ///     .organization()
    ///     .spend_limits()
    ///     .set(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn set(&self, params: impl IntoParams<SpendLimitSetParams>) -> Call<BetaSpendLimit> {
        Call::new_json(
            &self.client,
            Borrow::<SpendLimitSetParams>::borrow(&params.into_params()).to_request(),
        )
    }
}

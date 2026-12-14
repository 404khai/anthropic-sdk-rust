// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::spend_limits::increase_requests::{
        BetaSpendLimitIncreaseRequest, IncreaseRequestApproveParams,
        IncreaseRequestApproveResponse, IncreaseRequestDenyParams, IncreaseRequestListParams,
        IncreaseRequestRetrieveParams,
    },
};

/// The `beta.organization.spend_limits.increase_requests` resource.
///
/// This handle is returned by `client.beta().organization().spend_limits().increase_requests()`.
#[derive(Clone, Debug)]
pub struct IncreaseRequests {
    pub(crate) client: Client,
}

impl IncreaseRequests {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Retrieves a spend limit increase request.
    ///
    /// While `pending`, the response includes a live `spend_summary` for the requester at the request's period.
    ///
    /// `GET /v1/organizations/spend_limit_increase_requests/{spend_limit_increase_request_id}`
    ///
    /// Accepts [`IncreaseRequestRetrieveParams`], or `spend_limit_increase_request_id` alone instead
    /// of the struct, as in `retrieve("…")`.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let spend_limit_increase_request = client
    ///     .beta()
    ///     .organization()
    ///     .spend_limits()
    ///     .increase_requests()
    ///     .retrieve("spend_limit_increase_request_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<IncreaseRequestRetrieveParams>,
    ) -> Call<BetaSpendLimitIncreaseRequest> {
        Call::new_json(
            &self.client,
            Borrow::<IncreaseRequestRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists spend limit increase requests, most recent first.
    ///
    /// Pending requests include a live `spend_summary` for the requester. Requests whose requester is
    /// no longer a member are excluded.
    ///
    /// `GET /v1/organizations/spend_limit_increase_requests`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::spend_limits::increase_requests::IncreaseRequestListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .spend_limits()
    ///     .increase_requests()
    ///     .list(IncreaseRequestListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<IncreaseRequestListParams>,
    ) -> Call<Page<BetaSpendLimitIncreaseRequest>> {
        Call::new_page(
            &self.client,
            Borrow::<IncreaseRequestListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Approves a pending spend limit increase request.
    ///
    /// Writes a per-user spend limit at `amount` for the requester and transitions the request to `approved`.
    /// `period` defaults to the period the member was blocked on. Anthropic emails the requester unless
    /// `suppress_notification` is set.
    ///
    /// `POST /v1/organizations/spend_limit_increase_requests/{spend_limit_increase_request_id}/approve`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::spend_limits::increase_requests::IncreaseRequestApproveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = IncreaseRequestApproveParams::builder()
    ///     .spend_limit_increase_request_id("spend_limit_increase_request_id")
    ///     .amount("50000")
    ///     .build();
    /// let response = client
    ///     .beta()
    ///     .organization()
    ///     .spend_limits()
    ///     .increase_requests()
    ///     .approve(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn approve(
        &self,
        params: impl IntoParams<IncreaseRequestApproveParams>,
    ) -> Call<IncreaseRequestApproveResponse> {
        Call::new_json(
            &self.client,
            Borrow::<IncreaseRequestApproveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Denies a pending spend limit increase request.
    ///
    /// Idempotent on `denied`; denying an already-`approved` request returns
    /// 400. Anthropic emails the requester unless `suppress_notification` is set.
    ///
    /// `POST /v1/organizations/spend_limit_increase_requests/{spend_limit_increase_request_id}/deny`
    ///
    /// Accepts [`IncreaseRequestDenyParams`], or `spend_limit_increase_request_id` alone instead of the
    /// struct, as in `deny("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let spend_limit_increase_request = client
    ///     .beta()
    ///     .organization()
    ///     .spend_limits()
    ///     .increase_requests()
    ///     .deny("spend_limit_increase_request_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn deny(
        &self,
        params: impl IntoParams<IncreaseRequestDenyParams>,
    ) -> Call<BetaSpendLimitIncreaseRequest> {
        Call::new_json(
            &self.client,
            Borrow::<IncreaseRequestDenyParams>::borrow(&params.into_params()).to_request(),
        )
    }
}

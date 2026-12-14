// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::compliance::review::cases::{
        BetaComplianceReviewCase, CaseListParams, CaseRespondParams, CaseRetrieveParams,
    },
};

/// The `beta.compliance.review.cases` resource.
///
/// This handle is returned by `client.beta().compliance().review().cases()`.
#[derive(Clone, Debug)]
pub struct Cases {
    pub(crate) client: Client,
}

impl Cases {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Gets a review case.
    ///
    /// Read one review case.
    ///
    /// A case that the API key can't reach, or that Anthropic hasn't sent, returns the same 404 as a
    /// case that doesn't exist.
    ///
    /// An Admin API key with the `read:compliance_review_cases` scope can call this endpoint.
    ///
    /// `GET /v1/compliance/review/cases/{case_id}`
    ///
    /// Accepts [`CaseRetrieveParams`], or `case_id` alone instead of the struct, as in `retrieve("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let compliance_review_case = client
    ///     .beta()
    ///     .compliance()
    ///     .review()
    ///     .cases()
    ///     .retrieve("case_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<CaseRetrieveParams>,
    ) -> Call<BetaComplianceReviewCase> {
        Call::new_json(
            &self.client,
            Borrow::<CaseRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists the review cases of every organization that the API key can reach, newest first by default.
    /// Both open and closed cases are returned unless `status` is set.
    ///
    /// To sync, store the largest `updated_at` you have read, and send it as the at-or-after filter
    /// on `updated_at`, sorted by `updated_at` ascending. That finds new cases, newly closed cases, and
    /// cases with a new notice. Read every page, match results by `id`, and store the new largest value
    /// after the last page.
    ///
    /// A request with the `anthropic-user-profile-id` header and no `user_profile_id` parameter returns
    /// a 400 error.
    ///
    /// An Admin API key with the `read:compliance_review_cases` scope can call this endpoint.
    ///
    /// `GET /v1/compliance/review/cases`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::compliance::review::cases::CaseListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .compliance()
    ///     .review()
    ///     .cases()
    ///     .list(CaseListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<CaseListParams>,
    ) -> Call<Page<BetaComplianceReviewCase>> {
        Call::new_page(
            &self.client,
            Borrow::<CaseListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Sends your conclusion on a review case. A response closes the case, and a closed case can't be reopened.
    ///
    /// Only the first response counts. A request is safe to send again: if the closed case has a response
    /// with the same field values, in any list order, the API returns 200 and changes nothing. If the
    /// closed case has a different response, or none, the API returns a 400 with `case_closed` in `error.details.error_code`.
    ///
    /// If your end customer reviews this case instead of you, the API returns a 403 with `case_reviewed_by_end_customer`
    /// in `error.details.error_code`.
    ///
    /// An Admin API key with the `write:compliance_review_cases` scope can call this endpoint.
    ///
    /// `POST /v1/compliance/review/cases/{case_id}/respond`
    ///
    /// ```no_run
    /// use anthropic::types::beta::compliance::review::cases::{
    ///     BetaComplianceReviewDetermination, CaseRespondParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = CaseRespondParams::builder()
    ///     .case_id("case_id")
    ///     .determination(BetaComplianceReviewDetermination::NoViolation)
    ///     .build();
    /// let compliance_review_case = client
    ///     .beta()
    ///     .compliance()
    ///     .review()
    ///     .cases()
    ///     .respond(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn respond(
        &self,
        params: impl IntoParams<CaseRespondParams>,
    ) -> Call<BetaComplianceReviewCase> {
        Call::new_json(
            &self.client,
            Borrow::<CaseRespondParams>::borrow(&params.into_params()).to_request(),
        )
    }
}

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::compliance::review::notices::{BetaComplianceReviewNotice, NoticeListParams},
};

/// The `beta.compliance.review.notices` resource.
///
/// This handle is returned by `client.beta().compliance().review().notices()`.
#[derive(Clone, Debug)]
pub struct Notices {
    pub(crate) client: Client,
}

impl Notices {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Lists Anthropic's notices to the organizations that the API key can reach, newest first by default.
    /// A notice is returned only if the API key can read every case in its `case_ids`.
    ///
    /// To poll, store the largest `created_at` you have read, and send it as the at-or-after filter
    /// on `created_at`. Read every page, match results by `id`, and store the new largest value after
    /// the last page.
    ///
    /// An Admin API key with the `read:compliance_review_cases` scope can call this endpoint.
    ///
    /// `GET /v1/compliance/review/notices`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::compliance::review::notices::NoticeListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .compliance()
    ///     .review()
    ///     .notices()
    ///     .list(NoticeListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<NoticeListParams>,
    ) -> Call<Page<BetaComplianceReviewNotice>> {
        Call::new_page(
            &self.client,
            Borrow::<NoticeListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }
}

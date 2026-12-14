// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::user_profiles::eligibility_lists::{
        BetaEligibilityList, EligibilityListDownloadParams, EligibilityListListParams,
        EligibilityListRetrieveParams,
    },
};

/// The `beta.user_profiles.eligibility_lists` resource.
///
/// This handle is returned by `client.beta().user_profiles().eligibility_lists()`.
#[derive(Clone, Debug)]
pub struct EligibilityLists {
    pub(crate) client: Client,
}

impl EligibilityLists {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Gets an eligibility list.
    ///
    /// Read one version of an eligibility list. Only platforms that Anthropic has approved for this can
    /// call it.
    ///
    /// `GET /v1/user_profiles/eligibility_lists/{eligibility_list_id}`
    ///
    /// Accepts [`EligibilityListRetrieveParams`], or `eligibility_list_id` alone instead of the struct,
    /// as in `retrieve("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let eligibility_list = client
    ///     .beta()
    ///     .user_profiles()
    ///     .eligibility_lists()
    ///     .retrieve("elst_011CZkZEw1jJdr7oATSiWoB2")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<EligibilityListRetrieveParams>,
    ) -> Call<BetaEligibilityList> {
        Call::new_json(
            &self.client,
            Borrow::<EligibilityListRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists the versions of the eligibility list that `policy` names, newest first. To learn whether
    /// the newest version has changed from the one you hold, send `limit=1` and compare the `id`. Only
    /// platforms that Anthropic has approved for this can call it.
    ///
    /// `GET /v1/user_profiles/eligibility_lists`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::user_profiles::eligibility_lists::EligibilityListListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = EligibilityListListParams::new("policy");
    /// let page = client
    ///     .beta()
    ///     .user_profiles()
    ///     .eligibility_lists()
    ///     .list(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<EligibilityListListParams>,
    ) -> Call<Page<BetaEligibilityList>> {
        Call::new_page(
            &self.client,
            Borrow::<EligibilityListListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Downloads the file of one version of an eligibility list. Compare the copy's length and SHA-256
    /// with the version's `file.size_bytes` and `file.sha256`, and download again if either differs.
    /// Only platforms that Anthropic has approved for this can call it.
    ///
    /// `GET /v1/user_profiles/eligibility_lists/{eligibility_list_id}/content`
    ///
    /// Accepts [`EligibilityListDownloadParams`], or `eligibility_list_id` alone instead of the struct,
    /// as in `download("…")`. Use the struct to set optional parameters.
    ///
    /// Awaiting the call returns the response body as a [`ByteStream`](crate::streaming::ByteStream).
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let bytes = client
    ///     .beta()
    ///     .user_profiles()
    ///     .eligibility_lists()
    ///     .download("elst_011CZkZEw1jJdr7oATSiWoB2")
    ///     .await?
    ///     .bytes()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn download(
        &self,
        params: impl IntoParams<EligibilityListDownloadParams>,
    ) -> Call<crate::streaming::ByteStream> {
        Call::new_download(
            &self.client,
            Borrow::<EligibilityListDownloadParams>::borrow(&params.into_params()).to_request(),
        )
    }
}

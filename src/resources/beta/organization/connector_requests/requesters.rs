// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::connector_requests::requesters::{
        BetaConnectorRequestRequester, RequesterListParams,
    },
};

/// The `beta.organization.connector_requests.requesters` resource.
///
/// This handle is returned by `client.beta().organization().connector_requests().requesters()`.
#[derive(Clone, Debug)]
pub struct Requesters {
    pub(crate) client: Client,
}

impl Requesters {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Lists the members who asked for one directory connector, one entry per request, newest first.
    ///
    /// A member who asked again after a decision has one entry per request, and only current members'
    /// requests are listed. The entries that one decision answered share its `resolution_id`, so filter
    /// by `resolution_ids[]` to list the members one decision answered. Returns `404` when no current
    /// member of the organization has asked for the connector.
    ///
    /// **Accepted credentials:** an Admin API key with the `read:connectors` or `read:org_audit` scope,
    /// or a Compliance Access Key with the `read:compliance_org_data` scope. That scope is accepted only
    /// while the Compliance API is enabled.
    ///
    /// Every request must include the beta header `anthropic-beta: ce-connectors-2026-09-16`. A request
    /// without it returns `404`, exactly as if the endpoint did not exist. The Connectors API is in beta
    /// and is available to Claude Enterprise organizations only. It is not available to Claude Platform
    /// (Claude Console) organizations, or to organizations with HIPAA readiness enabled.
    ///
    /// `GET /v1/organizations/connector_requests/{directory_connector_id}/requesters`
    ///
    /// Accepts [`RequesterListParams`], or `directory_connector_id` alone instead of the struct, as
    /// in `list("…")`. Use the struct to set optional parameters.
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .connector_requests()
    ///     .requesters()
    ///     .list("directory_connector_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<RequesterListParams>,
    ) -> Call<Page<BetaConnectorRequestRequester>> {
        Call::new_page(
            &self.client,
            Borrow::<RequesterListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }
}

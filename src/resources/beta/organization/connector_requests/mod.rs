// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    resources::beta::organization::connector_requests::requesters::Requesters,
    types::beta::organization::connector_requests::{
        BetaConnectorRequest, ConnectorRequestApproveParams, ConnectorRequestDenyParams,
        ConnectorRequestListParams, ConnectorRequestRetrieveParams,
    },
};

/// The `beta.organization.connector_requests.requesters` resource.
pub mod requesters;

/// The `beta.organization.connector_requests` resource.
///
/// This handle is returned by `client.beta().organization().connector_requests()`.
#[derive(Clone, Debug)]
pub struct ConnectorRequests {
    pub(crate) client: Client,
}

impl ConnectorRequests {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.organization.connector_requests.requesters` resource.
    #[must_use]
    #[inline]
    pub fn requesters(&self) -> Requesters {
        Requesters::new(self.client.clone())
    }

    /// Retrieves the organization's Connector Request for one directory connector.
    ///
    /// Returns `404` when no current member of the organization has asked for the connector.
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
    /// `GET /v1/organizations/connector_requests/{directory_connector_id}`
    ///
    /// Accepts [`ConnectorRequestRetrieveParams`], or `directory_connector_id` alone instead of the
    /// struct, as in `retrieve("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let connector_request = client
    ///     .beta()
    ///     .organization()
    ///     .connector_requests()
    ///     .retrieve("directory_connector_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<ConnectorRequestRetrieveParams>,
    ) -> Call<BetaConnectorRequest> {
        Call::new_json(
            &self.client,
            Borrow::<ConnectorRequestRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists the organization's Connector Requests, the most recently requested first.
    ///
    /// A Connector Request gathers the requests that the organization's members make, in claude.ai's
    /// connector directory, for one connector. There is one per directory connector that a current member
    /// has asked for, identified by `directory_connector.id`, with no ID of its own. Its `status` is
    /// `pending` while any member is waiting for a decision, and otherwise reports the most recent decision,
    /// made through this API or by an owner in claude.ai. When a member asks again after a decision,
    /// the same Connector Request returns to `pending`. Only current members' requests count: when a
    /// member leaves, their requests stop counting, and a Connector Request with no requester left is
    /// no longer returned.
    ///
    /// Filters combine, and apply again on every page, so a Connector Request decided while you page
    /// through `status[]=pending` drops out of later pages, and one asked for again while you page can
    /// appear twice or be skipped. A recent decision or block change, made through this API or in claude.ai,
    /// may not show in reads right away.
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
    /// `GET /v1/organizations/connector_requests`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::connector_requests::ConnectorRequestListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .connector_requests()
    ///     .list(ConnectorRequestListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<ConnectorRequestListParams>,
    ) -> Call<Page<BetaConnectorRequest>> {
        Call::new_page(
            &self.client,
            Borrow::<ConnectorRequestListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Approves the organization's Connector Request for one directory connector: enable the connector
    /// for the organization and approve every member waiting on it.
    ///
    /// The connector is enabled exactly as when an owner enables it in claude.ai with no options: under
    /// the listing's name and URL, without managed sign-in, and with no RBAC Role assignment, so members
    /// whose role grants all connectors can use it at once. Every waiting member is approved, with this
    /// key as `resolved_by` and one new `resolution_id`, any Connector Request Block on the connector
    /// is removed, and the returned Connector Request's `connector_id` is the enabled Connector's ID.
    /// If the organization already has a Connector for the listing, nothing is created and the members
    /// are approved against it.
    ///
    /// The call is accepted while the Connector Request is `pending` or `approved`. While it is `approved`
    /// and the organization still has the Connector, the call enables nothing and only removes any block.
    /// While it is `denied`, the call returns a `400` with error code `connector_request_denied`, because
    /// enabling a connector with nobody waiting would leave the status `denied`. Enable the connector
    /// in claude.ai's settings instead, or remove any Connector Request Block and approve after a member
    /// asks again.
    ///
    /// Some connectors cannot be enabled through this API while the organization has no Connector for
    /// the listing, and return a `400`: one that needs input at enable time that only claude.ai's settings
    /// can take (`connector_requires_setup`, whose `details.setup` says which input), one the organization
    /// enabled earlier and has since removed (`connector_previously_removed`), any connector while the
    /// organization must accept legal terms each time it enables one (`legal_attestation_required`),
    /// and one that cannot be enabled in claude.ai either (`connector_unavailable`). In the first three
    /// cases an owner can enable the connector in claude.ai, which approves this request; in the last,
    /// deny the request so that the members waiting on it are answered. Approvals that enable a connector
    /// are also rate limited for each organization, beyond the Admin API's request limits, and a `429`
    /// means nothing changed.
    ///
    /// Approving is done in steps that each take effect on their own. A `503` means the call may have
    /// stopped part of the way: a Connector it enabled stays enabled, members it approved stay approved,
    /// and repeating the call finishes it. A `503` with error code `block_not_removed` means that everything
    /// but removing the block was done. Repeat the call, or delete the Connector Request Block, to finish.
    ///
    /// **Accepted credentials:** an Admin API key with the `write:connector_requests` scope.
    ///
    /// Every request must include the beta header `anthropic-beta: ce-connectors-2026-09-16`. A request
    /// without it returns `404`, exactly as if the endpoint did not exist. The Connectors API is in beta
    /// and is available to Claude Enterprise organizations only. It is not available to Claude Platform
    /// (Claude Console) organizations, or to organizations with HIPAA readiness enabled.
    ///
    /// `POST /v1/organizations/connector_requests/{directory_connector_id}/approve`
    ///
    /// Accepts [`ConnectorRequestApproveParams`], or `directory_connector_id` alone instead of the struct,
    /// as in `approve("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let connector_request = client
    ///     .beta()
    ///     .organization()
    ///     .connector_requests()
    ///     .approve("directory_connector_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn approve(
        &self,
        params: impl IntoParams<ConnectorRequestApproveParams>,
    ) -> Call<BetaConnectorRequest> {
        Call::new_json(
            &self.client,
            Borrow::<ConnectorRequestApproveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Denies the organization's Connector Request for one directory connector: every member waiting
    /// on it is denied, and with `block` the connector is also blocked, so that members can no longer
    /// ask for it.
    ///
    /// The denial uses this key as `resolved_by` and one new `resolution_id`. Members are not emailed,
    /// and claude.ai shows them the outcome. The call is also accepted as a retry while the Connector
    /// Request is `denied`, and then sets the block if `block` is true and no block is set yet. While
    /// the Connector Request is `approved`, the call returns a `400` with error code `connector_request_approved`.
    /// Set a Connector Request Block instead if members should not be able to ask for the connector again.
    ///
    /// Denying is done in steps that each take effect on their own. A `503` means the call may have stopped
    /// part of the way: members it denied stay denied, and repeating the call finishes it. A `503` with
    /// error code `block_not_recorded` means that the members were denied but the block was not recorded.
    /// Repeat the call to finish.
    ///
    /// **Accepted credentials:** an Admin API key with the `write:connector_requests` scope.
    ///
    /// Every request must include the beta header `anthropic-beta: ce-connectors-2026-09-16`. A request
    /// without it returns `404`, exactly as if the endpoint did not exist. The Connectors API is in beta
    /// and is available to Claude Enterprise organizations only. It is not available to Claude Platform
    /// (Claude Console) organizations, or to organizations with HIPAA readiness enabled.
    ///
    /// `POST /v1/organizations/connector_requests/{directory_connector_id}/deny`
    ///
    /// Accepts [`ConnectorRequestDenyParams`], or `directory_connector_id` alone instead of the struct,
    /// as in `deny("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let connector_request = client
    ///     .beta()
    ///     .organization()
    ///     .connector_requests()
    ///     .deny("directory_connector_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn deny(
        &self,
        params: impl IntoParams<ConnectorRequestDenyParams>,
    ) -> Call<BetaConnectorRequest> {
        Call::new_json(
            &self.client,
            Borrow::<ConnectorRequestDenyParams>::borrow(&params.into_params()).to_request(),
        )
    }
}

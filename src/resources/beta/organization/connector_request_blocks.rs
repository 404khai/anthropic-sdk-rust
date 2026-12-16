// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::connector_request_blocks::{
        BetaConnectorRequestBlock, BetaDeletedConnectorRequestBlock,
        ConnectorRequestBlockDeleteParams, ConnectorRequestBlockListParams,
        ConnectorRequestBlockRetrieveParams, ConnectorRequestBlockSetParams,
    },
};

/// The `beta.organization.connector_request_blocks` resource.
///
/// This handle is returned by `client.beta().organization().connector_request_blocks()`.
#[derive(Clone, Debug)]
pub struct ConnectorRequestBlocks {
    pub(crate) client: Client,
}

impl ConnectorRequestBlocks {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Retrieves the organization's Connector Request Block for one directory connector.
    ///
    /// Returns `404` when the connector is not blocked.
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
    /// `GET /v1/organizations/connector_request_blocks/{directory_connector_id}`
    ///
    /// Accepts [`ConnectorRequestBlockRetrieveParams`], or `directory_connector_id` alone instead of
    /// the struct, as in `retrieve("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let connector_request_block = client
    ///     .beta()
    ///     .organization()
    ///     .connector_request_blocks()
    ///     .retrieve("directory_connector_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<ConnectorRequestBlockRetrieveParams>,
    ) -> Call<BetaConnectorRequestBlock> {
        Call::new_json(
            &self.client,
            Borrow::<ConnectorRequestBlockRetrieveParams>::borrow(&params.into_params())
                .to_request(),
        )
    }

    /// Lists the organization's Connector Request Blocks, the most recently set first.
    ///
    /// A Connector Request Block stops the organization's members from asking for one directory connector
    /// in claude.ai. It is identified by `directory_connector.id` and has no ID of its own. A block
    /// is set with the Set Connector Request Block endpoint, by denying a Connector Request with `block`,
    /// or by an owner who declines the connector with a block in claude.ai, and it does not expire.
    /// It is removed with the Delete Connector Request Block endpoint, by approving the connector's
    /// Connector Request, or when an owner enables the connector in claude.ai. A block can exist for
    /// a connector that nobody asked for, and is independent of a Connector Request's `status`.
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
    /// `GET /v1/organizations/connector_request_blocks`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::connector_request_blocks::ConnectorRequestBlockListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .connector_request_blocks()
    ///     .list(ConnectorRequestBlockListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<ConnectorRequestBlockListParams>,
    ) -> Call<Page<BetaConnectorRequestBlock>> {
        Call::new_page(
            &self.client,
            Borrow::<ConnectorRequestBlockListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Removes the organization's Connector Request Block for one directory connector, so that members
    /// can ask for the connector again.
    ///
    /// Nothing else changes: members waiting on the connector keep waiting, and the connector is not
    /// enabled. Returns `404` when the connector is not blocked, including when its block was already removed.
    ///
    /// **Accepted credentials:** an Admin API key with the `write:connector_requests` scope.
    ///
    /// Every request must include the beta header `anthropic-beta: ce-connectors-2026-09-16`. A request
    /// without it returns `404`, exactly as if the endpoint did not exist. The Connectors API is in beta
    /// and is available to Claude Enterprise organizations only. It is not available to Claude Platform
    /// (Claude Console) organizations, or to organizations with HIPAA readiness enabled.
    ///
    /// `DELETE /v1/organizations/connector_request_blocks/{directory_connector_id}`
    ///
    /// Accepts [`ConnectorRequestBlockDeleteParams`], or `directory_connector_id` alone instead of the
    /// struct, as in `delete("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let deleted_connector_request_block = client
    ///     .beta()
    ///     .organization()
    ///     .connector_request_blocks()
    ///     .delete("directory_connector_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(
        &self,
        params: impl IntoParams<ConnectorRequestBlockDeleteParams>,
    ) -> Call<BetaDeletedConnectorRequestBlock> {
        Call::new_json(
            &self.client,
            Borrow::<ConnectorRequestBlockDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Sets a connector request block.
    ///
    /// Block one directory connector for the organization, whether or not any member asked for it.
    ///
    /// Members can no longer ask for the connector, and every member waiting on it is denied, as the
    /// Deny Connector Request endpoint does. The block is set whatever the Connector Request's `status`.
    /// A block that is already present is left as it is and returned. Only a connector that the connector
    /// directory lists and shows to the organization can be blocked with this endpoint, and any other
    /// returns `404`. To block one that it no longer shows, deny its Connector Request with `block`.
    /// A block on a connector that the organization has enabled takes effect once the connector is removed.
    ///
    /// Setting a block is done in steps that each take effect on their own. A `503` means the call may
    /// have stopped part of the way: members it denied stay denied, no block was recorded, and repeating
    /// the call finishes it. A `503` with error code `block_not_recorded` means that every waiting member
    /// was denied but the block was not recorded. Repeat the call to finish. If the directory has stopped
    /// showing the connector meanwhile, the repeat returns `404`, and denying its Connector Request with
    /// `block` sets the block instead.
    ///
    /// **Accepted credentials:** an Admin API key with the `write:connector_requests` scope.
    ///
    /// Every request must include the beta header `anthropic-beta: ce-connectors-2026-09-16`. A request
    /// without it returns `404`, exactly as if the endpoint did not exist. The Connectors API is in beta
    /// and is available to Claude Enterprise organizations only. It is not available to Claude Platform
    /// (Claude Console) organizations, or to organizations with HIPAA readiness enabled.
    ///
    /// `POST /v1/organizations/connector_request_blocks/{directory_connector_id}`
    ///
    /// Accepts [`ConnectorRequestBlockSetParams`], or `directory_connector_id` alone instead of the
    /// struct, as in `set("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let connector_request_block = client
    ///     .beta()
    ///     .organization()
    ///     .connector_request_blocks()
    ///     .set("directory_connector_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn set(
        &self,
        params: impl IntoParams<ConnectorRequestBlockSetParams>,
    ) -> Call<BetaConnectorRequestBlock> {
        Call::new_json(
            &self.client,
            Borrow::<ConnectorRequestBlockSetParams>::borrow(&params.into_params()).to_request(),
        )
    }
}

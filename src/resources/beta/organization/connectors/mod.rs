// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    resources::beta::organization::connectors::rbac_roles::RbacRoles,
    types::beta::organization::connectors::{
        BetaConnector, ConnectorListParams, ConnectorRetrieveParams,
    },
};

/// The `beta.organization.connectors.rbac_roles` resource.
pub mod rbac_roles;

/// The `beta.organization.connectors` resource.
///
/// This handle is returned by `client.beta().organization().connectors()`.
#[derive(Clone, Debug)]
pub struct Connectors {
    pub(crate) client: Client,
}

impl Connectors {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.organization.connectors.rbac_roles` resource.
    #[must_use]
    #[inline]
    pub fn rbac_roles(&self) -> RbacRoles {
        RbacRoles::new(self.client.clone())
    }

    /// Retrieves one of the organization's Connectors by ID.
    ///
    /// A connector the organization has removed returns `404`.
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
    /// `GET /v1/organizations/connectors/{connector_id}`
    ///
    /// Accepts [`ConnectorRetrieveParams`], or `connector_id` alone instead of the struct, as in `retrieve("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let connector = client
    ///     .beta()
    ///     .organization()
    ///     .connectors()
    ///     .retrieve("connector_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<ConnectorRetrieveParams>,
    ) -> Call<BetaConnector> {
        Call::new_json(
            &self.client,
            Borrow::<ConnectorRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists the organization's Connectors, the most recently added first.
    ///
    /// A Connector is a remote MCP server the organization has added for its members: from the connector
    /// directory in claude.ai, as a custom connector by URL, by approving a Connector Request, or added
    /// by Anthropic (see `created_by`). A removed connector is not listed. `enabled` is the owner's on/off
    /// switch, and `tool_policies` are the most the owner lets members allow for each tool, with `*`
    /// as the connector-wide default. What each RBAC Role grants for a connector is on the List Connector
    /// RBAC Roles endpoint.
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
    /// `GET /v1/organizations/connectors`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::connectors::ConnectorListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .connectors()
    ///     .list(ConnectorListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(&self, params: impl IntoParams<ConnectorListParams>) -> Call<Page<BetaConnector>> {
        Call::new_page(
            &self.client,
            Borrow::<ConnectorListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }
}

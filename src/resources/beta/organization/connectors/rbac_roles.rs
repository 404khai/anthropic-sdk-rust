// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::connectors::rbac_roles::{
        BetaConnectorRbacRole, RbacRoleListParams,
    },
};

/// The `beta.organization.connectors.rbac_roles` resource.
///
/// This handle is returned by `client.beta().organization().connectors().rbac_roles()`.
#[derive(Clone, Debug)]
pub struct RbacRoles {
    pub(crate) client: Client,
}

impl RbacRoles {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Lists what each of the organization's RBAC Roles grants for one Connector.
    ///
    /// There is one entry per RBAC Role the organization has, whether or not the role grants the connector,
    /// in the order the List RBAC Roles endpoint returns the roles. RBAC Roles limit only members whose
    /// organization role is `managed`. Such a member may use the connector when any RBAC Role they hold
    /// grants it, and the Connector's `enabled` switch and `tool_policies` still apply. An organization
    /// with no RBAC Roles gets an empty list. Read a role's `display_name` with the Get RBAC Role endpoint,
    /// which needs its own scopes.
    ///
    /// An entry's `permission` is `unknown` when this endpoint did not determine that role's access,
    /// because the role holds more permissions than this endpoint reads or was no longer found when
    /// its permissions were read. Do not read `unknown` as `blocked`. Read the page again, and if the
    /// value persists, list that role's permissions with the List RBAC Role Permissions endpoint, which
    /// needs one of its own scopes, such as `read:org_audit`.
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
    /// `GET /v1/organizations/connectors/{connector_id}/rbac_roles`
    ///
    /// Accepts [`RbacRoleListParams`], or `connector_id` alone instead of the struct, as in `list("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .connectors()
    ///     .rbac_roles()
    ///     .list("connector_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<RbacRoleListParams>,
    ) -> Call<Page<BetaConnectorRbacRole>> {
        Call::new_page(
            &self.client,
            Borrow::<RbacRoleListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }
}

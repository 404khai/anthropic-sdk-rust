// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    resources::beta::organization::rbac_roles::permissions::Permissions,
    types::beta::organization::rbac_roles::{
        BetaRbacRole, RbacRoleListParams, RbacRoleRetrieveParams,
    },
};

/// The `beta.organization.rbac_roles.permissions` resource.
pub mod permissions;

/// The `beta.organization.rbac_roles` resource.
///
/// This handle is returned by `client.beta().organization().rbac_roles()`.
#[derive(Clone, Debug)]
pub struct RbacRoles {
    pub(crate) client: Client,
}

impl RbacRoles {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.organization.rbac_roles.permissions` resource.
    #[must_use]
    #[inline]
    pub fn permissions(&self) -> Permissions {
        Permissions::new(self.client.clone())
    }

    /// Retrieves an RBAC Role by ID.
    ///
    /// The RBAC Roles API is available to Claude Enterprise organizations only.
    ///
    /// `GET /v1/organizations/rbac_roles/{rbac_role_id}`
    ///
    /// Accepts [`RbacRoleRetrieveParams`], or `rbac_role_id` alone instead of the struct, as in `retrieve("…")`.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let rbac_role = client
    ///     .beta()
    ///     .organization()
    ///     .rbac_roles()
    ///     .retrieve("rbac_role_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(&self, params: impl IntoParams<RbacRoleRetrieveParams>) -> Call<BetaRbacRole> {
        Call::new_json(
            &self.client,
            Borrow::<RbacRoleRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists RBAC Roles in the organization.
    ///
    /// The RBAC Roles API is available to Claude Enterprise organizations only.
    ///
    /// `GET /v1/organizations/rbac_roles`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::rbac_roles::RbacRoleListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .rbac_roles()
    ///     .list(RbacRoleListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(&self, params: impl IntoParams<RbacRoleListParams>) -> Call<Page<BetaRbacRole>> {
        Call::new_page(
            &self.client,
            Borrow::<RbacRoleListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }
}

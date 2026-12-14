// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::rbac_roles::permissions::{
        BetaRbacRolePermission, PermissionListParams,
    },
};

/// The `beta.organization.rbac_roles.permissions` resource.
///
/// This handle is returned by `client.beta().organization().rbac_roles().permissions()`.
#[derive(Clone, Debug)]
pub struct Permissions {
    pub(crate) client: Client,
}

impl Permissions {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Lists the permissions an RBAC Role grants.
    ///
    /// The RBAC Roles API is available to Claude Enterprise organizations only.
    ///
    /// `GET /v1/organizations/rbac_roles/{rbac_role_id}/permissions`
    ///
    /// Accepts [`PermissionListParams`], or `rbac_role_id` alone instead of the struct, as in `list("…")`.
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
    ///     .rbac_roles()
    ///     .permissions()
    ///     .list("rbac_role_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<PermissionListParams>,
    ) -> Call<Page<BetaRbacRolePermission>> {
        Call::new_page(
            &self.client,
            Borrow::<PermissionListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }
}

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::rbac_groups::members::{
        BetaDeletedRbacGroupMember, BetaRbacGroupMember, MemberAddParams, MemberListParams,
        MemberRemoveParams,
    },
};

/// The `beta.organization.rbac_groups.members` resource.
///
/// This handle is returned by `client.beta().organization().rbac_groups().members()`.
#[derive(Clone, Debug)]
pub struct Members {
    pub(crate) client: Client,
}

impl Members {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Lists members of an RBAC Group.
    ///
    /// The RBAC Groups API is available to Claude Enterprise organizations only.
    ///
    /// `GET /v1/organizations/rbac_groups/{rbac_group_id}/members`
    ///
    /// Accepts [`MemberListParams`], or `rbac_group_id` alone instead of the struct, as in `list("…")`.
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
    ///     .rbac_groups()
    ///     .members()
    ///     .list("rbac_group_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<MemberListParams>,
    ) -> Call<Page<BetaRbacGroupMember>> {
        Call::new_page(
            &self.client,
            Borrow::<MemberListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Adds a User to an RBAC Group. Membership of groups provisioned by an identity provider (source
    /// type `"scim"`) cannot be modified via the API.
    ///
    /// The RBAC Groups API is available to Claude Enterprise organizations only.
    ///
    /// `POST /v1/organizations/rbac_groups/{rbac_group_id}/members`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::rbac_groups::members::MemberAddParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = MemberAddParams::builder()
    ///     .rbac_group_id("rbac_group_id")
    ///     .user_id("user_01WxYzAbCdEfGhJkMnPqRsTu")
    ///     .build();
    /// let rbac_group_member = client
    ///     .beta()
    ///     .organization()
    ///     .rbac_groups()
    ///     .members()
    ///     .add(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn add(&self, params: impl IntoParams<MemberAddParams>) -> Call<BetaRbacGroupMember> {
        Call::new_json(
            &self.client,
            Borrow::<MemberAddParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Removes a User from an RBAC Group. Membership of groups provisioned by an identity provider (source
    /// type `"scim"`) cannot be modified via the API.
    ///
    /// The RBAC Groups API is available to Claude Enterprise organizations only.
    ///
    /// `DELETE /v1/organizations/rbac_groups/{rbac_group_id}/members/{user_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::rbac_groups::members::MemberRemoveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = MemberRemoveParams::builder()
    ///     .rbac_group_id("rbac_group_id")
    ///     .user_id("user_id")
    ///     .build();
    /// let deleted_rbac_group_member = client
    ///     .beta()
    ///     .organization()
    ///     .rbac_groups()
    ///     .members()
    ///     .remove(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn remove(
        &self,
        params: impl IntoParams<MemberRemoveParams>,
    ) -> Call<BetaDeletedRbacGroupMember> {
        Call::new_json(
            &self.client,
            Borrow::<MemberRemoveParams>::borrow(&params.into_params()).to_request(),
        )
    }
}

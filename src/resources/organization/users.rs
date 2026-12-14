// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::organization::users::{
        OrganizationUser, UserListParams, UserRemoveParams, UserRemoveResponse, UserRetrieveParams,
        UserUpdateParams,
    },
};

/// The `organization.users` resource.
///
/// This handle is returned by `client.organization().users()`.
#[derive(Clone, Debug)]
pub struct Users {
    pub(crate) client: Client,
}

impl Users {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Retrieves a member of the organization by user ID.
    ///
    /// `GET /v1/organizations/users/{user_id}`
    ///
    /// Accepts [`UserRetrieveParams`], or `user_id` alone instead of the struct, as in `retrieve("…")`.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let organization_user = client.organization().users().retrieve("user_id").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(&self, params: impl IntoParams<UserRetrieveParams>) -> Call<OrganizationUser> {
        Call::new_json(
            &self.client,
            Borrow::<UserRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates a member's organization role.
    ///
    /// `POST /v1/organizations/users/{user_id}`
    ///
    /// ```no_run
    /// use anthropic::types::organization::users::{UserUpdateParams, UserUpdateRole};
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = UserUpdateParams::builder()
    ///     .user_id("user_id")
    ///     .role(UserUpdateRole::User)
    ///     .build();
    /// let organization_user = client.organization().users().update(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(&self, params: impl IntoParams<UserUpdateParams>) -> Call<OrganizationUser> {
        Call::new_json(
            &self.client,
            Borrow::<UserUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists the organization's members.
    ///
    /// `GET /v1/organizations/users`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::organization::users::UserListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .organization()
    ///     .users()
    ///     .list(UserListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(&self, params: impl IntoParams<UserListParams>) -> Call<Page<OrganizationUser>> {
        Call::new_page(
            &self.client,
            Borrow::<UserListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE,
        )
    }

    /// Removes a member from the organization.
    ///
    /// `DELETE /v1/organizations/users/{user_id}`
    ///
    /// Accepts [`UserRemoveParams`], or `user_id` alone instead of the struct, as in `remove("…")`.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let user = client.organization().users().remove("user_id").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn remove(&self, params: impl IntoParams<UserRemoveParams>) -> Call<UserRemoveResponse> {
        Call::new_json(
            &self.client,
            Borrow::<UserRemoveParams>::borrow(&params.into_params()).to_request(),
        )
    }
}

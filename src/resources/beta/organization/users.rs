// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::users::{
        BetaOrganizationUser, UserListParams, UserRemoveParams, UserRemoveResponse,
        UserRetrieveParams, UserSignOutParams, UserUpdateParams,
    },
};

/// The `beta.organization.users` resource.
///
/// This handle is returned by `client.beta().organization().users()`.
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
    /// let organization_user = client
    ///     .beta()
    ///     .organization()
    ///     .users()
    ///     .retrieve("user_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<UserRetrieveParams>,
    ) -> Call<BetaOrganizationUser> {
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
    /// use anthropic::types::beta::organization::users::{UserUpdateParams, UserUpdateRole};
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = UserUpdateParams::builder()
    ///     .user_id("user_id")
    ///     .role(UserUpdateRole::User)
    ///     .build();
    /// let organization_user = client.beta().organization().users().update(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(&self, params: impl IntoParams<UserUpdateParams>) -> Call<BetaOrganizationUser> {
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
    /// use anthropic::types::beta::organization::users::UserListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .users()
    ///     .list(UserListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<UserListParams>,
    ) -> Call<Page<BetaOrganizationUser>> {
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
    /// let user = client
    ///     .beta()
    ///     .organization()
    ///     .users()
    ///     .remove("user_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn remove(&self, params: impl IntoParams<UserRemoveParams>) -> Call<UserRemoveResponse> {
        Call::new_json(
            &self.client,
            Borrow::<UserRemoveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Signs a member out of Claude everywhere, without removing them from the organization. This ends
    /// their sign-in sessions and removes their trusted devices wherever they use Claude, including
    /// other organizations and individual plans. It also ends the OAuth tokens issued to them for this
    /// organization, so apps such as Claude Code must sign in again.
    ///
    /// A token can take up to an hour to stop working, though it almost always stops at once. The member
    /// keeps their role and can sign in again right away. To keep them out, remove them from the organization
    /// or, if your organization uses single sign-on, block them in your identity provider. Signing out
    /// does not end API keys, OAuth tokens that were not issued for this organization, or the member's
    /// Claude Code cloud sessions and routines.
    ///
    /// You cannot sign out the organization's primary owner or the person your API key or token acts
    /// for, and a request to sign out another owner, a member with owner permissions, or a membership
    /// admin may be refused. A refused request returns a `400` or `403` error that says why. If the
    /// request returns `503`, send it again to finish; anything already ended stays ended.
    ///
    /// Every request must include the beta header `anthropic-beta: admin-user-sign-out-2026-10-08`.
    /// A request without it returns `400`. Sign-out is in beta for Claude Enterprise organizations.
    /// In an organization where it is not enabled, a request returns `400` with `error_code` `organization_not_enrolled_in_beta`.
    /// In a Claude Enterprise organization, an API key needs the `write:members` scope; a key without
    /// it gets `403`.
    ///
    /// `POST /v1/organizations/users/{user_id}/sign_out`
    ///
    /// Accepts [`UserSignOutParams`], or `user_id` alone instead of the struct, as in `sign_out("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let organization_user = client
    ///     .beta()
    ///     .organization()
    ///     .users()
    ///     .sign_out("user_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn sign_out(
        &self,
        params: impl IntoParams<UserSignOutParams>,
    ) -> Call<BetaOrganizationUser> {
        Call::new_json(
            &self.client,
            Borrow::<UserSignOutParams>::borrow(&params.into_params()).to_request(),
        )
    }
}

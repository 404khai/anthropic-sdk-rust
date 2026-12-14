// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::invites::{
        BetaOrganizationInvite, InviteCreateParams, InviteDeleteParams, InviteDeleteResponse,
        InviteListParams, InviteRetrieveParams,
    },
};

/// The `beta.organization.invites` resource.
///
/// This handle is returned by `client.beta().organization().invites()`.
#[derive(Clone, Debug)]
pub struct Invites {
    pub(crate) client: Client,
}

impl Invites {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Invites a user to join the organization by email.
    ///
    /// On plans that draw members from a finite pool of purchased seats, the invite automatically consumes
    /// a seat from the lowest tier with availability; there is no seat-tier parameter. When no seat
    /// is free the request fails with a 400 error rather than purchasing a seat.
    ///
    /// `POST /v1/organizations/invites`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::invites::{InviteCreateParams, InviteCreateRole};
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = InviteCreateParams::builder()
    ///     .email("user@example.com")
    ///     .role(InviteCreateRole::User)
    ///     .build();
    /// let organization_invite = client
    ///     .beta()
    ///     .organization()
    ///     .invites()
    ///     .create(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(
        &self,
        params: impl IntoParams<InviteCreateParams>,
    ) -> Call<BetaOrganizationInvite> {
        Call::new_json(
            &self.client,
            Borrow::<InviteCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Retrieves an invite by ID.
    ///
    /// `GET /v1/organizations/invites/{invite_id}`
    ///
    /// Accepts [`InviteRetrieveParams`], or `invite_id` alone instead of the struct, as in `retrieve("…")`.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let organization_invite = client
    ///     .beta()
    ///     .organization()
    ///     .invites()
    ///     .retrieve("invite_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<InviteRetrieveParams>,
    ) -> Call<BetaOrganizationInvite> {
        Call::new_json(
            &self.client,
            Borrow::<InviteRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists the organization's invites.
    ///
    /// `GET /v1/organizations/invites`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::invites::InviteListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .invites()
    ///     .list(InviteListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<InviteListParams>,
    ) -> Call<Page<BetaOrganizationInvite>> {
        Call::new_page(
            &self.client,
            Borrow::<InviteListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE,
        )
    }

    /// Deletes a pending invite.
    ///
    /// `DELETE /v1/organizations/invites/{invite_id}`
    ///
    /// Accepts [`InviteDeleteParams`], or `invite_id` alone instead of the struct, as in `delete("…")`.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let invite = client
    ///     .beta()
    ///     .organization()
    ///     .invites()
    ///     .delete("invite_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(
        &self,
        params: impl IntoParams<InviteDeleteParams>,
    ) -> Call<InviteDeleteResponse> {
        Call::new_json(
            &self.client,
            Borrow::<InviteDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }
}

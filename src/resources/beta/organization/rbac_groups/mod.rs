// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    resources::beta::organization::rbac_groups::members::Members,
    types::beta::organization::rbac_groups::{
        BetaDeletedRbacGroup, BetaRbacGroup, RbacGroupCreateParams, RbacGroupDeleteParams,
        RbacGroupListParams, RbacGroupRetrieveParams, RbacGroupUpdateParams,
    },
};

/// The `beta.organization.rbac_groups.members` resource.
pub mod members;

/// The `beta.organization.rbac_groups` resource.
///
/// This handle is returned by `client.beta().organization().rbac_groups()`.
#[derive(Clone, Debug)]
pub struct RbacGroups {
    pub(crate) client: Client,
}

impl RbacGroups {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.organization.rbac_groups.members` resource.
    #[must_use]
    #[inline]
    pub fn members(&self) -> Members {
        Members::new(self.client.clone())
    }

    /// Creates an RBAC Group in the Claude Enterprise tenant. Groups created via the API have source
    /// type `"direct"`.
    ///
    /// The RBAC Groups API is available to Claude Enterprise organizations only.
    ///
    /// `POST /v1/organizations/rbac_groups`
    ///
    /// This method is not idempotent, so the request is retried only after a 429 response or a failure
    /// to connect.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::rbac_groups::RbacGroupCreateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = RbacGroupCreateParams::new("Engineering");
    /// let rbac_group = client
    ///     .beta()
    ///     .organization()
    ///     .rbac_groups()
    ///     .create(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(&self, params: impl IntoParams<RbacGroupCreateParams>) -> Call<BetaRbacGroup> {
        Call::new_json(
            &self.client,
            Borrow::<RbacGroupCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Retrieves an RBAC Group by ID.
    ///
    /// The RBAC Groups API is available to Claude Enterprise organizations only.
    ///
    /// `GET /v1/organizations/rbac_groups/{rbac_group_id}`
    ///
    /// Accepts [`RbacGroupRetrieveParams`], or `rbac_group_id` alone instead of the struct, as in `retrieve("…")`.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let rbac_group = client
    ///     .beta()
    ///     .organization()
    ///     .rbac_groups()
    ///     .retrieve("rbac_group_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<RbacGroupRetrieveParams>,
    ) -> Call<BetaRbacGroup> {
        Call::new_json(
            &self.client,
            Borrow::<RbacGroupRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates an RBAC Group's name. Groups provisioned by an identity provider (source type `"scim"`)
    /// cannot be modified via the API.
    ///
    /// The RBAC Groups API is available to Claude Enterprise organizations only.
    ///
    /// `POST /v1/organizations/rbac_groups/{rbac_group_id}`
    ///
    /// Accepts [`RbacGroupUpdateParams`], or `rbac_group_id` alone instead of the struct, as in `update("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::rbac_groups::RbacGroupUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = RbacGroupUpdateParams::new("rbac_group_id").name("Engineering");
    /// let rbac_group = client
    ///     .beta()
    ///     .organization()
    ///     .rbac_groups()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(&self, params: impl IntoParams<RbacGroupUpdateParams>) -> Call<BetaRbacGroup> {
        Call::new_json(
            &self.client,
            Borrow::<RbacGroupUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists RBAC Groups in the Claude Enterprise tenant.
    ///
    /// The RBAC Groups API is available to Claude Enterprise organizations only.
    ///
    /// `GET /v1/organizations/rbac_groups`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::rbac_groups::RbacGroupListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .rbac_groups()
    ///     .list(RbacGroupListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(&self, params: impl IntoParams<RbacGroupListParams>) -> Call<Page<BetaRbacGroup>> {
        Call::new_page(
            &self.client,
            Borrow::<RbacGroupListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Deletes an RBAC Group. Groups provisioned by an identity provider (source type `"scim"`) cannot
    /// be deleted via the API while a directory is connected.
    ///
    /// The RBAC Groups API is available to Claude Enterprise organizations only.
    ///
    /// `DELETE /v1/organizations/rbac_groups/{rbac_group_id}`
    ///
    /// Accepts [`RbacGroupDeleteParams`], or `rbac_group_id` alone instead of the struct, as in `delete("…")`.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let deleted_rbac_group = client
    ///     .beta()
    ///     .organization()
    ///     .rbac_groups()
    ///     .delete("rbac_group_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(
        &self,
        params: impl IntoParams<RbacGroupDeleteParams>,
    ) -> Call<BetaDeletedRbacGroup> {
        Call::new_json(
            &self.client,
            Borrow::<RbacGroupDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }
}

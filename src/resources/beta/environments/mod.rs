// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    resources::beta::environments::work::Work,
    types::beta::environments::{
        BetaEnvironment, BetaEnvironmentDeleteResponse, EnvironmentArchiveParams,
        EnvironmentCreateParams, EnvironmentDeleteParams, EnvironmentListParams,
        EnvironmentRetrieveParams, EnvironmentUpdateParams,
    },
};

/// The `beta.environments.work` resource.
pub mod work;

/// The `beta.environments` resource.
///
/// This handle is returned by `client.beta().environments()`.
#[derive(Clone, Debug)]
pub struct Environments {
    pub(crate) client: Client,
}

impl Environments {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.environments.work` resource.
    #[must_use]
    #[inline]
    pub fn work(&self) -> Work {
        Work::new(self.client.clone())
    }

    /// Creates a new environment with the specified configuration.
    ///
    /// `POST /v1/environments`
    ///
    /// This method is not idempotent, so the request is retried only after a 429 response or a failure
    /// to connect.
    ///
    /// ```no_run
    /// use anthropic::types::beta::environments::EnvironmentCreateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = EnvironmentCreateParams::new("python-data-analysis");
    /// let environment = client.beta().environments().create(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(
        &self,
        params: impl IntoParams<EnvironmentCreateParams>,
    ) -> Call<BetaEnvironment> {
        Call::new_json(
            &self.client,
            Borrow::<EnvironmentCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Retrieves a specific environment by ID.
    ///
    /// `GET /v1/environments/{environment_id}`
    ///
    /// Accepts [`EnvironmentRetrieveParams`], or `environment_id` alone instead of the struct, as in
    /// `retrieve("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let environment = client
    ///     .beta()
    ///     .environments()
    ///     .retrieve("env_011CZkZ9X2dpNyB7HsEFoRfW")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<EnvironmentRetrieveParams>,
    ) -> Call<BetaEnvironment> {
        Call::new_json(
            &self.client,
            Borrow::<EnvironmentRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates an existing environment's configuration.
    ///
    /// `POST /v1/environments/{environment_id}`
    ///
    /// Accepts [`EnvironmentUpdateParams`], or `environment_id` alone instead of the struct, as in `update("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::types::beta::environments::EnvironmentUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = EnvironmentUpdateParams::new("env_011CZkZ9X2dpNyB7HsEFoRfW").name("name");
    /// let environment = client.beta().environments().update(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<EnvironmentUpdateParams>,
    ) -> Call<BetaEnvironment> {
        Call::new_json(
            &self.client,
            Borrow::<EnvironmentUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists environments with pagination support.
    ///
    /// `GET /v1/environments`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::environments::EnvironmentListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .environments()
    ///     .list(EnvironmentListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<EnvironmentListParams>,
    ) -> Call<Page<BetaEnvironment>> {
        Call::new_page(
            &self.client,
            Borrow::<EnvironmentListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Deletes an environment by ID. Returns a confirmation of the deletion.
    ///
    /// `DELETE /v1/environments/{environment_id}`
    ///
    /// Accepts [`EnvironmentDeleteParams`], or `environment_id` alone instead of the struct, as in `delete("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let environment_delete_response = client
    ///     .beta()
    ///     .environments()
    ///     .delete("env_011CZkZ9X2dpNyB7HsEFoRfW")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(
        &self,
        params: impl IntoParams<EnvironmentDeleteParams>,
    ) -> Call<BetaEnvironmentDeleteResponse> {
        Call::new_json(
            &self.client,
            Borrow::<EnvironmentDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Archives an environment by ID. Archived environments cannot be used to create new sessions.
    ///
    /// `POST /v1/environments/{environment_id}/archive`
    ///
    /// Accepts [`EnvironmentArchiveParams`], or `environment_id` alone instead of the struct, as in `archive("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let environment = client
    ///     .beta()
    ///     .environments()
    ///     .archive("env_011CZkZ9X2dpNyB7HsEFoRfW")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn archive(
        &self,
        params: impl IntoParams<EnvironmentArchiveParams>,
    ) -> Call<BetaEnvironment> {
        Call::new_json(
            &self.client,
            Borrow::<EnvironmentArchiveParams>::borrow(&params.into_params()).to_request(),
        )
    }
}

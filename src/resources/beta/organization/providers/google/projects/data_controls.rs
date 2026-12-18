// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    types::beta::organization::providers::google::projects::data_controls::{
        BetaGoogleManagedProjectDataControls, DataControlRetrieveParams, DataControlUpdateParams,
    },
};

/// The `beta.organization.providers.google.projects.data_controls` resource.
///
/// This handle is returned by `client.beta().organization().providers().google().projects().data_controls()`.
#[derive(Clone, Debug)]
pub struct DataControls {
    pub(crate) client: Client,
}

impl DataControls {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Gets a Google Cloud project's encryption keys and storage buckets for Claude on Google Cloud's
    /// Agent Platform, with each region's status.
    ///
    /// Your organization must have proved that it owns the project.
    ///
    /// `GET /v1/organizations/providers/google/projects/{project_number}/data_controls`
    ///
    /// Accepts [`DataControlRetrieveParams`], or `project_number` alone instead of the struct, as in
    /// `retrieve("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let google_managed_project_data_controls = client
    ///     .beta()
    ///     .organization()
    ///     .providers()
    ///     .google()
    ///     .projects()
    ///     .data_controls()
    ///     .retrieve("123456789012")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<DataControlRetrieveParams>,
    ) -> Call<BetaGoogleManagedProjectDataControls> {
        Call::new_json(
            &self.client,
            Borrow::<DataControlRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates google-managed project data controls.
    ///
    /// Turn a control on or off, or change the key or bucket set for a region. Controls and regions that
    /// you leave out stay as they are.
    ///
    /// Your organization must have proved that it owns the project. Only one organization at a time
    /// can have controls turned on for a project.
    ///
    /// **Requires a credential that identifies a user or a service account**: an OAuth access token with
    /// the `org:admin` scope, or an organization-scoped API key that belongs to a user or service account
    /// whose organization role can update these controls. The `admin`, `owner` and `primary_owner` roles
    /// can. An Admin API key gets a `403` error.
    ///
    /// `POST /v1/organizations/providers/google/projects/{project_number}/data_controls`
    ///
    /// Accepts [`DataControlUpdateParams`], or `project_number` alone instead of the struct, as in `update("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::providers::google::projects::data_controls::{
    ///     BetaGoogleManagedProjectCmekControlParams, DataControlUpdateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = DataControlUpdateParams::new("123456789012")
    ///     .cmek(BetaGoogleManagedProjectCmekControlParams::disabled());
    /// let google_managed_project_data_controls = client
    ///     .beta()
    ///     .organization()
    ///     .providers()
    ///     .google()
    ///     .projects()
    ///     .data_controls()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<DataControlUpdateParams>,
    ) -> Call<BetaGoogleManagedProjectDataControls> {
        Call::new_json(
            &self.client,
            Borrow::<DataControlUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }
}

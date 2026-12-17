// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    types::beta::user_profiles::providers::google::data_controls::{
        BetaGoogleManagedDataControls, DataControlRetrieveParams, DataControlUpdateParams,
    },
};

/// The `beta.user_profiles.providers.google.data_controls` resource.
///
/// This handle is returned by `client.beta().user_profiles().providers().google().data_controls()`.
#[derive(Clone, Debug)]
pub struct DataControls {
    pub(crate) client: Client,
}

impl DataControls {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Gets the profile's encryption keys and storage buckets for Claude on Google Cloud's Agent Platform,
    /// with each region's status.
    ///
    /// `GET /v1/user_profiles/{user_profile_id}/providers/google/data_controls`
    ///
    /// Accepts [`DataControlRetrieveParams`], or `user_profile_id` alone instead of the struct, as in
    /// `retrieve("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let google_managed_data_controls = client
    ///     .beta()
    ///     .user_profiles()
    ///     .providers()
    ///     .google()
    ///     .data_controls()
    ///     .retrieve("uprof_011CZkZCu8hGbp5mYRQgUmz9")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<DataControlRetrieveParams>,
    ) -> Call<BetaGoogleManagedDataControls> {
        Call::new_json(
            &self.client,
            Borrow::<DataControlRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates google-managed data controls.
    ///
    /// Turn a control on or off, or change the key or bucket set for a region. Controls and regions that
    /// you leave out stay as they are.
    ///
    /// `POST /v1/user_profiles/{user_profile_id}/providers/google/data_controls`
    ///
    /// Accepts [`DataControlUpdateParams`], or `user_profile_id` alone instead of the struct, as in `update("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::types::beta::user_profiles::providers::google::data_controls::{
    ///     BetaGoogleManagedCmekControlParams, DataControlUpdateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = DataControlUpdateParams::new("uprof_011CZkZCu8hGbp5mYRQgUmz9")
    ///     .cmek(BetaGoogleManagedCmekControlParams::enabled());
    /// let google_managed_data_controls = client
    ///     .beta()
    ///     .user_profiles()
    ///     .providers()
    ///     .google()
    ///     .data_controls()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<DataControlUpdateParams>,
    ) -> Call<BetaGoogleManagedDataControls> {
        Call::new_json(
            &self.client,
            Borrow::<DataControlUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }
}

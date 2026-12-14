// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::models::{BetaModelInfo, ModelListParams, ModelRetrieveParams},
};

/// The `beta.models` resource.
///
/// This handle is returned by `client.beta().models()`.
#[derive(Clone, Debug)]
pub struct Models {
    pub(crate) client: Client,
}

impl Models {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Gets a specific model.
    ///
    /// The Models API response can be used to determine information about a specific model or resolve
    /// a model alias to a model ID.
    ///
    /// `GET /v1/models/{model_id}`
    ///
    /// Accepts [`ModelRetrieveParams`], or `model_id` alone instead of the struct, as in `retrieve("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let model_info = client.beta().models().retrieve("model_id").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(&self, params: impl IntoParams<ModelRetrieveParams>) -> Call<BetaModelInfo> {
        Call::new_json(
            &self.client,
            Borrow::<ModelRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists available models.
    ///
    /// The Models API response can be used to determine which models are available for use in the API.
    /// More recently released models are listed first.
    ///
    /// `GET /v1/models`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::models::ModelListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client.beta().models().list(ModelListParams::new()).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(&self, params: impl IntoParams<ModelListParams>) -> Call<Page<BetaModelInfo>> {
        Call::new_page(
            &self.client,
            Borrow::<ModelListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE,
        )
    }
}

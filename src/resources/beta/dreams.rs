// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::dreams::{
        BetaDream, DreamArchiveParams, DreamCancelParams, DreamCreateParams, DreamListParams,
        DreamRetrieveParams,
    },
};

/// The `beta.dreams` resource.
///
/// This handle is returned by `client.beta().dreams()`.
#[derive(Clone, Debug)]
pub struct Dreams {
    pub(crate) client: Client,
}

impl Dreams {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Starts an asynchronous job that uses past sessions to produce a reorganized version of a memory
    /// store and get back the dream to poll for the result.
    ///
    /// By default the dream writes its result to a new memory store and doesn't change the input memory
    /// store. The response has `status` set to `pending` and an empty `outputs` array. Poll the dream
    /// until `status` is `completed`, `failed`, or `canceled`.
    ///
    /// See the [Dreams guide](https://platform.claude.com/docs/en/managed-agents/dreams#create-a-dream)
    /// to learn more about creating dreams.
    ///
    /// `POST /v1/dreams`
    ///
    /// ```no_run
    /// use anthropic::types::beta::dreams::{BetaDreamInput, DreamCreateParams};
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = DreamCreateParams::builder()
    ///     .inputs([BetaDreamInput::memory_store("memory_store_id")])
    ///     .model("model")
    ///     .build();
    /// let dream = client.beta().dreams().create(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(&self, params: impl IntoParams<DreamCreateParams>) -> Call<BetaDream> {
        Call::new_json(
            &self.client,
            Borrow::<DreamCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Gets a dream by ID to check its status, output memory store, and token usage.
    ///
    /// Archived dreams are returned too.
    ///
    /// See the [Dreams guide](https://platform.claude.com/docs/en/managed-agents/dreams#track-progress)
    /// for how to poll a dream and what each status means.
    ///
    /// `GET /v1/dreams/{dream_id}`
    ///
    /// Accepts [`DreamRetrieveParams`], or `dream_id` alone instead of the struct, as in `retrieve("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let dream = client.beta().dreams().retrieve("dream_id").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(&self, params: impl IntoParams<DreamRetrieveParams>) -> Call<BetaDream> {
        Call::new_json(
            &self.client,
            Borrow::<DreamRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists the dreams in the workspace, newest first.
    ///
    /// Archived dreams are left out unless `include_archived` is `true`.
    ///
    /// See the [Dreams guide](https://platform.claude.com/docs/en/managed-agents/dreams#list-dreams)
    /// for how to page through dreams.
    ///
    /// `GET /v1/dreams`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::dreams::DreamListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client.beta().dreams().list(DreamListParams::new()).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(&self, params: impl IntoParams<DreamListParams>) -> Call<Page<BetaDream>> {
        Call::new_page(
            &self.client,
            Borrow::<DreamListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Archives a dream.
    ///
    /// Hide a `completed`, `failed`, or `canceled` dream from the default list of dreams.
    ///
    /// Archiving a `pending` or `running` dream returns a 400 error, so cancel it first. Archiving an
    /// archived dream returns it unchanged. An archived dream can still be fetched by ID. Archiving can't
    /// be undone.
    ///
    /// See the [Dreams guide](https://platform.claude.com/docs/en/managed-agents/dreams#archive-a-dream)
    /// to learn more about archiving dreams.
    ///
    /// `POST /v1/dreams/{dream_id}/archive`
    ///
    /// Accepts [`DreamArchiveParams`], or `dream_id` alone instead of the struct, as in `archive("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let dream = client.beta().dreams().archive("dream_id").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn archive(&self, params: impl IntoParams<DreamArchiveParams>) -> Call<BetaDream> {
        Call::new_json(
            &self.client,
            Borrow::<DreamArchiveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Stops a `pending` or `running` dream.
    ///
    /// The response shows `status` as `canceled`, unless the dream reached `completed` or `failed` first.
    /// `usage` can keep changing after the response. Canceling a `canceled` dream returns it unchanged.
    /// Canceling a `completed` or `failed` dream returns a 400 error.
    ///
    /// See the [Dreams guide](https://platform.claude.com/docs/en/managed-agents/dreams#cancel-a-dream)
    /// to learn more about canceling dreams.
    ///
    /// `POST /v1/dreams/{dream_id}/cancel`
    ///
    /// Accepts [`DreamCancelParams`], or `dream_id` alone instead of the struct, as in `cancel("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let dream = client.beta().dreams().cancel("dream_id").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn cancel(&self, params: impl IntoParams<DreamCancelParams>) -> Call<BetaDream> {
        Call::new_json(
            &self.client,
            Borrow::<DreamCancelParams>::borrow(&params.into_params()).to_request(),
        )
    }
}

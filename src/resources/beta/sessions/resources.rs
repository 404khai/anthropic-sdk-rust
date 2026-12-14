// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::sessions::resources::{
        BetaManagedAgentsDeleteSessionResource, BetaManagedAgentsFileResource,
        BetaManagedAgentsGetSessionResource, BetaManagedAgentsSessionResource,
        BetaManagedAgentsUpdateSessionResource, ResourceAddParams, ResourceDeleteParams,
        ResourceListParams, ResourceRetrieveParams, ResourceUpdateParams,
    },
};

/// The `beta.sessions.resources` resource.
///
/// This handle is returned by `client.beta().sessions().resources()`.
#[derive(Clone, Debug)]
pub struct Resources {
    pub(crate) client: Client,
}

impl Resources {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Gets a session resource.
    ///
    /// `GET /v1/sessions/{session_id}/resources/{resource_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::sessions::resources::ResourceRetrieveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = ResourceRetrieveParams::builder()
    ///     .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
    ///     .resource_id("sesrsc_011CZkZBJq5dWxk9fVLNcPht")
    ///     .build();
    /// let get_session_resource = client
    ///     .beta()
    ///     .sessions()
    ///     .resources()
    ///     .retrieve(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<ResourceRetrieveParams>,
    ) -> Call<BetaManagedAgentsGetSessionResource> {
        Call::new_json(
            &self.client,
            Borrow::<ResourceRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates a session resource.
    ///
    /// `POST /v1/sessions/{session_id}/resources/{resource_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::sessions::resources::ResourceUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = ResourceUpdateParams::builder()
    ///     .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
    ///     .resource_id("sesrsc_011CZkZBJq5dWxk9fVLNcPht")
    ///     .authorization_token("ghp_exampletoken")
    ///     .build();
    /// let update_session_resource = client.beta().sessions().resources().update(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<ResourceUpdateParams>,
    ) -> Call<BetaManagedAgentsUpdateSessionResource> {
        Call::new_json(
            &self.client,
            Borrow::<ResourceUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists session resources.
    ///
    /// `GET /v1/sessions/{session_id}/resources`
    ///
    /// Accepts [`ResourceListParams`], or `session_id` alone instead of the struct, as in `list("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .sessions()
    ///     .resources()
    ///     .list("sesn_011CZkZAtmR3yMPDzynEDxu7")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<ResourceListParams>,
    ) -> Call<Page<BetaManagedAgentsSessionResource>> {
        Call::new_page(
            &self.client,
            Borrow::<ResourceListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Deletes a session resource.
    ///
    /// `DELETE /v1/sessions/{session_id}/resources/{resource_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::sessions::resources::ResourceDeleteParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = ResourceDeleteParams::builder()
    ///     .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
    ///     .resource_id("sesrsc_011CZkZBJq5dWxk9fVLNcPht")
    ///     .build();
    /// let delete_session_resource = client.beta().sessions().resources().delete(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(
        &self,
        params: impl IntoParams<ResourceDeleteParams>,
    ) -> Call<BetaManagedAgentsDeleteSessionResource> {
        Call::new_json(
            &self.client,
            Borrow::<ResourceDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Adds a session resource.
    ///
    /// `POST /v1/sessions/{session_id}/resources`
    ///
    /// ```no_run
    /// use anthropic::types::beta::sessions::resources::{ResourceAddBody, ResourceAddParams};
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = ResourceAddParams::builder()
    ///     .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
    ///     .body(ResourceAddBody::file("file_011CNha8iCJcU1wXNR6q4V8w"))
    ///     .build();
    /// let file_resource = client.beta().sessions().resources().add(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn add(
        &self,
        params: impl IntoParams<ResourceAddParams>,
    ) -> Call<BetaManagedAgentsFileResource> {
        Call::new_json(
            &self.client,
            Borrow::<ResourceAddParams>::borrow(&params.into_params()).to_request(),
        )
    }
}

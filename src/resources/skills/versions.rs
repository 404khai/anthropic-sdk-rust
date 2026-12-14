// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::skills::versions::{
        DeletedSkillVersion, SkillVersion, VersionCreateParams, VersionDeleteParams,
        VersionListParams, VersionRetrieveParams,
    },
};

/// The `skills.versions` resource.
///
/// This handle is returned by `client.skills().versions()`.
#[derive(Clone, Debug)]
pub struct Versions {
    pub(crate) client: Client,
}

impl Versions {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Creates a skill version.
    ///
    /// `POST /v1/skills/{skill_id}/versions`
    ///
    /// This method is not idempotent, so the request is retried only after a 429 response or a failure
    /// to connect.
    ///
    /// ```no_run
    /// use anthropic::{Upload, types::skills::versions::VersionCreateParams};
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = VersionCreateParams::builder()
    ///     .skill_id("skill_id")
    ///     .files([Upload::from_bytes("Example data", "file.txt")])
    ///     .build();
    /// let skill_version = client.skills().versions().create(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    #[inline]
    pub fn create(&self, params: VersionCreateParams) -> Call<SkillVersion> {
        Call::new_json(&self.client, params.into_request())
    }

    /// Gets a skill version.
    ///
    /// `GET /v1/skills/{skill_id}/versions/{version}`
    ///
    /// ```no_run
    /// use anthropic::types::skills::versions::VersionRetrieveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = VersionRetrieveParams::builder()
    ///     .skill_id("skill_id")
    ///     .version("version")
    ///     .build();
    /// let skill_version = client.skills().versions().retrieve(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(&self, params: impl IntoParams<VersionRetrieveParams>) -> Call<SkillVersion> {
        Call::new_json(
            &self.client,
            Borrow::<VersionRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists skill versions.
    ///
    /// `GET /v1/skills/{skill_id}/versions`
    ///
    /// Accepts [`VersionListParams`], or `skill_id` alone instead of the struct, as in `list("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client.skills().versions().list("skill_id").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(&self, params: impl IntoParams<VersionListParams>) -> Call<Page<SkillVersion>> {
        Call::new_page(
            &self.client,
            Borrow::<VersionListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Deletes a skill version.
    ///
    /// `DELETE /v1/skills/{skill_id}/versions/{version}`
    ///
    /// ```no_run
    /// use anthropic::types::skills::versions::VersionDeleteParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = VersionDeleteParams::builder()
    ///     .skill_id("skill_id")
    ///     .version("version")
    ///     .build();
    /// let deleted_skill_version = client.skills().versions().delete(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(
        &self,
        params: impl IntoParams<VersionDeleteParams>,
    ) -> Call<DeletedSkillVersion> {
        Call::new_json(
            &self.client,
            Borrow::<VersionDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }
}

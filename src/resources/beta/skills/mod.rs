// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    resources::beta::skills::versions::Versions,
    types::beta::skills::{
        BetaDeletedSkill, BetaSkill, SkillCreateParams, SkillDeleteParams, SkillListParams,
        SkillRetrieveParams,
    },
};

/// The `beta.skills.versions` resource.
pub mod versions;

/// The `beta.skills` resource.
///
/// This handle is returned by `client.beta().skills()`.
#[derive(Clone, Debug)]
pub struct Skills {
    pub(crate) client: Client,
}

impl Skills {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.skills.versions` resource.
    #[must_use]
    #[inline]
    pub fn versions(&self) -> Versions {
        Versions::new(self.client.clone())
    }

    /// Creates a skill.
    ///
    /// `POST /v1/skills`
    ///
    /// Accepts [`SkillCreateParams`], or `files` alone instead of the struct, as in `create(files)`.
    /// Use the struct to set optional parameters.
    ///
    /// This method is not idempotent, so the request is retried only after a 429 response or a failure
    /// to connect.
    ///
    /// ```no_run
    /// use anthropic::Upload;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let skill = client
    ///     .beta()
    ///     .skills()
    ///     .create(vec![Upload::from_bytes("Example data", "file.txt")])
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(&self, params: impl Into<SkillCreateParams>) -> Call<BetaSkill> {
        Call::new_json(&self.client, params.into().into_request())
    }

    /// Gets a skill.
    ///
    /// `GET /v1/skills/{skill_id}`
    ///
    /// Accepts [`SkillRetrieveParams`], or `skill_id` alone instead of the struct, as in `retrieve("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let skill = client.beta().skills().retrieve("skill_id").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(&self, params: impl IntoParams<SkillRetrieveParams>) -> Call<BetaSkill> {
        Call::new_json(
            &self.client,
            Borrow::<SkillRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists skills.
    ///
    /// `GET /v1/skills`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::skills::SkillListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client.beta().skills().list(SkillListParams::new()).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(&self, params: impl IntoParams<SkillListParams>) -> Call<Page<BetaSkill>> {
        Call::new_page(
            &self.client,
            Borrow::<SkillListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Deletes a skill.
    ///
    /// `DELETE /v1/skills/{skill_id}`
    ///
    /// Accepts [`SkillDeleteParams`], or `skill_id` alone instead of the struct, as in `delete("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let deleted_skill = client.beta().skills().delete("skill_id").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(&self, params: impl IntoParams<SkillDeleteParams>) -> Call<BetaDeletedSkill> {
        Call::new_json(
            &self.client,
            Borrow::<SkillDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }
}

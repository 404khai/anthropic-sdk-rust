// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    types::beta::organization::apps::projects::tags::{
        BetaProjectTags, TagRetrieveParams, TagUpdateParams,
    },
};

/// The `beta.organization.apps.projects.tags` resource.
///
/// This handle is returned by `client.beta().organization().apps().projects().tags()`.
#[derive(Clone, Debug)]
pub struct Tags {
    pub(crate) client: Client,
}

impl Tags {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Retrieves a project's tags.
    ///
    /// Not every project can have tags. See [Which projects can have tags](https://platform.claude.com/docs/en/manage-claude/project-tags#which-projects-can-have-tags).
    ///
    /// **Accepted credentials:** an organization-level Admin API key with the `read:project_tags` scope.
    ///
    /// Every request must include the beta header `anthropic-beta: ce-project-tags-2026-10-09`. The SDKs
    /// and the `ant` CLI send it for you. A request without it, or from an organization that doesn't
    /// have access to project tags, returns `404`. The Admin API for project tags is in beta for eligible
    /// Claude Enterprise organizations. See [Before you begin](https://platform.claude.com/docs/en/manage-claude/project-tags#before-you-begin).
    ///
    /// `GET /v1/organizations/apps/projects/{claude_project_id}/tags`
    ///
    /// Accepts [`TagRetrieveParams`], or `claude_project_id` alone instead of the struct, as in `retrieve("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let project_tags = client
    ///     .beta()
    ///     .organization()
    ///     .apps()
    ///     .projects()
    ///     .tags()
    ///     .retrieve("claude_project_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(&self, params: impl IntoParams<TagRetrieveParams>) -> Call<BetaProjectTags> {
        Call::new_json(
            &self.client,
            Borrow::<TagRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Sets or removes a project's tags, merging the changes into the tags it has. Values for keys you
    /// don't name are kept.
    ///
    /// Not every project can have tags. See [Which projects can have tags](https://platform.claude.com/docs/en/manage-claude/project-tags#which-projects-can-have-tags).
    ///
    /// A tag set with an upgraded project's classic ID stays on the classic project and doesn't reach
    /// the upgraded project.
    ///
    /// On the project that the request names, all of the changes apply, or none do. A project can have
    /// values for at most 16 tag keys, archived keys included. The limit applies to the result, so one
    /// request can remove a tag and add another.
    ///
    /// **Accepted credentials:** an organization-level Admin API key with the `write:project_tags` scope.
    ///
    /// Every request must include the beta header `anthropic-beta: ce-project-tags-2026-10-09`. The SDKs
    /// and the `ant` CLI send it for you. A request without it, or from an organization that doesn't
    /// have access to project tags, returns `404`. The Admin API for project tags is in beta for eligible
    /// Claude Enterprise organizations. See [Before you begin](https://platform.claude.com/docs/en/manage-claude/project-tags#before-you-begin).
    ///
    /// A write that returns `503` may have applied. Retrying it is safe.
    ///
    /// `POST /v1/organizations/apps/projects/{claude_project_id}/tags`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::apps::projects::tags::TagUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = TagUpdateParams::builder()
    ///     .claude_project_id("claude_project_id")
    ///     .tags([("foo".to_string(), Some("x".to_string()))])
    ///     .build();
    /// let project_tags = client
    ///     .beta()
    ///     .organization()
    ///     .apps()
    ///     .projects()
    ///     .tags()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(&self, params: impl IntoParams<TagUpdateParams>) -> Call<BetaProjectTags> {
        Call::new_json(
            &self.client,
            Borrow::<TagUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }
}

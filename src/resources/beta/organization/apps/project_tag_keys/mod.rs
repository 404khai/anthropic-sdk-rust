// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    resources::beta::organization::apps::project_tag_keys::values::Values,
    types::beta::organization::apps::project_tag_keys::{
        BetaProjectTagKey, ProjectTagKeyListParams, ProjectTagKeyRetrieveParams,
    },
};

/// The `beta.organization.apps.project_tag_keys.values` resource.
pub mod values;

/// The `beta.organization.apps.project_tag_keys` resource.
///
/// This handle is returned by `client.beta().organization().apps().project_tag_keys()`.
#[derive(Clone, Debug)]
pub struct ProjectTagKeys {
    pub(crate) client: Client,
}

impl ProjectTagKeys {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.organization.apps.project_tag_keys.values` resource.
    #[must_use]
    #[inline]
    pub fn values(&self) -> Values {
        Values::new(self.client.clone())
    }

    /// Retrieves a tag key, archived or not.
    ///
    /// **Accepted credentials:** an organization-level Admin API key with the `read:project_tags` scope.
    ///
    /// Every request must include the beta header `anthropic-beta: ce-project-tags-2026-10-09`. The SDKs
    /// and the `ant` CLI send it for you. A request without it, or from an organization that doesn't
    /// have access to project tags, returns `404`. The Admin API for project tags is in beta for eligible
    /// Claude Enterprise organizations. See [Before you begin](https://platform.claude.com/docs/en/manage-claude/project-tags#before-you-begin).
    ///
    /// `GET /v1/organizations/apps/project_tag_keys/{project_tag_key_id}`
    ///
    /// Accepts [`ProjectTagKeyRetrieveParams`], or `project_tag_key_id` alone instead of the struct,
    /// as in `retrieve("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let project_tag_key = client
    ///     .beta()
    ///     .organization()
    ///     .apps()
    ///     .project_tag_keys()
    ///     .retrieve("project_tag_key_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<ProjectTagKeyRetrieveParams>,
    ) -> Call<BetaProjectTagKey> {
        Call::new_json(
            &self.client,
            Borrow::<ProjectTagKeyRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists the organization's tag keys, newest first.
    ///
    /// **Accepted credentials:** an organization-level Admin API key with the `read:project_tags` scope.
    ///
    /// Every request must include the beta header `anthropic-beta: ce-project-tags-2026-10-09`. The SDKs
    /// and the `ant` CLI send it for you. A request without it, or from an organization that doesn't
    /// have access to project tags, returns `404`. The Admin API for project tags is in beta for eligible
    /// Claude Enterprise organizations. See [Before you begin](https://platform.claude.com/docs/en/manage-claude/project-tags#before-you-begin).
    ///
    /// `GET /v1/organizations/apps/project_tag_keys`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::apps::project_tag_keys::ProjectTagKeyListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .apps()
    ///     .project_tag_keys()
    ///     .list(ProjectTagKeyListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<ProjectTagKeyListParams>,
    ) -> Call<Page<BetaProjectTagKey>> {
        Call::new_page(
            &self.client,
            Borrow::<ProjectTagKeyListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }
}

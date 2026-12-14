// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::apps::project_tag_keys::values::{
        BetaProjectTagValue, ValueCreateParams, ValueListParams,
    },
};

/// The `beta.organization.apps.project_tag_keys.values` resource.
///
/// This handle is returned by `client.beta().organization().apps().project_tag_keys().values()`.
#[derive(Clone, Debug)]
pub struct Values {
    pub(crate) client: Client,
}

impl Values {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Adds a value to a tag key's list. A value that's already on the list is returned unchanged. If
    /// it's archived, it stays archived, so check `archived_at` in the response.
    ///
    /// If the key's `allow_any_value` is `true`, the request returns a `400` with error code `tag_key_not_list`.
    /// If the key is archived, it returns a `400` with error code `tag_key_archived`.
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
    /// `POST /v1/organizations/apps/project_tag_keys/{project_tag_key_id}/values`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::apps::project_tag_keys::values::ValueCreateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = ValueCreateParams::builder()
    ///     .project_tag_key_id("project_tag_key_id")
    ///     .value("value")
    ///     .build();
    /// let project_tag_value = client
    ///     .beta()
    ///     .organization()
    ///     .apps()
    ///     .project_tag_keys()
    ///     .values()
    ///     .create(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(&self, params: impl IntoParams<ValueCreateParams>) -> Call<BetaProjectTagValue> {
        Call::new_json(
            &self.client,
            Borrow::<ValueCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists the values on a tag key's list, ordered by their lower-case form.
    ///
    /// If the key's `allow_any_value` is `true`, the request returns a `400` with error code `tag_key_not_list`,
    /// even if the key still has a list from before it was switched to allow any value.
    ///
    /// **Accepted credentials:** an organization-level Admin API key with the `read:project_tags` scope.
    ///
    /// Every request must include the beta header `anthropic-beta: ce-project-tags-2026-10-09`. The SDKs
    /// and the `ant` CLI send it for you. A request without it, or from an organization that doesn't
    /// have access to project tags, returns `404`. The Admin API for project tags is in beta for eligible
    /// Claude Enterprise organizations. See [Before you begin](https://platform.claude.com/docs/en/manage-claude/project-tags#before-you-begin).
    ///
    /// `GET /v1/organizations/apps/project_tag_keys/{project_tag_key_id}/values`
    ///
    /// Accepts [`ValueListParams`], or `project_tag_key_id` alone instead of the struct, as in `list("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .apps()
    ///     .project_tag_keys()
    ///     .values()
    ///     .list("project_tag_key_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<ValueListParams>,
    ) -> Call<Page<BetaProjectTagValue>> {
        Call::new_page(
            &self.client,
            Borrow::<ValueListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }
}

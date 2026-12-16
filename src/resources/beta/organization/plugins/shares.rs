// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::plugins::shares::{BetaPluginShare, ShareListParams},
};

/// The `beta.organization.plugins.shares` resource.
///
/// This handle is returned by `client.beta().organization().plugins().shares()`.
#[derive(Clone, Debug)]
pub struct Shares {
    pub(crate) client: Client,
}

impl Shares {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Lists the shares the owner of a member-owned Plugin has given — to every member of the organization,
    /// to an RBAC Group, or to one member — most recently granted first.
    ///
    /// Shares are read-only in this API: members give and withdraw them in claude.ai. The Plugin's `owner`
    /// gave each share listed. An organization-owned Plugin has installation settings instead of shares,
    /// so this path returns 404 for one.
    ///
    /// **Accepted credentials:** an Admin API key with the `read:plugins` or `read:org_audit` scope,
    /// or a Compliance Access Key with the `read:compliance_org_data` scope. That scope is accepted only
    /// while the Compliance API is enabled.
    ///
    /// **Rate limit:** 300 requests per minute for the organization the key was created in (the parent
    /// organization, if the key has no organization of its own), shared by all Plugins API `GET` and
    /// validation requests.
    ///
    /// The `anthropic-beta: ce-plugins-2026-09-01` header is accepted but not required. A request without
    /// it must send `anthropic-version`. The Plugins API is available to Claude Enterprise organizations
    /// only. It is not available to Claude Platform (Claude Console) organizations, or to organizations
    /// with HIPAA readiness enabled.
    ///
    /// `GET /v1/organizations/plugins/{plugin_id}/shares`
    ///
    /// Accepts [`ShareListParams`], or `plugin_id` alone instead of the struct, as in `list("…")`. Use
    /// the struct to set optional parameters.
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .plugins()
    ///     .shares()
    ///     .list("plugin_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(&self, params: impl IntoParams<ShareListParams>) -> Call<Page<BetaPluginShare>> {
        Call::new_page(
            &self.client,
            Borrow::<ShareListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }
}

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::federation::rules::{
        BetaFederationRuleWorkspace,
        workspaces::{
            WorkspaceAddParams, WorkspaceListParams, WorkspaceRemoveParams, WorkspaceRemoveResponse,
        },
    },
};

/// The `beta.organization.federation.rules.workspaces` resource.
///
/// This handle is returned by `client.beta().organization().federation().rules().workspaces()`.
#[derive(Clone, Debug)]
pub struct Workspaces {
    pub(crate) client: Client,
}

impl Workspaces {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Lists federation rule workspaces.
    ///
    /// **Requires an OAuth access token with the `org:admin` scope**, from `ant auth login --scope org:admin`
    /// or a workload identity federation rule; Admin API keys are not accepted. See [Manage WIF with
    /// the Admin API](https://platform.claude.com/docs/en/manage-claude/wif-admin-api).
    ///
    /// List workspaces where this federation rule is enabled.
    ///
    /// Returns all workspace enablements in a single response; the `limit` and `page` parameters are
    /// accepted but have no effect, and `next_page` is always `null`. Returns explicit per-workspace
    /// enablements only; for rules with `applies_to_all_workspaces` or a legacy single `workspace_id`,
    /// check those fields on the rule itself.
    ///
    /// `GET /v1/organizations/federation_rules/{federation_rule_id}/workspaces`
    ///
    /// Accepts [`WorkspaceListParams`], or `federation_rule_id` alone instead of the struct, as in `list("…")`.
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
    ///     .federation()
    ///     .rules()
    ///     .workspaces()
    ///     .list("federation_rule_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<WorkspaceListParams>,
    ) -> Call<Page<BetaFederationRuleWorkspace>> {
        Call::new_page(
            &self.client,
            Borrow::<WorkspaceListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Adds a federation rule workspace.
    ///
    /// **Requires an OAuth access token with the `org:admin` scope**, from `ant auth login --scope org:admin`
    /// or a workload identity federation rule; Admin API keys are not accepted. See [Manage WIF with
    /// the Admin API](https://platform.claude.com/docs/en/manage-claude/wif-admin-api).
    ///
    /// Enable a federation rule for a workspace.
    ///
    /// Idempotent; re-enabling returns the existing enablement. The rule and workspace must both belong
    /// to your organization. Membership of the rule's target service account in this workspace is not
    /// checked at enablement: token exchange into this workspace is rejected unless the target is a member
    /// (it is implicitly a member of the default workspace). Archived rules are rejected with 400\. OAuth
    /// callers may only manage rules whose `oauth_scope` is `workspace:developer` or `workspace:inference`;
    /// other scopes require a Console session.
    ///
    /// `POST /v1/organizations/federation_rules/{federation_rule_id}/workspaces`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::federation::rules::workspaces::WorkspaceAddParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = WorkspaceAddParams::builder()
    ///     .federation_rule_id("federation_rule_id")
    ///     .workspace_id("wrkspc_01AbCdEfGhJkLmNpQrStUvWx")
    ///     .build();
    /// let federation_rule_workspace = client
    ///     .beta()
    ///     .organization()
    ///     .federation()
    ///     .rules()
    ///     .workspaces()
    ///     .add(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn add(
        &self,
        params: impl IntoParams<WorkspaceAddParams>,
    ) -> Call<BetaFederationRuleWorkspace> {
        Call::new_json(
            &self.client,
            Borrow::<WorkspaceAddParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Removes a federation rule workspace.
    ///
    /// **Requires an OAuth access token with the `org:admin` scope**, from `ant auth login --scope org:admin`
    /// or a workload identity federation rule; Admin API keys are not accepted. See [Manage WIF with
    /// the Admin API](https://platform.claude.com/docs/en/manage-claude/wif-admin-api).
    ///
    /// Disable a federation rule for a workspace.
    ///
    /// Idempotent; succeeds even if the enablement was already removed. OAuth callers may only manage
    /// rules whose `oauth_scope` is `workspace:developer` or `workspace:inference`; other scopes require
    /// a Console session.
    ///
    /// `DELETE /v1/organizations/federation_rules/{federation_rule_id}/workspaces/{workspace_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::federation::rules::workspaces::WorkspaceRemoveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = WorkspaceRemoveParams::builder()
    ///     .federation_rule_id("federation_rule_id")
    ///     .workspace_id("workspace_id")
    ///     .build();
    /// let workspace = client
    ///     .beta()
    ///     .organization()
    ///     .federation()
    ///     .rules()
    ///     .workspaces()
    ///     .remove(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn remove(
        &self,
        params: impl IntoParams<WorkspaceRemoveParams>,
    ) -> Call<WorkspaceRemoveResponse> {
        Call::new_json(
            &self.client,
            Borrow::<WorkspaceRemoveParams>::borrow(&params.into_params()).to_request(),
        )
    }
}

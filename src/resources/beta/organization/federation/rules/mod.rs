// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    resources::beta::organization::federation::rules::workspaces::Workspaces,
    types::beta::organization::federation::rules::{
        BetaFederationRule, RuleArchiveParams, RuleCreateParams, RuleListParams,
        RuleRetrieveParams, RuleUpdateParams,
    },
};

/// The `beta.organization.federation.rules.workspaces` resource.
pub mod workspaces;

/// The `beta.organization.federation.rules` resource.
///
/// This handle is returned by `client.beta().organization().federation().rules()`.
#[derive(Clone, Debug)]
pub struct Rules {
    pub(crate) client: Client,
}

impl Rules {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.organization.federation.rules.workspaces` resource.
    #[must_use]
    #[inline]
    pub fn workspaces(&self) -> Workspaces {
        Workspaces::new(self.client.clone())
    }

    /// Creates a federation rule.
    ///
    /// **Requires an OAuth access token with the `org:admin` scope**, from `ant auth login --scope org:admin`
    /// or a workload identity federation rule; Admin API keys are not accepted. See [Manage WIF with
    /// the Admin API](https://platform.claude.com/docs/en/manage-claude/wif-admin-api).
    ///
    /// Create a federation rule owned by your organization.
    ///
    /// The referenced issuer and the target service account must already exist in the same organization;
    /// invalid references are rejected with a 400 error. The workspace reference is validated. Membership
    /// is not checked at rule creation: token exchange resolves a single enabled workspace per call
    /// and is rejected unless the target service account is a member of that workspace (it is implicitly
    /// a member of the default workspace). Rules on well-known shared issuers (GitHub Actions, GitLab,
    /// Buildkite, Terraform Cloud, Google) must constrain tenant identity via an identity-bearing claim,
    /// a tenant-pinning subject prefix (such as `repo:YOUR_ORG/...`), or a CEL condition referencing
    /// one of those identity claims (e.g. `claims.repository_owner`). OAuth callers may only manage rules
    /// whose `oauth_scope` is `workspace:developer` or `workspace:inference`; other scopes require a
    /// Console session.
    ///
    /// `POST /v1/organizations/federation_rules`
    ///
    /// This method is not idempotent, so the request is retried only after a 429 response or a failure
    /// to connect.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::federation::rules::{
    ///     BetaFederationRuleMatch, BetaFederationRuleTarget, RuleCreateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = RuleCreateParams::builder()
    ///     .issuer_id("fdis_01SDCCSbTxrXDpWc1phhtcfK")
    ///     .rule_match(BetaFederationRuleMatch::new())
    ///     .name("prod-deploy-pipeline")
    ///     .oauth_scope("workspace:developer")
    ///     .target(BetaFederationRuleTarget::service_account(
    ///         "svac_01SDCCSbTxrXDpWc1phhtcfK",
    ///     ))
    ///     .build();
    /// let federation_rule = client
    ///     .beta()
    ///     .organization()
    ///     .federation()
    ///     .rules()
    ///     .create(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(&self, params: impl IntoParams<RuleCreateParams>) -> Call<BetaFederationRule> {
        Call::new_json(
            &self.client,
            Borrow::<RuleCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Gets a federation rule.
    ///
    /// **Requires an OAuth access token with the `org:admin` scope**, from `ant auth login --scope org:admin`
    /// or a workload identity federation rule; Admin API keys are not accepted. See [Manage WIF with
    /// the Admin API](https://platform.claude.com/docs/en/manage-claude/wif-admin-api).
    ///
    /// Retrieve a federation rule by its ID (`fdrl_...`).
    ///
    /// `GET /v1/organizations/federation_rules/{federation_rule_id}`
    ///
    /// Accepts [`RuleRetrieveParams`], or `federation_rule_id` alone instead of the struct, as in `retrieve("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let federation_rule = client
    ///     .beta()
    ///     .organization()
    ///     .federation()
    ///     .rules()
    ///     .retrieve("federation_rule_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<RuleRetrieveParams>,
    ) -> Call<BetaFederationRule> {
        Call::new_json(
            &self.client,
            Borrow::<RuleRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates a federation rule.
    ///
    /// **Requires an OAuth access token with the `org:admin` scope**, from `ant auth login --scope org:admin`
    /// or a workload identity federation rule; Admin API keys are not accepted. See [Manage WIF with
    /// the Admin API](https://platform.claude.com/docs/en/manage-claude/wif-admin-api).
    ///
    /// Partially update a federation rule.
    ///
    /// `issuer_id` is immutable. `match` and `target` are replaced as whole objects when set. Referenced
    /// service accounts and workspaces must exist in your organization; invalid references are rejected
    /// with a 400 error. Archived rules cannot be updated; this returns 400\. Create a new rule instead.
    /// Rules on well-known shared issuers (GitHub Actions, GitLab, Buildkite, Terraform Cloud, Google)
    /// must constrain tenant identity via an identity-bearing claim, a tenant-pinning subject prefix
    /// (such as `repo:YOUR_ORG/...`), or a CEL condition referencing one of those identity claims (e.g.
    /// `claims.repository_owner`). On these issuers the requirement is re-checked on every update; if
    /// an existing rule's stored match does not yet constrain tenant identity, any update (even a rename
    /// or description change) must also supply a conforming `match` in the same request. OAuth callers
    /// may only manage rules whose `oauth_scope` is `workspace:developer` or `workspace:inference`; other
    /// scopes require a Console session.
    ///
    /// `POST /v1/organizations/federation_rules/{federation_rule_id}`
    ///
    /// Accepts [`RuleUpdateParams`], or `federation_rule_id` alone instead of the struct, as in `update("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::federation::rules::RuleUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = RuleUpdateParams::new("federation_rule_id").name("name");
    /// let federation_rule = client
    ///     .beta()
    ///     .organization()
    ///     .federation()
    ///     .rules()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(&self, params: impl IntoParams<RuleUpdateParams>) -> Call<BetaFederationRule> {
        Call::new_json(
            &self.client,
            Borrow::<RuleUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists federation rules.
    ///
    /// **Requires an OAuth access token with the `org:admin` scope**, from `ant auth login --scope org:admin`
    /// or a workload identity federation rule; Admin API keys are not accepted. See [Manage WIF with
    /// the Admin API](https://platform.claude.com/docs/en/manage-claude/wif-admin-api).
    ///
    /// List federation rules in your organization.
    ///
    /// Optionally filter by issuer with `issuer_id`. Archived rules are excluded unless `include_archived=true`.
    ///
    /// `GET /v1/organizations/federation_rules`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::federation::rules::RuleListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .federation()
    ///     .rules()
    ///     .list(RuleListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(&self, params: impl IntoParams<RuleListParams>) -> Call<Page<BetaFederationRule>> {
        Call::new_page(
            &self.client,
            Borrow::<RuleListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Archives a federation rule.
    ///
    /// **Requires an OAuth access token with the `org:admin` scope**, from `ant auth login --scope org:admin`
    /// or a workload identity federation rule; Admin API keys are not accepted. See [Manage WIF with
    /// the Admin API](https://platform.claude.com/docs/en/manage-claude/wif-admin-api).
    ///
    /// Archive a federation rule.
    ///
    /// Token exchange through this rule stops immediately. Idempotent; re-archiving returns the rule
    /// with its original `archived_at`. Archiving clears the rule's workspace targeting (`workspace_id`
    /// and `workspace_ids` are emptied). Tokens already minted before archive remain valid until they
    /// expire. OAuth callers may only manage rules whose `oauth_scope` is `workspace:developer` or `workspace:inference`;
    /// other scopes require a Console session.
    ///
    /// `POST /v1/organizations/federation_rules/{federation_rule_id}/archive`
    ///
    /// Accepts [`RuleArchiveParams`], or `federation_rule_id` alone instead of the struct, as in `archive("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let federation_rule = client
    ///     .beta()
    ///     .organization()
    ///     .federation()
    ///     .rules()
    ///     .archive("federation_rule_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn archive(&self, params: impl IntoParams<RuleArchiveParams>) -> Call<BetaFederationRule> {
        Call::new_json(
            &self.client,
            Borrow::<RuleArchiveParams>::borrow(&params.into_params()).to_request(),
        )
    }
}

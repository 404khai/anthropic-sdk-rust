// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    resources::beta::organization::service_accounts::workspaces::Workspaces,
    types::beta::organization::service_accounts::{
        BetaServiceAccount, ServiceAccountArchiveParams, ServiceAccountCreateParams,
        ServiceAccountListParams, ServiceAccountRetrieveParams, ServiceAccountUpdateParams,
    },
};

/// The `beta.organization.service_accounts.workspaces` resource.
pub mod workspaces;

/// The `beta.organization.service_accounts` resource.
///
/// This handle is returned by `client.beta().organization().service_accounts()`.
#[derive(Clone, Debug)]
pub struct ServiceAccounts {
    pub(crate) client: Client,
}

impl ServiceAccounts {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.organization.service_accounts.workspaces` resource.
    #[must_use]
    #[inline]
    pub fn workspaces(&self) -> Workspaces {
        Workspaces::new(self.client.clone())
    }

    /// Creates a service account.
    ///
    /// **Requires an OAuth access token with the `org:admin` scope**, from `ant auth login --scope org:admin`
    /// or a workload identity federation rule; Admin API keys are not accepted. See [Manage WIF with
    /// the Admin API](https://platform.claude.com/docs/en/manage-claude/wif-admin-api).
    ///
    /// Create a service account.
    ///
    /// A service account is a named workload identity that federation rules target. `organization_role`
    /// is `developer` (default) or `admin`. A token with `org:admin` scope can do only what the service
    /// account's roles allow. Creating an `admin`-role service account requires an interactive credential
    /// (a user OAuth token or a Console session) — a workload may only create `developer`-role service accounts.
    ///
    /// `POST /v1/organizations/service_accounts`
    ///
    /// This method is not idempotent, so the request is retried only after a 429 response or a failure
    /// to connect.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::service_accounts::ServiceAccountCreateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = ServiceAccountCreateParams::new("ci-deploy-bot");
    /// let service_account = client
    ///     .beta()
    ///     .organization()
    ///     .service_accounts()
    ///     .create(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(
        &self,
        params: impl IntoParams<ServiceAccountCreateParams>,
    ) -> Call<BetaServiceAccount> {
        Call::new_json(
            &self.client,
            Borrow::<ServiceAccountCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Gets a service account.
    ///
    /// **Requires an OAuth access token with the `org:admin` scope**, from `ant auth login --scope org:admin`
    /// or a workload identity federation rule; Admin API keys are not accepted. See [Manage WIF with
    /// the Admin API](https://platform.claude.com/docs/en/manage-claude/wif-admin-api).
    ///
    /// Retrieve a service account by its ID (`svac_...`).
    ///
    /// `GET /v1/organizations/service_accounts/{service_account_id}`
    ///
    /// Accepts [`ServiceAccountRetrieveParams`], or `service_account_id` alone instead of the struct,
    /// as in `retrieve("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let service_account = client
    ///     .beta()
    ///     .organization()
    ///     .service_accounts()
    ///     .retrieve("service_account_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<ServiceAccountRetrieveParams>,
    ) -> Call<BetaServiceAccount> {
        Call::new_json(
            &self.client,
            Borrow::<ServiceAccountRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates a service account.
    ///
    /// **Requires an OAuth access token with the `org:admin` scope**, from `ant auth login --scope org:admin`
    /// or a workload identity federation rule; Admin API keys are not accepted. See [Manage WIF with
    /// the Admin API](https://platform.claude.com/docs/en/manage-claude/wif-admin-api).
    ///
    /// Update a service account.
    ///
    /// Only `description` and `organization_role` are mutable; `name` cannot be changed. Archived service
    /// accounts cannot be updated; this returns 400\. Setting `organization_role` to `admin` (even when
    /// unchanged) requires an interactive credential (a user OAuth token or a Console session).
    ///
    /// `POST /v1/organizations/service_accounts/{service_account_id}`
    ///
    /// Accepts [`ServiceAccountUpdateParams`], or `service_account_id` alone instead of the struct, as
    /// in `update("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::service_accounts::ServiceAccountUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params =
    ///     ServiceAccountUpdateParams::new("service_account_id").description("description");
    /// let service_account = client
    ///     .beta()
    ///     .organization()
    ///     .service_accounts()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<ServiceAccountUpdateParams>,
    ) -> Call<BetaServiceAccount> {
        Call::new_json(
            &self.client,
            Borrow::<ServiceAccountUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists service accounts.
    ///
    /// **Requires an OAuth access token with the `org:admin` scope**, from `ant auth login --scope org:admin`
    /// or a workload identity federation rule; Admin API keys are not accepted. See [Manage WIF with
    /// the Admin API](https://platform.claude.com/docs/en/manage-claude/wif-admin-api).
    ///
    /// List service accounts in the caller's organization.
    ///
    /// Results are ordered by creation time, newest first. Use `limit` and the `next_page` cursor to
    /// paginate; set `include_archived=true` to include archived service accounts.
    ///
    /// `GET /v1/organizations/service_accounts`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::service_accounts::ServiceAccountListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .service_accounts()
    ///     .list(ServiceAccountListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<ServiceAccountListParams>,
    ) -> Call<Page<BetaServiceAccount>> {
        Call::new_page(
            &self.client,
            Borrow::<ServiceAccountListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Archives a service account.
    ///
    /// **Requires an OAuth access token with the `org:admin` scope**, from `ant auth login --scope org:admin`
    /// or a workload identity federation rule; Admin API keys are not accepted. See [Manage WIF with
    /// the Admin API](https://platform.claude.com/docs/en/manage-claude/wif-admin-api).
    ///
    /// Archive a service account.
    ///
    /// Idempotent; re-archiving returns the service account with its original `archived_at`. Rejected
    /// with 400 if any live (non-archived) federation rule still targets this service account, same as
    /// issuer archival; archive those rules first or change their target to another service account.
    ///
    /// `POST /v1/organizations/service_accounts/{service_account_id}/archive`
    ///
    /// Accepts [`ServiceAccountArchiveParams`], or `service_account_id` alone instead of the struct,
    /// as in `archive("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let service_account = client
    ///     .beta()
    ///     .organization()
    ///     .service_accounts()
    ///     .archive("service_account_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn archive(
        &self,
        params: impl IntoParams<ServiceAccountArchiveParams>,
    ) -> Call<BetaServiceAccount> {
        Call::new_json(
            &self.client,
            Borrow::<ServiceAccountArchiveParams>::borrow(&params.into_params()).to_request(),
        )
    }
}

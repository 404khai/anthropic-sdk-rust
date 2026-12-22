// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    resources::beta::organization::{
        academy::Academy, analytics::Analytics, api_keys::ApiKeys, apps::Apps,
        claude_code::ClaudeCode, claude_tag::ClaudeTag, compliance_settings::ComplianceSettings,
        connector_request_blocks::ConnectorRequestBlocks, connector_requests::ConnectorRequests,
        connectors::Connectors, external_keys::ExternalKeys, external_storage::ExternalStorage,
        federation::Federation, invites::Invites, ip_allowlist::IpAllowlist,
        plugin_marketplaces::PluginMarketplaces, plugins::Plugins, providers::Providers,
        rate_limits::RateLimits, rbac_groups::RbacGroups, rbac_roles::RbacRoles,
        service_accounts::ServiceAccounts, spend_limits::SpendLimits,
        telemetry_destinations::TelemetryDestinations, users::Users, webhooks::Webhooks,
        workspaces::Workspaces,
    },
    types::beta::organization::{BetaOrganization, OrganizationRetrieveParams},
};

/// The `beta.organization.academy` resource.
pub mod academy;
/// The `beta.organization.analytics` resource.
pub mod analytics;
/// The `beta.organization.api_keys` resource.
pub mod api_keys;
/// The `beta.organization.apps` resource.
pub mod apps;
/// The `beta.organization.claude_code` resource.
pub mod claude_code;
/// The `beta.organization.claude_tag` resource.
pub mod claude_tag;
/// The `beta.organization.compliance_settings` resource.
pub mod compliance_settings;
/// The `beta.organization.connector_request_blocks` resource.
pub mod connector_request_blocks;
/// The `beta.organization.connector_requests` resource.
pub mod connector_requests;
/// The `beta.organization.connectors` resource.
pub mod connectors;
/// The `beta.organization.external_keys` resource.
pub mod external_keys;
/// The `beta.organization.external_storage` resource.
pub mod external_storage;
/// The `beta.organization.federation` resource.
pub mod federation;
/// The `beta.organization.invites` resource.
pub mod invites;
/// The `beta.organization.ip_allowlist` resource.
pub mod ip_allowlist;
/// The `beta.organization.plugin_marketplaces` resource.
pub mod plugin_marketplaces;
/// The `beta.organization.plugins` resource.
pub mod plugins;
/// The `beta.organization.providers` resource.
pub mod providers;
/// The `beta.organization.rate_limits` resource.
pub mod rate_limits;
/// The `beta.organization.rbac_groups` resource.
pub mod rbac_groups;
/// The `beta.organization.rbac_roles` resource.
pub mod rbac_roles;
/// The `beta.organization.service_accounts` resource.
pub mod service_accounts;
/// The `beta.organization.spend_limits` resource.
pub mod spend_limits;
/// The `beta.organization.telemetry_destinations` resource.
pub mod telemetry_destinations;
/// The `beta.organization.users` resource.
pub mod users;
/// The `beta.organization.webhooks` resource.
pub mod webhooks;
/// The `beta.organization.workspaces` resource.
pub mod workspaces;

/// The `beta.organization` resource.
///
/// This handle is returned by `client.beta().organization()`.
#[derive(Clone, Debug)]
pub struct Organization {
    pub(crate) client: Client,
}

impl Organization {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.organization.api_keys` resource.
    #[must_use]
    #[inline]
    pub fn api_keys(&self) -> ApiKeys {
        ApiKeys::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.external_keys` resource.
    #[must_use]
    #[inline]
    pub fn external_keys(&self) -> ExternalKeys {
        ExternalKeys::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.federation` resource.
    #[must_use]
    #[inline]
    pub fn federation(&self) -> Federation {
        Federation::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.invites` resource.
    #[must_use]
    #[inline]
    pub fn invites(&self) -> Invites {
        Invites::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.service_accounts` resource.
    #[must_use]
    #[inline]
    pub fn service_accounts(&self) -> ServiceAccounts {
        ServiceAccounts::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.external_storage` resource.
    #[must_use]
    #[inline]
    pub fn external_storage(&self) -> ExternalStorage {
        ExternalStorage::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.providers` resource.
    #[must_use]
    #[inline]
    pub fn providers(&self) -> Providers {
        Providers::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.users` resource.
    #[must_use]
    #[inline]
    pub fn users(&self) -> Users {
        Users::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.workspaces` resource.
    #[must_use]
    #[inline]
    pub fn workspaces(&self) -> Workspaces {
        Workspaces::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.rate_limits` resource.
    #[must_use]
    #[inline]
    pub fn rate_limits(&self) -> RateLimits {
        RateLimits::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.compliance_settings` resource.
    #[must_use]
    #[inline]
    pub fn compliance_settings(&self) -> ComplianceSettings {
        ComplianceSettings::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.ip_allowlist` resource.
    #[must_use]
    #[inline]
    pub fn ip_allowlist(&self) -> IpAllowlist {
        IpAllowlist::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.analytics` resource.
    #[must_use]
    #[inline]
    pub fn analytics(&self) -> Analytics {
        Analytics::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.spend_limits` resource.
    #[must_use]
    #[inline]
    pub fn spend_limits(&self) -> SpendLimits {
        SpendLimits::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.rbac_groups` resource.
    #[must_use]
    #[inline]
    pub fn rbac_groups(&self) -> RbacGroups {
        RbacGroups::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.rbac_roles` resource.
    #[must_use]
    #[inline]
    pub fn rbac_roles(&self) -> RbacRoles {
        RbacRoles::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.plugins` resource.
    #[must_use]
    #[inline]
    pub fn plugins(&self) -> Plugins {
        Plugins::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.plugin_marketplaces` resource.
    #[must_use]
    #[inline]
    pub fn plugin_marketplaces(&self) -> PluginMarketplaces {
        PluginMarketplaces::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.academy` resource.
    #[must_use]
    #[inline]
    pub fn academy(&self) -> Academy {
        Academy::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.connectors` resource.
    #[must_use]
    #[inline]
    pub fn connectors(&self) -> Connectors {
        Connectors::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.connector_requests` resource.
    #[must_use]
    #[inline]
    pub fn connector_requests(&self) -> ConnectorRequests {
        ConnectorRequests::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.connector_request_blocks` resource.
    #[must_use]
    #[inline]
    pub fn connector_request_blocks(&self) -> ConnectorRequestBlocks {
        ConnectorRequestBlocks::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.telemetry_destinations` resource.
    #[must_use]
    #[inline]
    pub fn telemetry_destinations(&self) -> TelemetryDestinations {
        TelemetryDestinations::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.webhooks` resource.
    #[must_use]
    #[inline]
    pub fn webhooks(&self) -> Webhooks {
        Webhooks::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.apps` resource.
    #[must_use]
    #[inline]
    pub fn apps(&self) -> Apps {
        Apps::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.claude_code` resource.
    #[must_use]
    #[inline]
    pub fn claude_code(&self) -> ClaudeCode {
        ClaudeCode::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.claude_tag` resource.
    #[must_use]
    #[inline]
    pub fn claude_tag(&self) -> ClaudeTag {
        ClaudeTag::new(self.client.clone())
    }

    /// Retrieves information about the organization associated with the authenticated API key.
    ///
    /// `GET /v1/organizations/me`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::OrganizationRetrieveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let organization = client
    ///     .beta()
    ///     .organization()
    ///     .retrieve(OrganizationRetrieveParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<OrganizationRetrieveParams>,
    ) -> Call<BetaOrganization> {
        Call::new_json(
            &self.client,
            Borrow::<OrganizationRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }
}

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    resources::organization::{
        academy::Academy, analytics::Analytics, api_keys::ApiKeys,
        compliance_settings::ComplianceSettings, external_keys::ExternalKeys,
        federation::Federation, invites::Invites, plugin_marketplaces::PluginMarketplaces,
        plugins::Plugins, rate_limits::RateLimits, rbac_groups::RbacGroups, rbac_roles::RbacRoles,
        service_accounts::ServiceAccounts, spend_limits::SpendLimits,
        telemetry_destinations::TelemetryDestinations, users::Users, workspaces::Workspaces,
    },
    types::organization::{OrganizationInfo, OrganizationRetrieveParams},
};

/// The `organization.academy` resource.
pub mod academy;
/// The `organization.analytics` resource.
pub mod analytics;
/// The `organization.api_keys` resource.
pub mod api_keys;
/// The `organization.compliance_settings` resource.
pub mod compliance_settings;
/// The `organization.external_keys` resource.
pub mod external_keys;
/// The `organization.federation` resource.
pub mod federation;
/// The `organization.invites` resource.
pub mod invites;
/// The `organization.plugin_marketplaces` resource.
pub mod plugin_marketplaces;
/// The `organization.plugins` resource.
pub mod plugins;
/// The `organization.rate_limits` resource.
pub mod rate_limits;
/// The `organization.rbac_groups` resource.
pub mod rbac_groups;
/// The `organization.rbac_roles` resource.
pub mod rbac_roles;
/// The `organization.service_accounts` resource.
pub mod service_accounts;
/// The `organization.spend_limits` resource.
pub mod spend_limits;
/// The `organization.telemetry_destinations` resource.
pub mod telemetry_destinations;
/// The `organization.users` resource.
pub mod users;
/// The `organization.workspaces` resource.
pub mod workspaces;

/// The `organization` resource.
///
/// This handle is returned by `client.organization()`.
#[derive(Clone, Debug)]
pub struct Organization {
    pub(crate) client: Client,
}

impl Organization {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `organization.api_keys` resource.
    #[must_use]
    #[inline]
    pub fn api_keys(&self) -> ApiKeys {
        ApiKeys::new(self.client.clone())
    }

    /// Returns a handle to the `organization.external_keys` resource.
    #[must_use]
    #[inline]
    pub fn external_keys(&self) -> ExternalKeys {
        ExternalKeys::new(self.client.clone())
    }

    /// Returns a handle to the `organization.federation` resource.
    #[must_use]
    #[inline]
    pub fn federation(&self) -> Federation {
        Federation::new(self.client.clone())
    }

    /// Returns a handle to the `organization.invites` resource.
    #[must_use]
    #[inline]
    pub fn invites(&self) -> Invites {
        Invites::new(self.client.clone())
    }

    /// Returns a handle to the `organization.service_accounts` resource.
    #[must_use]
    #[inline]
    pub fn service_accounts(&self) -> ServiceAccounts {
        ServiceAccounts::new(self.client.clone())
    }

    /// Returns a handle to the `organization.users` resource.
    #[must_use]
    #[inline]
    pub fn users(&self) -> Users {
        Users::new(self.client.clone())
    }

    /// Returns a handle to the `organization.workspaces` resource.
    #[must_use]
    #[inline]
    pub fn workspaces(&self) -> Workspaces {
        Workspaces::new(self.client.clone())
    }

    /// Returns a handle to the `organization.rate_limits` resource.
    #[must_use]
    #[inline]
    pub fn rate_limits(&self) -> RateLimits {
        RateLimits::new(self.client.clone())
    }

    /// Returns a handle to the `organization.compliance_settings` resource.
    #[must_use]
    #[inline]
    pub fn compliance_settings(&self) -> ComplianceSettings {
        ComplianceSettings::new(self.client.clone())
    }

    /// Returns a handle to the `organization.analytics` resource.
    #[must_use]
    #[inline]
    pub fn analytics(&self) -> Analytics {
        Analytics::new(self.client.clone())
    }

    /// Returns a handle to the `organization.spend_limits` resource.
    #[must_use]
    #[inline]
    pub fn spend_limits(&self) -> SpendLimits {
        SpendLimits::new(self.client.clone())
    }

    /// Returns a handle to the `organization.rbac_groups` resource.
    #[must_use]
    #[inline]
    pub fn rbac_groups(&self) -> RbacGroups {
        RbacGroups::new(self.client.clone())
    }

    /// Returns a handle to the `organization.rbac_roles` resource.
    #[must_use]
    #[inline]
    pub fn rbac_roles(&self) -> RbacRoles {
        RbacRoles::new(self.client.clone())
    }

    /// Returns a handle to the `organization.plugins` resource.
    #[must_use]
    #[inline]
    pub fn plugins(&self) -> Plugins {
        Plugins::new(self.client.clone())
    }

    /// Returns a handle to the `organization.plugin_marketplaces` resource.
    #[must_use]
    #[inline]
    pub fn plugin_marketplaces(&self) -> PluginMarketplaces {
        PluginMarketplaces::new(self.client.clone())
    }

    /// Returns a handle to the `organization.telemetry_destinations` resource.
    #[must_use]
    #[inline]
    pub fn telemetry_destinations(&self) -> TelemetryDestinations {
        TelemetryDestinations::new(self.client.clone())
    }

    /// Returns a handle to the `organization.academy` resource.
    #[must_use]
    #[inline]
    pub fn academy(&self) -> Academy {
        Academy::new(self.client.clone())
    }

    /// Retrieves information about the organization associated with the authenticated API key.
    ///
    /// `GET /v1/organizations/me`
    ///
    /// ```no_run
    /// use anthropic::types::organization::OrganizationRetrieveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let organization_info = client
    ///     .organization()
    ///     .retrieve(OrganizationRetrieveParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<OrganizationRetrieveParams>,
    ) -> Call<OrganizationInfo> {
        Call::new_json(
            &self.client,
            Borrow::<OrganizationRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }
}

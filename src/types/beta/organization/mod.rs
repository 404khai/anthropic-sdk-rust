// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use wire_derive::{Object, StringEnum};

use crate::{dispatch::RequestParts, types::UnknownValue, wire::Rest};

/// Params and responses of `client.beta().organization().analytics()`.
pub mod analytics;
/// Params and responses of `client.beta().organization().api_keys()`.
///
/// - [`retrieve`](crate::resources::beta::organization::api_keys::ApiKeys::retrieve) takes [`ApiKeyRetrieveParams`](crate::types::beta::organization::api_keys::ApiKeyRetrieveParams) and returns [`BetaApiKey`](crate::types::beta::organization::api_keys::BetaApiKey).
/// - [`update`](crate::resources::beta::organization::api_keys::ApiKeys::update) takes [`ApiKeyUpdateParams`](crate::types::beta::organization::api_keys::ApiKeyUpdateParams) and returns [`BetaApiKey`](crate::types::beta::organization::api_keys::BetaApiKey).
/// - [`list`](crate::resources::beta::organization::api_keys::ApiKeys::list) takes [`ApiKeyListParams`](crate::types::beta::organization::api_keys::ApiKeyListParams) and returns pages of [`BetaApiKey`](crate::types::beta::organization::api_keys::BetaApiKey).
/// - [`delete`](crate::resources::beta::organization::api_keys::ApiKeys::delete) takes [`ApiKeyDeleteParams`](crate::types::beta::organization::api_keys::ApiKeyDeleteParams) and returns [`BetaDeletedApiKey`](crate::types::beta::organization::api_keys::BetaDeletedApiKey).
pub mod api_keys;
/// Params and responses of `client.beta().organization().apps()`.
pub mod apps;
/// Params and responses of `client.beta().organization().claude_code()`.
pub mod claude_code;
/// Params and responses of `client.beta().organization().claude_tag()`.
pub mod claude_tag;
/// Params and responses of `client.beta().organization().compliance_settings()`.
///
/// - [`retrieve`](crate::resources::beta::organization::compliance_settings::ComplianceSettings::retrieve) takes [`ComplianceSettingRetrieveParams`](crate::types::beta::organization::compliance_settings::ComplianceSettingRetrieveParams) and returns [`BetaComplianceSettings`](crate::types::beta::organization::compliance_settings::BetaComplianceSettings).
/// - [`update`](crate::resources::beta::organization::compliance_settings::ComplianceSettings::update) takes [`ComplianceSettingUpdateParams`](crate::types::beta::organization::compliance_settings::ComplianceSettingUpdateParams) and returns [`BetaComplianceSettings`](crate::types::beta::organization::compliance_settings::BetaComplianceSettings).
pub mod compliance_settings;
/// Params and responses of `client.beta().organization().connector_request_blocks()`.
///
/// - [`retrieve`](crate::resources::beta::organization::connector_request_blocks::ConnectorRequestBlocks::retrieve) takes [`ConnectorRequestBlockRetrieveParams`](crate::types::beta::organization::connector_request_blocks::ConnectorRequestBlockRetrieveParams) and returns [`BetaConnectorRequestBlock`](crate::types::beta::organization::connector_request_blocks::BetaConnectorRequestBlock).
/// - [`list`](crate::resources::beta::organization::connector_request_blocks::ConnectorRequestBlocks::list) takes [`ConnectorRequestBlockListParams`](crate::types::beta::organization::connector_request_blocks::ConnectorRequestBlockListParams) and returns pages of [`BetaConnectorRequestBlock`](crate::types::beta::organization::connector_request_blocks::BetaConnectorRequestBlock).
/// - [`delete`](crate::resources::beta::organization::connector_request_blocks::ConnectorRequestBlocks::delete) takes [`ConnectorRequestBlockDeleteParams`](crate::types::beta::organization::connector_request_blocks::ConnectorRequestBlockDeleteParams) and returns [`BetaDeletedConnectorRequestBlock`](crate::types::beta::organization::connector_request_blocks::BetaDeletedConnectorRequestBlock).
/// - [`set`](crate::resources::beta::organization::connector_request_blocks::ConnectorRequestBlocks::set) takes [`ConnectorRequestBlockSetParams`](crate::types::beta::organization::connector_request_blocks::ConnectorRequestBlockSetParams) and returns [`BetaConnectorRequestBlock`](crate::types::beta::organization::connector_request_blocks::BetaConnectorRequestBlock).
pub mod connector_request_blocks;
/// Params and responses of `client.beta().organization().connector_requests()`.
///
/// - [`retrieve`](crate::resources::beta::organization::connector_requests::ConnectorRequests::retrieve) takes [`ConnectorRequestRetrieveParams`](crate::types::beta::organization::connector_requests::ConnectorRequestRetrieveParams) and returns [`BetaConnectorRequest`](crate::types::beta::organization::connector_requests::BetaConnectorRequest).
/// - [`list`](crate::resources::beta::organization::connector_requests::ConnectorRequests::list) takes [`ConnectorRequestListParams`](crate::types::beta::organization::connector_requests::ConnectorRequestListParams) and returns pages of [`BetaConnectorRequest`](crate::types::beta::organization::connector_requests::BetaConnectorRequest).
/// - [`approve`](crate::resources::beta::organization::connector_requests::ConnectorRequests::approve) takes [`ConnectorRequestApproveParams`](crate::types::beta::organization::connector_requests::ConnectorRequestApproveParams) and returns [`BetaConnectorRequest`](crate::types::beta::organization::connector_requests::BetaConnectorRequest).
/// - [`deny`](crate::resources::beta::organization::connector_requests::ConnectorRequests::deny) takes [`ConnectorRequestDenyParams`](crate::types::beta::organization::connector_requests::ConnectorRequestDenyParams) and returns [`BetaConnectorRequest`](crate::types::beta::organization::connector_requests::BetaConnectorRequest).
pub mod connector_requests;
/// Params and responses of `client.beta().organization().connectors()`.
///
/// - [`retrieve`](crate::resources::beta::organization::connectors::Connectors::retrieve) takes [`ConnectorRetrieveParams`](crate::types::beta::organization::connectors::ConnectorRetrieveParams) and returns [`BetaConnector`](crate::types::beta::organization::connectors::BetaConnector).
/// - [`list`](crate::resources::beta::organization::connectors::Connectors::list) takes [`ConnectorListParams`](crate::types::beta::organization::connectors::ConnectorListParams) and returns pages of [`BetaConnector`](crate::types::beta::organization::connectors::BetaConnector).
pub mod connectors;
/// Params and responses of `client.beta().organization().external_keys()`.
///
/// - [`create`](crate::resources::beta::organization::external_keys::ExternalKeys::create) takes [`ExternalKeyCreateParams`](crate::types::beta::organization::external_keys::ExternalKeyCreateParams) and returns [`BetaExternalKey`](crate::types::beta::organization::external_keys::BetaExternalKey).
/// - [`retrieve`](crate::resources::beta::organization::external_keys::ExternalKeys::retrieve) takes [`ExternalKeyRetrieveParams`](crate::types::beta::organization::external_keys::ExternalKeyRetrieveParams) and returns [`BetaExternalKey`](crate::types::beta::organization::external_keys::BetaExternalKey).
/// - [`update`](crate::resources::beta::organization::external_keys::ExternalKeys::update) takes [`ExternalKeyUpdateParams`](crate::types::beta::organization::external_keys::ExternalKeyUpdateParams) and returns [`BetaExternalKey`](crate::types::beta::organization::external_keys::BetaExternalKey).
/// - [`list`](crate::resources::beta::organization::external_keys::ExternalKeys::list) takes [`ExternalKeyListParams`](crate::types::beta::organization::external_keys::ExternalKeyListParams) and returns pages of [`BetaExternalKey`](crate::types::beta::organization::external_keys::BetaExternalKey).
/// - [`delete`](crate::resources::beta::organization::external_keys::ExternalKeys::delete) takes [`ExternalKeyDeleteParams`](crate::types::beta::organization::external_keys::ExternalKeyDeleteParams) and returns [`ExternalKeyDeleteResponse`](crate::types::beta::organization::external_keys::ExternalKeyDeleteResponse).
/// - [`validate`](crate::resources::beta::organization::external_keys::ExternalKeys::validate) takes [`ExternalKeyValidateParams`](crate::types::beta::organization::external_keys::ExternalKeyValidateParams) and returns [`ExternalKeyValidateResponse`](crate::types::beta::organization::external_keys::ExternalKeyValidateResponse).
pub mod external_keys;
/// Params and responses of `client.beta().organization().external_storage()`.
///
/// - [`create`](crate::resources::beta::organization::external_storage::ExternalStorage::create) takes [`ExternalStorageCreateParams`](crate::types::beta::organization::external_storage::ExternalStorageCreateParams) and returns [`BetaExternalStorage`](crate::types::beta::organization::external_storage::BetaExternalStorage).
/// - [`retrieve`](crate::resources::beta::organization::external_storage::ExternalStorage::retrieve) takes [`ExternalStorageRetrieveParams`](crate::types::beta::organization::external_storage::ExternalStorageRetrieveParams) and returns [`BetaExternalStorage`](crate::types::beta::organization::external_storage::BetaExternalStorage).
/// - [`update`](crate::resources::beta::organization::external_storage::ExternalStorage::update) takes [`ExternalStorageUpdateParams`](crate::types::beta::organization::external_storage::ExternalStorageUpdateParams) and returns [`BetaExternalStorage`](crate::types::beta::organization::external_storage::BetaExternalStorage).
/// - [`list`](crate::resources::beta::organization::external_storage::ExternalStorage::list) takes [`ExternalStorageListParams`](crate::types::beta::organization::external_storage::ExternalStorageListParams) and returns pages of [`BetaExternalStorage`](crate::types::beta::organization::external_storage::BetaExternalStorage).
/// - [`delete`](crate::resources::beta::organization::external_storage::ExternalStorage::delete) takes [`ExternalStorageDeleteParams`](crate::types::beta::organization::external_storage::ExternalStorageDeleteParams) and returns [`BetaDeletedExternalStorage`](crate::types::beta::organization::external_storage::BetaDeletedExternalStorage).
/// - [`activate`](crate::resources::beta::organization::external_storage::ExternalStorage::activate) takes [`ExternalStorageActivateParams`](crate::types::beta::organization::external_storage::ExternalStorageActivateParams) and returns [`BetaExternalStorage`](crate::types::beta::organization::external_storage::BetaExternalStorage).
pub mod external_storage;
/// Params and responses of `client.beta().organization().federation()`.
pub mod federation;
/// Params and responses of `client.beta().organization().invites()`.
///
/// - [`create`](crate::resources::beta::organization::invites::Invites::create) takes [`InviteCreateParams`](crate::types::beta::organization::invites::InviteCreateParams) and returns [`BetaOrganizationInvite`](crate::types::beta::organization::invites::BetaOrganizationInvite).
/// - [`retrieve`](crate::resources::beta::organization::invites::Invites::retrieve) takes [`InviteRetrieveParams`](crate::types::beta::organization::invites::InviteRetrieveParams) and returns [`BetaOrganizationInvite`](crate::types::beta::organization::invites::BetaOrganizationInvite).
/// - [`list`](crate::resources::beta::organization::invites::Invites::list) takes [`InviteListParams`](crate::types::beta::organization::invites::InviteListParams) and returns pages of [`BetaOrganizationInvite`](crate::types::beta::organization::invites::BetaOrganizationInvite).
/// - [`delete`](crate::resources::beta::organization::invites::Invites::delete) takes [`InviteDeleteParams`](crate::types::beta::organization::invites::InviteDeleteParams) and returns [`InviteDeleteResponse`](crate::types::beta::organization::invites::InviteDeleteResponse).
pub mod invites;
/// Params and responses of `client.beta().organization().ip_allowlist()`.
///
/// - [`retrieve`](crate::resources::beta::organization::ip_allowlist::IpAllowlist::retrieve) takes [`IpAllowlistRetrieveParams`](crate::types::beta::organization::ip_allowlist::IpAllowlistRetrieveParams) and returns [`BetaIpAllowlist`](crate::types::beta::organization::ip_allowlist::BetaIpAllowlist).
/// - [`update`](crate::resources::beta::organization::ip_allowlist::IpAllowlist::update) takes [`IpAllowlistUpdateParams`](crate::types::beta::organization::ip_allowlist::IpAllowlistUpdateParams) and returns [`BetaIpAllowlist`](crate::types::beta::organization::ip_allowlist::BetaIpAllowlist).
pub mod ip_allowlist;
/// Params and responses of `client.beta().organization().plugin_marketplaces()`.
///
/// - [`retrieve`](crate::resources::beta::organization::plugin_marketplaces::PluginMarketplaces::retrieve) takes [`PluginMarketplaceRetrieveParams`](crate::types::beta::organization::plugin_marketplaces::PluginMarketplaceRetrieveParams) and returns [`BetaPluginMarketplace`](crate::types::beta::organization::plugin_marketplaces::BetaPluginMarketplace).
/// - [`update`](crate::resources::beta::organization::plugin_marketplaces::PluginMarketplaces::update) takes [`PluginMarketplaceUpdateParams`](crate::types::beta::organization::plugin_marketplaces::PluginMarketplaceUpdateParams) and returns [`BetaPluginMarketplace`](crate::types::beta::organization::plugin_marketplaces::BetaPluginMarketplace).
/// - [`list`](crate::resources::beta::organization::plugin_marketplaces::PluginMarketplaces::list) takes [`PluginMarketplaceListParams`](crate::types::beta::organization::plugin_marketplaces::PluginMarketplaceListParams) and returns pages of [`BetaPluginMarketplace`](crate::types::beta::organization::plugin_marketplaces::BetaPluginMarketplace).
/// - [`validate_archive`](crate::resources::beta::organization::plugin_marketplaces::PluginMarketplaces::validate_archive) takes [`PluginMarketplaceValidateArchiveParams`](crate::types::beta::organization::plugin_marketplaces::PluginMarketplaceValidateArchiveParams) and returns [`BetaPluginMarketplaceValidationReport`](crate::types::beta::organization::plugin_marketplaces::BetaPluginMarketplaceValidationReport).
/// - [`validate_repository`](crate::resources::beta::organization::plugin_marketplaces::PluginMarketplaces::validate_repository) takes [`PluginMarketplaceValidateRepositoryParams`](crate::types::beta::organization::plugin_marketplaces::PluginMarketplaceValidateRepositoryParams) and returns [`BetaPluginMarketplaceValidationReport`](crate::types::beta::organization::plugin_marketplaces::BetaPluginMarketplaceValidationReport).
pub mod plugin_marketplaces;
/// Params and responses of `client.beta().organization().plugins()`.
///
/// - [`create`](crate::resources::beta::organization::plugins::Plugins::create) takes [`PluginCreateParams`](crate::types::beta::organization::plugins::PluginCreateParams) and returns [`BetaPlugin`](crate::types::beta::organization::plugins::BetaPlugin).
/// - [`retrieve`](crate::resources::beta::organization::plugins::Plugins::retrieve) takes [`PluginRetrieveParams`](crate::types::beta::organization::plugins::PluginRetrieveParams) and returns [`BetaPlugin`](crate::types::beta::organization::plugins::BetaPlugin).
/// - [`update`](crate::resources::beta::organization::plugins::Plugins::update) takes [`PluginUpdateParams`](crate::types::beta::organization::plugins::PluginUpdateParams) and returns [`BetaPlugin`](crate::types::beta::organization::plugins::BetaPlugin).
/// - [`list`](crate::resources::beta::organization::plugins::Plugins::list) takes [`PluginListParams`](crate::types::beta::organization::plugins::PluginListParams) and returns pages of [`BetaPlugin`](crate::types::beta::organization::plugins::BetaPlugin).
/// - [`delete`](crate::resources::beta::organization::plugins::Plugins::delete) takes [`PluginDeleteParams`](crate::types::beta::organization::plugins::PluginDeleteParams) and returns [`BetaDeletedPlugin`](crate::types::beta::organization::plugins::BetaDeletedPlugin).
pub mod plugins;
/// Params and responses of `client.beta().organization().providers()`.
pub mod providers;
/// Params and responses of `client.beta().organization().rate_limits()`.
///
/// - [`list`](crate::resources::beta::organization::rate_limits::RateLimits::list) takes [`RateLimitListParams`](crate::types::beta::organization::rate_limits::RateLimitListParams) and returns pages of [`BetaOrganizationRateLimit`](crate::types::beta::organization::rate_limits::BetaOrganizationRateLimit).
pub mod rate_limits;
/// Params and responses of `client.beta().organization().rbac_groups()`.
///
/// - [`create`](crate::resources::beta::organization::rbac_groups::RbacGroups::create) takes [`RbacGroupCreateParams`](crate::types::beta::organization::rbac_groups::RbacGroupCreateParams) and returns [`BetaRbacGroup`](crate::types::beta::organization::rbac_groups::BetaRbacGroup).
/// - [`retrieve`](crate::resources::beta::organization::rbac_groups::RbacGroups::retrieve) takes [`RbacGroupRetrieveParams`](crate::types::beta::organization::rbac_groups::RbacGroupRetrieveParams) and returns [`BetaRbacGroup`](crate::types::beta::organization::rbac_groups::BetaRbacGroup).
/// - [`update`](crate::resources::beta::organization::rbac_groups::RbacGroups::update) takes [`RbacGroupUpdateParams`](crate::types::beta::organization::rbac_groups::RbacGroupUpdateParams) and returns [`BetaRbacGroup`](crate::types::beta::organization::rbac_groups::BetaRbacGroup).
/// - [`list`](crate::resources::beta::organization::rbac_groups::RbacGroups::list) takes [`RbacGroupListParams`](crate::types::beta::organization::rbac_groups::RbacGroupListParams) and returns pages of [`BetaRbacGroup`](crate::types::beta::organization::rbac_groups::BetaRbacGroup).
/// - [`delete`](crate::resources::beta::organization::rbac_groups::RbacGroups::delete) takes [`RbacGroupDeleteParams`](crate::types::beta::organization::rbac_groups::RbacGroupDeleteParams) and returns [`BetaDeletedRbacGroup`](crate::types::beta::organization::rbac_groups::BetaDeletedRbacGroup).
pub mod rbac_groups;
/// Params and responses of `client.beta().organization().rbac_roles()`.
///
/// - [`retrieve`](crate::resources::beta::organization::rbac_roles::RbacRoles::retrieve) takes [`RbacRoleRetrieveParams`](crate::types::beta::organization::rbac_roles::RbacRoleRetrieveParams) and returns [`BetaRbacRole`](crate::types::beta::organization::rbac_roles::BetaRbacRole).
/// - [`list`](crate::resources::beta::organization::rbac_roles::RbacRoles::list) takes [`RbacRoleListParams`](crate::types::beta::organization::rbac_roles::RbacRoleListParams) and returns pages of [`BetaRbacRole`](crate::types::beta::organization::rbac_roles::BetaRbacRole).
pub mod rbac_roles;
/// Params and responses of `client.beta().organization().service_accounts()`.
///
/// - [`create`](crate::resources::beta::organization::service_accounts::ServiceAccounts::create) takes [`ServiceAccountCreateParams`](crate::types::beta::organization::service_accounts::ServiceAccountCreateParams) and returns [`BetaServiceAccount`](crate::types::beta::organization::service_accounts::BetaServiceAccount).
/// - [`retrieve`](crate::resources::beta::organization::service_accounts::ServiceAccounts::retrieve) takes [`ServiceAccountRetrieveParams`](crate::types::beta::organization::service_accounts::ServiceAccountRetrieveParams) and returns [`BetaServiceAccount`](crate::types::beta::organization::service_accounts::BetaServiceAccount).
/// - [`update`](crate::resources::beta::organization::service_accounts::ServiceAccounts::update) takes [`ServiceAccountUpdateParams`](crate::types::beta::organization::service_accounts::ServiceAccountUpdateParams) and returns [`BetaServiceAccount`](crate::types::beta::organization::service_accounts::BetaServiceAccount).
/// - [`list`](crate::resources::beta::organization::service_accounts::ServiceAccounts::list) takes [`ServiceAccountListParams`](crate::types::beta::organization::service_accounts::ServiceAccountListParams) and returns pages of [`BetaServiceAccount`](crate::types::beta::organization::service_accounts::BetaServiceAccount).
/// - [`archive`](crate::resources::beta::organization::service_accounts::ServiceAccounts::archive) takes [`ServiceAccountArchiveParams`](crate::types::beta::organization::service_accounts::ServiceAccountArchiveParams) and returns [`BetaServiceAccount`](crate::types::beta::organization::service_accounts::BetaServiceAccount).
pub mod service_accounts;
/// Params and responses of `client.beta().organization().spend_limits()`.
///
/// - [`retrieve`](crate::resources::beta::organization::spend_limits::SpendLimits::retrieve) takes [`SpendLimitRetrieveParams`](crate::types::beta::organization::spend_limits::SpendLimitRetrieveParams) and returns [`BetaSpendLimit`](crate::types::beta::organization::spend_limits::BetaSpendLimit).
/// - [`list`](crate::resources::beta::organization::spend_limits::SpendLimits::list) takes [`SpendLimitListParams`](crate::types::beta::organization::spend_limits::SpendLimitListParams) and returns pages of [`BetaSpendLimit`](crate::types::beta::organization::spend_limits::BetaSpendLimit).
/// - [`delete`](crate::resources::beta::organization::spend_limits::SpendLimits::delete) takes [`SpendLimitDeleteParams`](crate::types::beta::organization::spend_limits::SpendLimitDeleteParams) and returns [`SpendLimitDeleteResponse`](crate::types::beta::organization::spend_limits::SpendLimitDeleteResponse).
/// - [`set`](crate::resources::beta::organization::spend_limits::SpendLimits::set) takes [`SpendLimitSetParams`](crate::types::beta::organization::spend_limits::SpendLimitSetParams) and returns [`BetaSpendLimit`](crate::types::beta::organization::spend_limits::BetaSpendLimit).
pub mod spend_limits;
/// Params and responses of `client.beta().organization().telemetry_destinations()`.
///
/// - [`create`](crate::resources::beta::organization::telemetry_destinations::TelemetryDestinations::create) takes [`TelemetryDestinationCreateParams`](crate::types::beta::organization::telemetry_destinations::TelemetryDestinationCreateParams) and returns [`BetaTelemetryDestination`](crate::types::beta::organization::telemetry_destinations::BetaTelemetryDestination).
/// - [`retrieve`](crate::resources::beta::organization::telemetry_destinations::TelemetryDestinations::retrieve) takes [`TelemetryDestinationRetrieveParams`](crate::types::beta::organization::telemetry_destinations::TelemetryDestinationRetrieveParams) and returns [`BetaTelemetryDestination`](crate::types::beta::organization::telemetry_destinations::BetaTelemetryDestination).
/// - [`update`](crate::resources::beta::organization::telemetry_destinations::TelemetryDestinations::update) takes [`TelemetryDestinationUpdateParams`](crate::types::beta::organization::telemetry_destinations::TelemetryDestinationUpdateParams) and returns [`BetaTelemetryDestination`](crate::types::beta::organization::telemetry_destinations::BetaTelemetryDestination).
/// - [`list`](crate::resources::beta::organization::telemetry_destinations::TelemetryDestinations::list) takes [`TelemetryDestinationListParams`](crate::types::beta::organization::telemetry_destinations::TelemetryDestinationListParams) and returns pages of [`BetaTelemetryDestination`](crate::types::beta::organization::telemetry_destinations::BetaTelemetryDestination).
/// - [`delete`](crate::resources::beta::organization::telemetry_destinations::TelemetryDestinations::delete) takes [`TelemetryDestinationDeleteParams`](crate::types::beta::organization::telemetry_destinations::TelemetryDestinationDeleteParams) and returns [`BetaDeletedTelemetryDestination`](crate::types::beta::organization::telemetry_destinations::BetaDeletedTelemetryDestination).
/// - [`test`](crate::resources::beta::organization::telemetry_destinations::TelemetryDestinations::test) takes [`TelemetryDestinationTestParams`](crate::types::beta::organization::telemetry_destinations::TelemetryDestinationTestParams) and returns [`BetaTelemetryDestinationTestResponse`](crate::types::beta::organization::telemetry_destinations::BetaTelemetryDestinationTestResponse).
pub mod telemetry_destinations;
/// Params and responses of `client.beta().organization().users()`.
///
/// - [`retrieve`](crate::resources::beta::organization::users::Users::retrieve) takes [`UserRetrieveParams`](crate::types::beta::organization::users::UserRetrieveParams) and returns [`BetaOrganizationUser`](crate::types::beta::organization::users::BetaOrganizationUser).
/// - [`update`](crate::resources::beta::organization::users::Users::update) takes [`UserUpdateParams`](crate::types::beta::organization::users::UserUpdateParams) and returns [`BetaOrganizationUser`](crate::types::beta::organization::users::BetaOrganizationUser).
/// - [`list`](crate::resources::beta::organization::users::Users::list) takes [`UserListParams`](crate::types::beta::organization::users::UserListParams) and returns pages of [`BetaOrganizationUser`](crate::types::beta::organization::users::BetaOrganizationUser).
/// - [`remove`](crate::resources::beta::organization::users::Users::remove) takes [`UserRemoveParams`](crate::types::beta::organization::users::UserRemoveParams) and returns [`UserRemoveResponse`](crate::types::beta::organization::users::UserRemoveResponse).
/// - [`sign_out`](crate::resources::beta::organization::users::Users::sign_out) takes [`UserSignOutParams`](crate::types::beta::organization::users::UserSignOutParams) and returns [`BetaOrganizationUser`](crate::types::beta::organization::users::BetaOrganizationUser).
pub mod users;
/// Params and responses of `client.beta().organization().webhooks()`.
///
/// - [`create`](crate::resources::beta::organization::webhooks::Webhooks::create) takes [`WebhookCreateParams`](crate::types::beta::organization::webhooks::WebhookCreateParams) and returns [`BetaNewOrganizationWebhookEndpoint`](crate::types::beta::organization::webhooks::BetaNewOrganizationWebhookEndpoint).
/// - [`retrieve`](crate::resources::beta::organization::webhooks::Webhooks::retrieve) takes [`WebhookRetrieveParams`](crate::types::beta::organization::webhooks::WebhookRetrieveParams) and returns [`BetaOrganizationWebhookEndpoint`](crate::types::beta::organization::webhooks::BetaOrganizationWebhookEndpoint).
/// - [`update`](crate::resources::beta::organization::webhooks::Webhooks::update) takes [`WebhookUpdateParams`](crate::types::beta::organization::webhooks::WebhookUpdateParams) and returns [`BetaOrganizationWebhookEndpoint`](crate::types::beta::organization::webhooks::BetaOrganizationWebhookEndpoint).
/// - [`list`](crate::resources::beta::organization::webhooks::Webhooks::list) takes [`WebhookListParams`](crate::types::beta::organization::webhooks::WebhookListParams) and returns pages of [`BetaOrganizationWebhookEndpoint`](crate::types::beta::organization::webhooks::BetaOrganizationWebhookEndpoint).
/// - [`delete`](crate::resources::beta::organization::webhooks::Webhooks::delete) takes [`WebhookDeleteParams`](crate::types::beta::organization::webhooks::WebhookDeleteParams) and returns [`BetaDeletedOrganizationWebhookEndpoint`](crate::types::beta::organization::webhooks::BetaDeletedOrganizationWebhookEndpoint).
/// - [`regenerate_signing_secret`](crate::resources::beta::organization::webhooks::Webhooks::regenerate_signing_secret) takes [`WebhookRegenerateSigningSecretParams`](crate::types::beta::organization::webhooks::WebhookRegenerateSigningSecretParams) and returns [`BetaOrganizationWebhookEndpointSigningSecret`](crate::types::beta::organization::webhooks::BetaOrganizationWebhookEndpointSigningSecret).
pub mod webhooks;
/// Params and responses of `client.beta().organization().workspaces()`.
///
/// - [`create`](crate::resources::beta::organization::workspaces::Workspaces::create) takes [`WorkspaceCreateParams`](crate::types::beta::organization::workspaces::WorkspaceCreateParams) and returns [`BetaWorkspace`](crate::types::beta::organization::workspaces::BetaWorkspace).
/// - [`retrieve`](crate::resources::beta::organization::workspaces::Workspaces::retrieve) takes [`WorkspaceRetrieveParams`](crate::types::beta::organization::workspaces::WorkspaceRetrieveParams) and returns [`BetaWorkspace`](crate::types::beta::organization::workspaces::BetaWorkspace).
/// - [`update`](crate::resources::beta::organization::workspaces::Workspaces::update) takes [`WorkspaceUpdateParams`](crate::types::beta::organization::workspaces::WorkspaceUpdateParams) and returns [`BetaWorkspace`](crate::types::beta::organization::workspaces::BetaWorkspace).
/// - [`list`](crate::resources::beta::organization::workspaces::Workspaces::list) takes [`WorkspaceListParams`](crate::types::beta::organization::workspaces::WorkspaceListParams) and returns pages of [`BetaWorkspace`](crate::types::beta::organization::workspaces::BetaWorkspace).
/// - [`archive`](crate::resources::beta::organization::workspaces::Workspaces::archive) takes [`WorkspaceArchiveParams`](crate::types::beta::organization::workspaces::WorkspaceArchiveParams) and returns [`BetaWorkspace`](crate::types::beta::organization::workspaces::BetaWorkspace).
pub mod workspaces;

/// Returned by [`Organization::retrieve`].
///
/// On the wire: a JSON object with `"type": "organization"`.
///
/// [`Organization::retrieve`]: crate::resources::beta::organization::Organization::retrieve
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "organization")]
#[non_exhaustive]
pub struct BetaOrganization {
    /// ID of the Organization.
    pub id: String,
    /// Name of the Organization.
    pub name: String,
    pub(crate) rest: Rest,
}

impl BetaOrganization {
    /// Returns the id of the request that produced this value. Include it when you report a
    /// problem with the request.
    ///
    /// Returns `None` if the response had no request id, or if the value is not the result of an
    /// API method. Examples are a value that you built or deserialized yourself, the result of a
    /// custom request, and a value nested inside a response.
    #[inline]
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?.request_id.as_deref()
    }

    /// Returns the `anthropic-workspace-id` header of the response that this value came from.
    #[doc(alias = "workspace_id")]
    #[inline]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?
            .request_workspace_id
            .as_deref()
    }
}

/// The type of the [`BetaOrganizationUser::role`] and [`BetaOrganizationInvite::role`] fields.
///
/// [`BetaOrganizationInvite::role`]: field@crate::types::beta::organization::invites::BetaOrganizationInvite::role
/// [`BetaOrganizationUser::role`]: field@crate::types::beta::organization::users::BetaOrganizationUser::role
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaOrganizationRole {
    /// Wire value: `admin`.
    Admin,
    /// Wire value: `billing`.
    Billing,
    /// Wire value: `claude_code_user`.
    ClaudeCodeUser,
    /// Wire value: `developer`.
    Developer,
    /// Wire value: `managed`.
    Managed,
    /// Wire value: `membership_admin`.
    MembershipAdmin,
    /// Wire value: `owner`.
    Owner,
    /// Wire value: `primary_owner`.
    PrimaryOwner,
    /// Wire value: `user`.
    User,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaOrganizationRole {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Admin => "admin",
            Self::Billing => "billing",
            Self::ClaudeCodeUser => "claude_code_user",
            Self::Developer => "developer",
            Self::Managed => "managed",
            Self::MembershipAdmin => "membership_admin",
            Self::Owner => "owner",
            Self::PrimaryOwner => "primary_owner",
            Self::User => "user",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "admin",
            "billing",
            "claude_code_user",
            "developer",
            "managed",
            "membership_admin",
            "owner",
            "primary_owner",
            "user",
        ]
    }

    /// Converts any string. One that is not among the [`values`](Self::values), such as a value
    /// that is newer than this version of the SDK, becomes `Unknown` and serializes unchanged.
    #[inline]
    #[must_use]
    pub fn from_raw(text: impl AsRef<str>) -> Self {
        let text = text.as_ref();
        Self::known(text).unwrap_or_else(|| Self::Unknown(UnknownValue::new(text.to_owned())))
    }

    #[inline]
    fn known(text: &str) -> Option<Self> {
        match text {
            "admin" => Some(Self::Admin),
            "billing" => Some(Self::Billing),
            "claude_code_user" => Some(Self::ClaudeCodeUser),
            "developer" => Some(Self::Developer),
            "managed" => Some(Self::Managed),
            "membership_admin" => Some(Self::MembershipAdmin),
            "owner" => Some(Self::Owner),
            "primary_owner" => Some(Self::PrimaryOwner),
            "user" => Some(Self::User),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaOrganizationRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaOrganizationRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaOrganizationRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaOrganizationRole {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaOrganizationRole {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaOrganizationRole {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Parameters for [`Organization::retrieve`](crate::resources::beta::organization::Organization::retrieve).
///
/// The method has no parameters yet, so pass the value of [`new`](Self::new). This struct exists so
/// that the API can add optional parameters later.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct OrganizationRetrieveParams {}

impl OrganizationRetrieveParams {
    /// Creates empty params.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

impl OrganizationRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        let Self { .. } = self;
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.retrieve",
                    "/v1/organizations/me",
                )
            },
            http::Method::GET,
            "/v1/organizations/me",
        )
        .qualifiers(&[("beta", "true")])
    }
}

#[doc(no_inline)]
pub use crate::types::beta::BetaApprovalRequiredErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaAuthorizationCheckUnavailableErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaHumanReviewNotAvailableErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaInvalidTagValueErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaLegalAttestationRequiredErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaOrganizationNotEligibleErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaReportPageTooLargeErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaTooManyReportGroupsErrorDetails;

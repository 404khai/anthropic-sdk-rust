// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use wire_derive::{Object, StringEnum};

use crate::{dispatch::RequestParts, types::UnknownValue, wire::Rest};

/// Params and responses of `client.organization().analytics()`.
pub mod analytics;
/// Params and responses of `client.organization().api_keys()`.
///
/// - [`retrieve`](crate::resources::organization::api_keys::ApiKeys::retrieve) takes [`ApiKeyRetrieveParams`](crate::types::organization::api_keys::ApiKeyRetrieveParams) and returns [`ApiKey`](crate::types::organization::api_keys::ApiKey).
/// - [`update`](crate::resources::organization::api_keys::ApiKeys::update) takes [`ApiKeyUpdateParams`](crate::types::organization::api_keys::ApiKeyUpdateParams) and returns [`ApiKey`](crate::types::organization::api_keys::ApiKey).
/// - [`list`](crate::resources::organization::api_keys::ApiKeys::list) takes [`ApiKeyListParams`](crate::types::organization::api_keys::ApiKeyListParams) and returns pages of [`ApiKey`](crate::types::organization::api_keys::ApiKey).
/// - [`delete`](crate::resources::organization::api_keys::ApiKeys::delete) takes [`ApiKeyDeleteParams`](crate::types::organization::api_keys::ApiKeyDeleteParams) and returns [`DeletedApiKey`](crate::types::organization::api_keys::DeletedApiKey).
pub mod api_keys;
/// Params and responses of `client.organization().compliance_settings()`.
///
/// - [`retrieve`](crate::resources::organization::compliance_settings::ComplianceSettings::retrieve) takes [`ComplianceSettingRetrieveParams`](crate::types::organization::compliance_settings::ComplianceSettingRetrieveParams) and returns [`OrganizationComplianceSettings`](crate::types::organization::compliance_settings::OrganizationComplianceSettings).
/// - [`update`](crate::resources::organization::compliance_settings::ComplianceSettings::update) takes [`ComplianceSettingUpdateParams`](crate::types::organization::compliance_settings::ComplianceSettingUpdateParams) and returns [`OrganizationComplianceSettings`](crate::types::organization::compliance_settings::OrganizationComplianceSettings).
pub mod compliance_settings;
/// Params and responses of `client.organization().external_keys()`.
///
/// - [`create`](crate::resources::organization::external_keys::ExternalKeys::create) takes [`ExternalKeyCreateParams`](crate::types::organization::external_keys::ExternalKeyCreateParams) and returns [`ExternalKey`](crate::types::organization::external_keys::ExternalKey).
/// - [`retrieve`](crate::resources::organization::external_keys::ExternalKeys::retrieve) takes [`ExternalKeyRetrieveParams`](crate::types::organization::external_keys::ExternalKeyRetrieveParams) and returns [`ExternalKey`](crate::types::organization::external_keys::ExternalKey).
/// - [`update`](crate::resources::organization::external_keys::ExternalKeys::update) takes [`ExternalKeyUpdateParams`](crate::types::organization::external_keys::ExternalKeyUpdateParams) and returns [`ExternalKey`](crate::types::organization::external_keys::ExternalKey).
/// - [`list`](crate::resources::organization::external_keys::ExternalKeys::list) takes [`ExternalKeyListParams`](crate::types::organization::external_keys::ExternalKeyListParams) and returns pages of [`ExternalKey`](crate::types::organization::external_keys::ExternalKey).
/// - [`delete`](crate::resources::organization::external_keys::ExternalKeys::delete) takes [`ExternalKeyDeleteParams`](crate::types::organization::external_keys::ExternalKeyDeleteParams) and returns [`ExternalKeyDeleteResponse`](crate::types::organization::external_keys::ExternalKeyDeleteResponse).
/// - [`validate`](crate::resources::organization::external_keys::ExternalKeys::validate) takes [`ExternalKeyValidateParams`](crate::types::organization::external_keys::ExternalKeyValidateParams) and returns [`ExternalKeyValidateResponse`](crate::types::organization::external_keys::ExternalKeyValidateResponse).
pub mod external_keys;
/// Params and responses of `client.organization().federation()`.
pub mod federation;
/// Params and responses of `client.organization().invites()`.
///
/// - [`create`](crate::resources::organization::invites::Invites::create) takes [`InviteCreateParams`](crate::types::organization::invites::InviteCreateParams) and returns [`OrganizationInvite`](crate::types::organization::invites::OrganizationInvite).
/// - [`retrieve`](crate::resources::organization::invites::Invites::retrieve) takes [`InviteRetrieveParams`](crate::types::organization::invites::InviteRetrieveParams) and returns [`OrganizationInvite`](crate::types::organization::invites::OrganizationInvite).
/// - [`list`](crate::resources::organization::invites::Invites::list) takes [`InviteListParams`](crate::types::organization::invites::InviteListParams) and returns pages of [`OrganizationInvite`](crate::types::organization::invites::OrganizationInvite).
/// - [`delete`](crate::resources::organization::invites::Invites::delete) takes [`InviteDeleteParams`](crate::types::organization::invites::InviteDeleteParams) and returns [`InviteDeleteResponse`](crate::types::organization::invites::InviteDeleteResponse).
pub mod invites;
/// Params and responses of `client.organization().plugin_marketplaces()`.
///
/// - [`retrieve`](crate::resources::organization::plugin_marketplaces::PluginMarketplaces::retrieve) takes [`PluginMarketplaceRetrieveParams`](crate::types::organization::plugin_marketplaces::PluginMarketplaceRetrieveParams) and returns [`PluginMarketplace`](crate::types::organization::plugin_marketplaces::PluginMarketplace).
/// - [`update`](crate::resources::organization::plugin_marketplaces::PluginMarketplaces::update) takes [`PluginMarketplaceUpdateParams`](crate::types::organization::plugin_marketplaces::PluginMarketplaceUpdateParams) and returns [`PluginMarketplace`](crate::types::organization::plugin_marketplaces::PluginMarketplace).
/// - [`list`](crate::resources::organization::plugin_marketplaces::PluginMarketplaces::list) takes [`PluginMarketplaceListParams`](crate::types::organization::plugin_marketplaces::PluginMarketplaceListParams) and returns pages of [`PluginMarketplace`](crate::types::organization::plugin_marketplaces::PluginMarketplace).
/// - [`validate_archive`](crate::resources::organization::plugin_marketplaces::PluginMarketplaces::validate_archive) takes [`PluginMarketplaceValidateArchiveParams`](crate::types::organization::plugin_marketplaces::PluginMarketplaceValidateArchiveParams) and returns [`PluginMarketplaceValidationReport`](crate::types::organization::plugin_marketplaces::PluginMarketplaceValidationReport).
/// - [`validate_repository`](crate::resources::organization::plugin_marketplaces::PluginMarketplaces::validate_repository) takes [`PluginMarketplaceValidateRepositoryParams`](crate::types::organization::plugin_marketplaces::PluginMarketplaceValidateRepositoryParams) and returns [`PluginMarketplaceValidationReport`](crate::types::organization::plugin_marketplaces::PluginMarketplaceValidationReport).
pub mod plugin_marketplaces;
/// Params and responses of `client.organization().plugins()`.
///
/// - [`create`](crate::resources::organization::plugins::Plugins::create) takes [`PluginCreateParams`](crate::types::organization::plugins::PluginCreateParams) and returns [`Plugin`](crate::types::organization::plugins::Plugin).
/// - [`retrieve`](crate::resources::organization::plugins::Plugins::retrieve) takes [`PluginRetrieveParams`](crate::types::organization::plugins::PluginRetrieveParams) and returns [`Plugin`](crate::types::organization::plugins::Plugin).
/// - [`update`](crate::resources::organization::plugins::Plugins::update) takes [`PluginUpdateParams`](crate::types::organization::plugins::PluginUpdateParams) and returns [`Plugin`](crate::types::organization::plugins::Plugin).
/// - [`list`](crate::resources::organization::plugins::Plugins::list) takes [`PluginListParams`](crate::types::organization::plugins::PluginListParams) and returns pages of [`Plugin`](crate::types::organization::plugins::Plugin).
/// - [`delete`](crate::resources::organization::plugins::Plugins::delete) takes [`PluginDeleteParams`](crate::types::organization::plugins::PluginDeleteParams) and returns [`DeletedPlugin`](crate::types::organization::plugins::DeletedPlugin).
pub mod plugins;
/// Params and responses of `client.organization().rate_limits()`.
///
/// - [`list`](crate::resources::organization::rate_limits::RateLimits::list) takes [`RateLimitListParams`](crate::types::organization::rate_limits::RateLimitListParams) and returns pages of [`OrganizationRateLimit`](crate::types::organization::rate_limits::OrganizationRateLimit).
pub mod rate_limits;
/// Params and responses of `client.organization().rbac_groups()`.
///
/// - [`create`](crate::resources::organization::rbac_groups::RbacGroups::create) takes [`RbacGroupCreateParams`](crate::types::organization::rbac_groups::RbacGroupCreateParams) and returns [`RbacGroup`](crate::types::organization::rbac_groups::RbacGroup).
/// - [`retrieve`](crate::resources::organization::rbac_groups::RbacGroups::retrieve) takes [`RbacGroupRetrieveParams`](crate::types::organization::rbac_groups::RbacGroupRetrieveParams) and returns [`RbacGroup`](crate::types::organization::rbac_groups::RbacGroup).
/// - [`update`](crate::resources::organization::rbac_groups::RbacGroups::update) takes [`RbacGroupUpdateParams`](crate::types::organization::rbac_groups::RbacGroupUpdateParams) and returns [`RbacGroup`](crate::types::organization::rbac_groups::RbacGroup).
/// - [`list`](crate::resources::organization::rbac_groups::RbacGroups::list) takes [`RbacGroupListParams`](crate::types::organization::rbac_groups::RbacGroupListParams) and returns pages of [`RbacGroup`](crate::types::organization::rbac_groups::RbacGroup).
/// - [`delete`](crate::resources::organization::rbac_groups::RbacGroups::delete) takes [`RbacGroupDeleteParams`](crate::types::organization::rbac_groups::RbacGroupDeleteParams) and returns [`DeletedRbacGroup`](crate::types::organization::rbac_groups::DeletedRbacGroup).
pub mod rbac_groups;
/// Params and responses of `client.organization().rbac_roles()`.
///
/// - [`retrieve`](crate::resources::organization::rbac_roles::RbacRoles::retrieve) takes [`RbacRoleRetrieveParams`](crate::types::organization::rbac_roles::RbacRoleRetrieveParams) and returns [`RbacRole`](crate::types::organization::rbac_roles::RbacRole).
/// - [`list`](crate::resources::organization::rbac_roles::RbacRoles::list) takes [`RbacRoleListParams`](crate::types::organization::rbac_roles::RbacRoleListParams) and returns pages of [`RbacRole`](crate::types::organization::rbac_roles::RbacRole).
pub mod rbac_roles;
/// Params and responses of `client.organization().service_accounts()`.
///
/// - [`create`](crate::resources::organization::service_accounts::ServiceAccounts::create) takes [`ServiceAccountCreateParams`](crate::types::organization::service_accounts::ServiceAccountCreateParams) and returns [`ServiceAccount`](crate::types::organization::service_accounts::ServiceAccount).
/// - [`retrieve`](crate::resources::organization::service_accounts::ServiceAccounts::retrieve) takes [`ServiceAccountRetrieveParams`](crate::types::organization::service_accounts::ServiceAccountRetrieveParams) and returns [`ServiceAccount`](crate::types::organization::service_accounts::ServiceAccount).
/// - [`update`](crate::resources::organization::service_accounts::ServiceAccounts::update) takes [`ServiceAccountUpdateParams`](crate::types::organization::service_accounts::ServiceAccountUpdateParams) and returns [`ServiceAccount`](crate::types::organization::service_accounts::ServiceAccount).
/// - [`list`](crate::resources::organization::service_accounts::ServiceAccounts::list) takes [`ServiceAccountListParams`](crate::types::organization::service_accounts::ServiceAccountListParams) and returns pages of [`ServiceAccount`](crate::types::organization::service_accounts::ServiceAccount).
/// - [`archive`](crate::resources::organization::service_accounts::ServiceAccounts::archive) takes [`ServiceAccountArchiveParams`](crate::types::organization::service_accounts::ServiceAccountArchiveParams) and returns [`ServiceAccount`](crate::types::organization::service_accounts::ServiceAccount).
pub mod service_accounts;
/// Params and responses of `client.organization().spend_limits()`.
pub mod spend_limits;
/// Params and responses of `client.organization().telemetry_destinations()`.
///
/// - [`create`](crate::resources::organization::telemetry_destinations::TelemetryDestinations::create) takes [`TelemetryDestinationCreateParams`](crate::types::organization::telemetry_destinations::TelemetryDestinationCreateParams) and returns [`TelemetryDestination`](crate::types::organization::telemetry_destinations::TelemetryDestination).
/// - [`retrieve`](crate::resources::organization::telemetry_destinations::TelemetryDestinations::retrieve) takes [`TelemetryDestinationRetrieveParams`](crate::types::organization::telemetry_destinations::TelemetryDestinationRetrieveParams) and returns [`TelemetryDestination`](crate::types::organization::telemetry_destinations::TelemetryDestination).
/// - [`update`](crate::resources::organization::telemetry_destinations::TelemetryDestinations::update) takes [`TelemetryDestinationUpdateParams`](crate::types::organization::telemetry_destinations::TelemetryDestinationUpdateParams) and returns [`TelemetryDestination`](crate::types::organization::telemetry_destinations::TelemetryDestination).
/// - [`list`](crate::resources::organization::telemetry_destinations::TelemetryDestinations::list) takes [`TelemetryDestinationListParams`](crate::types::organization::telemetry_destinations::TelemetryDestinationListParams) and returns pages of [`TelemetryDestination`](crate::types::organization::telemetry_destinations::TelemetryDestination).
/// - [`delete`](crate::resources::organization::telemetry_destinations::TelemetryDestinations::delete) takes [`TelemetryDestinationDeleteParams`](crate::types::organization::telemetry_destinations::TelemetryDestinationDeleteParams) and returns [`DeletedTelemetryDestination`](crate::types::organization::telemetry_destinations::DeletedTelemetryDestination).
/// - [`test`](crate::resources::organization::telemetry_destinations::TelemetryDestinations::test) takes [`TelemetryDestinationTestParams`](crate::types::organization::telemetry_destinations::TelemetryDestinationTestParams) and returns [`TelemetryDestinationTestResponse`](crate::types::organization::telemetry_destinations::TelemetryDestinationTestResponse).
pub mod telemetry_destinations;
/// Params and responses of `client.organization().users()`.
///
/// - [`retrieve`](crate::resources::organization::users::Users::retrieve) takes [`UserRetrieveParams`](crate::types::organization::users::UserRetrieveParams) and returns [`OrganizationUser`](crate::types::organization::users::OrganizationUser).
/// - [`update`](crate::resources::organization::users::Users::update) takes [`UserUpdateParams`](crate::types::organization::users::UserUpdateParams) and returns [`OrganizationUser`](crate::types::organization::users::OrganizationUser).
/// - [`list`](crate::resources::organization::users::Users::list) takes [`UserListParams`](crate::types::organization::users::UserListParams) and returns pages of [`OrganizationUser`](crate::types::organization::users::OrganizationUser).
/// - [`remove`](crate::resources::organization::users::Users::remove) takes [`UserRemoveParams`](crate::types::organization::users::UserRemoveParams) and returns [`UserRemoveResponse`](crate::types::organization::users::UserRemoveResponse).
pub mod users;
/// Params and responses of `client.organization().workspaces()`.
///
/// - [`create`](crate::resources::organization::workspaces::Workspaces::create) takes [`WorkspaceCreateParams`](crate::types::organization::workspaces::WorkspaceCreateParams) and returns [`Workspace`](crate::types::organization::workspaces::Workspace).
/// - [`retrieve`](crate::resources::organization::workspaces::Workspaces::retrieve) takes [`WorkspaceRetrieveParams`](crate::types::organization::workspaces::WorkspaceRetrieveParams) and returns [`Workspace`](crate::types::organization::workspaces::Workspace).
/// - [`update`](crate::resources::organization::workspaces::Workspaces::update) takes [`WorkspaceUpdateParams`](crate::types::organization::workspaces::WorkspaceUpdateParams) and returns [`Workspace`](crate::types::organization::workspaces::Workspace).
/// - [`list`](crate::resources::organization::workspaces::Workspaces::list) takes [`WorkspaceListParams`](crate::types::organization::workspaces::WorkspaceListParams) and returns pages of [`Workspace`](crate::types::organization::workspaces::Workspace).
/// - [`archive`](crate::resources::organization::workspaces::Workspaces::archive) takes [`WorkspaceArchiveParams`](crate::types::organization::workspaces::WorkspaceArchiveParams) and returns [`Workspace`](crate::types::organization::workspaces::Workspace).
pub mod workspaces;

/// Returned by [`Organization::retrieve`].
///
/// On the wire: a JSON object with `"type": "organization"`.
///
/// [`Organization::retrieve`]: crate::resources::organization::Organization::retrieve
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "organization")]
#[non_exhaustive]
pub struct OrganizationInfo {
    /// ID of the Organization.
    pub id: String,
    /// Name of the Organization.
    pub name: String,
    pub(crate) rest: Rest,
}

impl OrganizationInfo {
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

/// The type of the [`OrganizationUser::role`] and [`OrganizationInvite::role`] fields.
///
/// [`OrganizationInvite::role`]: field@crate::types::organization::invites::OrganizationInvite::role
/// [`OrganizationUser::role`]: field@crate::types::organization::users::OrganizationUser::role
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum OrganizationRole {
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

impl OrganizationRole {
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

impl TryFrom<&str> for OrganizationRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for OrganizationRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for OrganizationRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for OrganizationRole {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for OrganizationRole {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for OrganizationRole {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Parameters for [`Organization::retrieve`](crate::resources::organization::Organization::retrieve).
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
    }
}

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

/// Params and responses of `client.beta().organization().claude_code().managed_settings().configuration()`.
///
/// - [`retrieve`](crate::resources::beta::organization::claude_code::managed_settings::configuration::Configuration::retrieve) takes [`ConfigurationRetrieveParams`](crate::types::beta::organization::claude_code::managed_settings::configuration::ConfigurationRetrieveParams) and returns [`BetaClaudeCodeManagedSettingsConfiguration`](crate::types::beta::organization::claude_code::managed_settings::configuration::BetaClaudeCodeManagedSettingsConfiguration).
/// - [`update`](crate::resources::beta::organization::claude_code::managed_settings::configuration::Configuration::update) takes [`ConfigurationUpdateParams`](crate::types::beta::organization::claude_code::managed_settings::configuration::ConfigurationUpdateParams) and returns [`BetaClaudeCodeManagedSettingsConfiguration`](crate::types::beta::organization::claude_code::managed_settings::configuration::BetaClaudeCodeManagedSettingsConfiguration).
pub mod configuration;
/// Params and responses of `client.beta().organization().claude_code().managed_settings().rbac_group_default()`.
///
/// - [`retrieve`](crate::resources::beta::organization::claude_code::managed_settings::rbac_group_default::RbacGroupDefault::retrieve) takes [`RbacGroupDefaultRetrieveParams`](crate::types::beta::organization::claude_code::managed_settings::rbac_group_default::RbacGroupDefaultRetrieveParams) and returns [`BetaClaudeCodeRbacGroupDefaultManagedSettings`](crate::types::beta::organization::claude_code::managed_settings::rbac_group_default::BetaClaudeCodeRbacGroupDefaultManagedSettings).
/// - [`update`](crate::resources::beta::organization::claude_code::managed_settings::rbac_group_default::RbacGroupDefault::update) takes [`RbacGroupDefaultUpdateParams`](crate::types::beta::organization::claude_code::managed_settings::rbac_group_default::RbacGroupDefaultUpdateParams) and returns [`BetaClaudeCodeRbacGroupDefaultManagedSettings`](crate::types::beta::organization::claude_code::managed_settings::rbac_group_default::BetaClaudeCodeRbacGroupDefaultManagedSettings).
pub mod rbac_group_default;
/// Params and responses of `client.beta().organization().claude_code().managed_settings().rbac_groups()`.
///
/// - [`retrieve`](crate::resources::beta::organization::claude_code::managed_settings::rbac_groups::RbacGroups::retrieve) takes [`RbacGroupRetrieveParams`](crate::types::beta::organization::claude_code::managed_settings::rbac_groups::RbacGroupRetrieveParams) and returns [`BetaClaudeCodeRbacGroupManagedSettings`](crate::types::beta::organization::claude_code::managed_settings::rbac_groups::BetaClaudeCodeRbacGroupManagedSettings).
/// - [`list`](crate::resources::beta::organization::claude_code::managed_settings::rbac_groups::RbacGroups::list) takes [`RbacGroupListParams`](crate::types::beta::organization::claude_code::managed_settings::rbac_groups::RbacGroupListParams) and returns pages of [`BetaClaudeCodeRbacGroupManagedSettingsSummary`](crate::types::beta::organization::claude_code::managed_settings::rbac_groups::BetaClaudeCodeRbacGroupManagedSettingsSummary).
/// - [`delete`](crate::resources::beta::organization::claude_code::managed_settings::rbac_groups::RbacGroups::delete) takes [`RbacGroupDeleteParams`](crate::types::beta::organization::claude_code::managed_settings::rbac_groups::RbacGroupDeleteParams) and returns [`BetaDeletedClaudeCodeRbacGroupManagedSettings`](crate::types::beta::organization::claude_code::managed_settings::rbac_groups::BetaDeletedClaudeCodeRbacGroupManagedSettings).
/// - [`set`](crate::resources::beta::organization::claude_code::managed_settings::rbac_groups::RbacGroups::set) takes [`RbacGroupSetParams`](crate::types::beta::organization::claude_code::managed_settings::rbac_groups::RbacGroupSetParams) and returns [`BetaClaudeCodeRbacGroupManagedSettings`](crate::types::beta::organization::claude_code::managed_settings::rbac_groups::BetaClaudeCodeRbacGroupManagedSettings).
pub mod rbac_groups;

#[doc(no_inline)]
pub use crate::types::beta::BetaCmekFeatureUnsupportedErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaRbacGroupManagedSettingsNotFoundErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaRbacGroupOrderLimitExceededErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaSettingsDocumentLimitExceededErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaSettingsHistoryLimitExceededErrorDetails;

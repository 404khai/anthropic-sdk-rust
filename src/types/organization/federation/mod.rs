// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

/// Params and responses of `client.organization().federation().issuers()`.
///
/// - [`create`](crate::resources::organization::federation::issuers::Issuers::create) takes [`IssuerCreateParams`](crate::types::organization::federation::issuers::IssuerCreateParams) and returns [`FederationIssuer`](crate::types::organization::federation::issuers::FederationIssuer).
/// - [`retrieve`](crate::resources::organization::federation::issuers::Issuers::retrieve) takes [`IssuerRetrieveParams`](crate::types::organization::federation::issuers::IssuerRetrieveParams) and returns [`FederationIssuer`](crate::types::organization::federation::issuers::FederationIssuer).
/// - [`update`](crate::resources::organization::federation::issuers::Issuers::update) takes [`IssuerUpdateParams`](crate::types::organization::federation::issuers::IssuerUpdateParams) and returns [`FederationIssuer`](crate::types::organization::federation::issuers::FederationIssuer).
/// - [`list`](crate::resources::organization::federation::issuers::Issuers::list) takes [`IssuerListParams`](crate::types::organization::federation::issuers::IssuerListParams) and returns pages of [`FederationIssuer`](crate::types::organization::federation::issuers::FederationIssuer).
/// - [`archive`](crate::resources::organization::federation::issuers::Issuers::archive) takes [`IssuerArchiveParams`](crate::types::organization::federation::issuers::IssuerArchiveParams) and returns [`FederationIssuer`](crate::types::organization::federation::issuers::FederationIssuer).
pub mod issuers;
/// Params and responses of `client.organization().federation().rules()`.
///
/// - [`create`](crate::resources::organization::federation::rules::Rules::create) takes [`RuleCreateParams`](crate::types::organization::federation::rules::RuleCreateParams) and returns [`FederationRule`](crate::types::organization::federation::rules::FederationRule).
/// - [`retrieve`](crate::resources::organization::federation::rules::Rules::retrieve) takes [`RuleRetrieveParams`](crate::types::organization::federation::rules::RuleRetrieveParams) and returns [`FederationRule`](crate::types::organization::federation::rules::FederationRule).
/// - [`update`](crate::resources::organization::federation::rules::Rules::update) takes [`RuleUpdateParams`](crate::types::organization::federation::rules::RuleUpdateParams) and returns [`FederationRule`](crate::types::organization::federation::rules::FederationRule).
/// - [`list`](crate::resources::organization::federation::rules::Rules::list) takes [`RuleListParams`](crate::types::organization::federation::rules::RuleListParams) and returns pages of [`FederationRule`](crate::types::organization::federation::rules::FederationRule).
/// - [`archive`](crate::resources::organization::federation::rules::Rules::archive) takes [`RuleArchiveParams`](crate::types::organization::federation::rules::RuleArchiveParams) and returns [`FederationRule`](crate::types::organization::federation::rules::FederationRule).
pub mod rules;

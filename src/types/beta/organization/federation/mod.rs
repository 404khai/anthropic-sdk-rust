// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

/// Params and responses of `client.beta().organization().federation().issuers()`.
///
/// - [`create`](crate::resources::beta::organization::federation::issuers::Issuers::create) takes [`IssuerCreateParams`](crate::types::beta::organization::federation::issuers::IssuerCreateParams) and returns [`BetaFederationIssuer`](crate::types::beta::organization::federation::issuers::BetaFederationIssuer).
/// - [`retrieve`](crate::resources::beta::organization::federation::issuers::Issuers::retrieve) takes [`IssuerRetrieveParams`](crate::types::beta::organization::federation::issuers::IssuerRetrieveParams) and returns [`BetaFederationIssuer`](crate::types::beta::organization::federation::issuers::BetaFederationIssuer).
/// - [`update`](crate::resources::beta::organization::federation::issuers::Issuers::update) takes [`IssuerUpdateParams`](crate::types::beta::organization::federation::issuers::IssuerUpdateParams) and returns [`BetaFederationIssuer`](crate::types::beta::organization::federation::issuers::BetaFederationIssuer).
/// - [`list`](crate::resources::beta::organization::federation::issuers::Issuers::list) takes [`IssuerListParams`](crate::types::beta::organization::federation::issuers::IssuerListParams) and returns pages of [`BetaFederationIssuer`](crate::types::beta::organization::federation::issuers::BetaFederationIssuer).
/// - [`archive`](crate::resources::beta::organization::federation::issuers::Issuers::archive) takes [`IssuerArchiveParams`](crate::types::beta::organization::federation::issuers::IssuerArchiveParams) and returns [`BetaFederationIssuer`](crate::types::beta::organization::federation::issuers::BetaFederationIssuer).
pub mod issuers;
/// Params and responses of `client.beta().organization().federation().rules()`.
///
/// - [`create`](crate::resources::beta::organization::federation::rules::Rules::create) takes [`RuleCreateParams`](crate::types::beta::organization::federation::rules::RuleCreateParams) and returns [`BetaFederationRule`](crate::types::beta::organization::federation::rules::BetaFederationRule).
/// - [`retrieve`](crate::resources::beta::organization::federation::rules::Rules::retrieve) takes [`RuleRetrieveParams`](crate::types::beta::organization::federation::rules::RuleRetrieveParams) and returns [`BetaFederationRule`](crate::types::beta::organization::federation::rules::BetaFederationRule).
/// - [`update`](crate::resources::beta::organization::federation::rules::Rules::update) takes [`RuleUpdateParams`](crate::types::beta::organization::federation::rules::RuleUpdateParams) and returns [`BetaFederationRule`](crate::types::beta::organization::federation::rules::BetaFederationRule).
/// - [`list`](crate::resources::beta::organization::federation::rules::Rules::list) takes [`RuleListParams`](crate::types::beta::organization::federation::rules::RuleListParams) and returns pages of [`BetaFederationRule`](crate::types::beta::organization::federation::rules::BetaFederationRule).
/// - [`archive`](crate::resources::beta::organization::federation::rules::Rules::archive) takes [`RuleArchiveParams`](crate::types::beta::organization::federation::rules::RuleArchiveParams) and returns [`BetaFederationRule`](crate::types::beta::organization::federation::rules::BetaFederationRule).
pub mod rules;

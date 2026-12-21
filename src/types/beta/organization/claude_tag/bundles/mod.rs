// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use wire_derive::Object;

use crate::{
    IntoParams, Nullable, Timestamp, dispatch::RequestParts, types::beta::AnthropicBeta, wire::Rest,
};

/// Params and responses of `client.beta().organization().claude_tag().bundles().credentials()`.
///
/// - [`create`](crate::resources::beta::organization::claude_tag::bundles::credentials::Credentials::create) takes [`CredentialCreateParams`](crate::types::beta::organization::claude_tag::bundles::credentials::CredentialCreateParams) and returns [`BetaClaudeTagBundleCredential`](crate::types::beta::organization::claude_tag::bundles::credentials::BetaClaudeTagBundleCredential).
/// - [`retrieve`](crate::resources::beta::organization::claude_tag::bundles::credentials::Credentials::retrieve) takes [`CredentialRetrieveParams`](crate::types::beta::organization::claude_tag::bundles::credentials::CredentialRetrieveParams) and returns [`BetaClaudeTagBundleCredential`](crate::types::beta::organization::claude_tag::bundles::credentials::BetaClaudeTagBundleCredential).
/// - [`update`](crate::resources::beta::organization::claude_tag::bundles::credentials::Credentials::update) takes [`CredentialUpdateParams`](crate::types::beta::organization::claude_tag::bundles::credentials::CredentialUpdateParams) and returns [`BetaClaudeTagBundleCredential`](crate::types::beta::organization::claude_tag::bundles::credentials::BetaClaudeTagBundleCredential).
/// - [`list`](crate::resources::beta::organization::claude_tag::bundles::credentials::Credentials::list) takes [`CredentialListParams`](crate::types::beta::organization::claude_tag::bundles::credentials::CredentialListParams) and returns pages of [`BetaClaudeTagBundleCredential`](crate::types::beta::organization::claude_tag::bundles::credentials::BetaClaudeTagBundleCredential).
/// - [`delete`](crate::resources::beta::organization::claude_tag::bundles::credentials::Credentials::delete) takes [`CredentialDeleteParams`](crate::types::beta::organization::claude_tag::bundles::credentials::CredentialDeleteParams) and returns [`BetaClaudeTagDeletedBundleCredential`](crate::types::beta::organization::claude_tag::bundles::credentials::BetaClaudeTagDeletedBundleCredential).
pub mod credentials;
/// Params and responses of `client.beta().organization().claude_tag().bundles().domains()`.
///
/// - [`create`](crate::resources::beta::organization::claude_tag::bundles::domains::Domains::create) takes [`DomainCreateParams`](crate::types::beta::organization::claude_tag::bundles::domains::DomainCreateParams) and returns [`BetaClaudeTagBundleDomain`](crate::types::beta::organization::claude_tag::bundles::domains::BetaClaudeTagBundleDomain).
/// - [`retrieve`](crate::resources::beta::organization::claude_tag::bundles::domains::Domains::retrieve) takes [`DomainRetrieveParams`](crate::types::beta::organization::claude_tag::bundles::domains::DomainRetrieveParams) and returns [`BetaClaudeTagBundleDomain`](crate::types::beta::organization::claude_tag::bundles::domains::BetaClaudeTagBundleDomain).
/// - [`update`](crate::resources::beta::organization::claude_tag::bundles::domains::Domains::update) takes [`DomainUpdateParams`](crate::types::beta::organization::claude_tag::bundles::domains::DomainUpdateParams) and returns [`BetaClaudeTagBundleDomain`](crate::types::beta::organization::claude_tag::bundles::domains::BetaClaudeTagBundleDomain).
/// - [`list`](crate::resources::beta::organization::claude_tag::bundles::domains::Domains::list) takes [`DomainListParams`](crate::types::beta::organization::claude_tag::bundles::domains::DomainListParams) and returns pages of [`BetaClaudeTagBundleDomain`](crate::types::beta::organization::claude_tag::bundles::domains::BetaClaudeTagBundleDomain).
/// - [`delete`](crate::resources::beta::organization::claude_tag::bundles::domains::Domains::delete) takes [`DomainDeleteParams`](crate::types::beta::organization::claude_tag::bundles::domains::DomainDeleteParams) and returns [`BetaClaudeTagDeletedBundleDomain`](crate::types::beta::organization::claude_tag::bundles::domains::BetaClaudeTagDeletedBundleDomain).
pub mod domains;
/// Params and responses of `client.beta().organization().claude_tag().bundles().plugins()`.
///
/// - [`retrieve`](crate::resources::beta::organization::claude_tag::bundles::plugins::Plugins::retrieve) takes [`PluginRetrieveParams`](crate::types::beta::organization::claude_tag::bundles::plugins::PluginRetrieveParams) and returns [`BetaClaudeTagBundlePlugins`](crate::types::beta::organization::claude_tag::bundles::plugins::BetaClaudeTagBundlePlugins).
/// - [`update`](crate::resources::beta::organization::claude_tag::bundles::plugins::Plugins::update) takes [`PluginUpdateParams`](crate::types::beta::organization::claude_tag::bundles::plugins::PluginUpdateParams) and returns [`BetaClaudeTagBundlePlugins`](crate::types::beta::organization::claude_tag::bundles::plugins::BetaClaudeTagBundlePlugins).
pub mod plugins;
/// Params and responses of `client.beta().organization().claude_tag().bundles().repositories()`.
///
/// - [`retrieve`](crate::resources::beta::organization::claude_tag::bundles::repositories::Repositories::retrieve) takes [`RepositoryRetrieveParams`](crate::types::beta::organization::claude_tag::bundles::repositories::RepositoryRetrieveParams) and returns [`BetaClaudeTagBundleRepositories`](crate::types::beta::organization::claude_tag::bundles::repositories::BetaClaudeTagBundleRepositories).
/// - [`update`](crate::resources::beta::organization::claude_tag::bundles::repositories::Repositories::update) takes [`RepositoryUpdateParams`](crate::types::beta::organization::claude_tag::bundles::repositories::RepositoryUpdateParams) and returns [`BetaClaudeTagBundleRepositories`](crate::types::beta::organization::claude_tag::bundles::repositories::BetaClaudeTagBundleRepositories).
pub mod repositories;
/// Params and responses of `client.beta().organization().claude_tag().bundles().targets()`.
///
/// - [`create`](crate::resources::beta::organization::claude_tag::bundles::targets::Targets::create) takes [`TargetCreateParams`](crate::types::beta::organization::claude_tag::bundles::targets::TargetCreateParams) and returns [`BetaClaudeTagBundleTarget`](crate::types::beta::organization::claude_tag::bundles::targets::BetaClaudeTagBundleTarget).
/// - [`retrieve`](crate::resources::beta::organization::claude_tag::bundles::targets::Targets::retrieve) takes [`TargetRetrieveParams`](crate::types::beta::organization::claude_tag::bundles::targets::TargetRetrieveParams) and returns [`BetaClaudeTagBundleTarget`](crate::types::beta::organization::claude_tag::bundles::targets::BetaClaudeTagBundleTarget).
/// - [`list`](crate::resources::beta::organization::claude_tag::bundles::targets::Targets::list) takes [`TargetListParams`](crate::types::beta::organization::claude_tag::bundles::targets::TargetListParams) and returns pages of [`BetaClaudeTagBundleTarget`](crate::types::beta::organization::claude_tag::bundles::targets::BetaClaudeTagBundleTarget).
/// - [`delete`](crate::resources::beta::organization::claude_tag::bundles::targets::Targets::delete) takes [`TargetDeleteParams`](crate::types::beta::organization::claude_tag::bundles::targets::TargetDeleteParams) and returns [`BetaClaudeTagDeletedBundleTarget`](crate::types::beta::organization::claude_tag::bundles::targets::BetaClaudeTagDeletedBundleTarget).
pub mod targets;

/// A named set of access that Claude can use in a Slack channel or a Slack workspace: connectors, Plugins,
/// repositories, credentials, and domains. You can create and edit a Bundle in claude.ai or through
/// this API. You can change its connectors or delete the Bundle only in claude.ai.
///
/// On the wire: a JSON object with `"type": "bundle"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "bundle")]
#[non_exhaustive]
pub struct BetaClaudeTagBundle {
    /// The Bundle's identifier. Starts with `capp_`.
    pub id: String,
    /// Time the Bundle was created.
    pub created_at: Timestamp,
    /// What the Bundle is for. Null when it has none.
    #[wire(required)]
    pub description: Option<String>,
    /// The Bundle's name. Always set.
    pub display_name: String,
    /// Instructions for Claude, added to the instructions of every session that can use the Bundle. Null
    /// when it has none.
    #[wire(required)]
    pub instructions: Option<String>,
    /// Time of the last change to the Bundle.
    pub updated_at: Timestamp,
    pub(crate) rest: Rest,
}

impl BetaClaudeTagBundle {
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

/// Parameters for [`Bundles::create`](crate::resources::beta::organization::claude_tag::bundles::Bundles::create).
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. Unknown keys in deserialized JSON are kept and sent
/// with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BundleCreateParams {
    /// The Bundle's name: a single line of up to 200 bytes (UTF-8) that is not blank. Another Bundle
    /// can have the same name.
    pub display_name: String,
    /// What the Bundle is for, up to 2,000 bytes (UTF-8). Leading and trailing white space is removed.
    /// If null or blank, the Bundle has no description.
    pub description: Nullable<String>,
    /// Instructions for Claude, up to 10,000 bytes (UTF-8), added to the instructions of every session
    /// that can use the Bundle. If null or empty, the Bundle has no instructions.
    pub instructions: Nullable<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl BundleCreateParams {
    /// Creates the params from the required `display_name`.
    #[must_use]
    pub fn new(display_name: impl Into<String>) -> Self {
        Self {
            display_name: display_name.into(),
            description: Nullable::Unset,
            instructions: Nullable::Unset,
            betas: None,
            rest: Rest::NONE,
        }
    }

    /// The Bundle's name: a single line of up to 200 bytes (UTF-8) that is not blank. Another Bundle
    /// can have the same name.
    #[must_use]
    pub fn display_name(mut self, value: impl Into<String>) -> Self {
        self.display_name = value.into();
        self.rest.reset(Self::SHAPE, "display_name");
        self
    }

    /// What the Bundle is for, up to 2,000 bytes (UTF-8). Leading and trailing white space is removed.
    /// If null or blank, the Bundle has no description.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn description(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.description = value.into();
        self
    }

    /// Instructions for Claude, up to 10,000 bytes (UTF-8), added to the instructions of every session
    /// that can use the Bundle. If null or empty, the Bundle has no instructions.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn instructions(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.instructions = value.into();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// Parameters for [`Bundles::retrieve`](crate::resources::beta::organization::claude_tag::bundles::Bundles::retrieve).
///
/// `bundle_id` is the only required value, so the method also accepts it alone: `retrieve("…")`. Use
/// this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BundleRetrieveParams {
    /// The Bundle's identifier, starting with `capp_`.
    pub bundle_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl BundleRetrieveParams {
    /// Creates the params from the required `bundle_id`.
    #[must_use]
    pub fn new(bundle_id: impl Into<String>) -> Self {
        Self {
            bundle_id: bundle_id.into(),
            betas: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<BundleRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<BundleRetrieveParams> {
        BundleRetrieveParams::new(self)
    }
}

impl IntoParams<BundleRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<BundleRetrieveParams> {
        BundleRetrieveParams::new(self)
    }
}

impl IntoParams<BundleRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<BundleRetrieveParams> {
        BundleRetrieveParams::new(self)
    }
}

/// Parameters for [`Bundles::update`](crate::resources::beta::organization::claude_tag::bundles::Bundles::update).
///
/// `bundle_id` is the only required value, so the method also accepts it alone: `update("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct BundleUpdateParams {
    /// The Bundle's identifier, starting with `capp_`.
    #[wire(beside)]
    pub bundle_id: String,
    /// What the Bundle is for, up to 2,000 bytes (UTF-8). Leading and trailing white space is removed.
    /// Null or blank clears it.
    pub description: Nullable<String>,
    /// The Bundle's name: a single line of up to 200 bytes (UTF-8) that is not blank. Another Bundle
    /// can have the same name.
    pub display_name: Option<String>,
    /// Instructions for Claude, up to 10,000 bytes (UTF-8), added to the instructions of every session
    /// that can use the Bundle. Null or an empty string clears them.
    pub instructions: Nullable<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl BundleUpdateParams {
    /// Creates the params from the required `bundle_id`.
    #[must_use]
    pub fn new(bundle_id: impl Into<String>) -> Self {
        Self {
            bundle_id: bundle_id.into(),
            description: Nullable::Unset,
            display_name: None,
            instructions: Nullable::Unset,
            betas: None,
            rest: Rest::NONE,
        }
    }

    /// What the Bundle is for, up to 2,000 bytes (UTF-8). Leading and trailing white space is removed.
    /// Null or blank clears it.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn description(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.description = value.into();
        self
    }

    /// The Bundle's name: a single line of up to 200 bytes (UTF-8) that is not blank. Another Bundle
    /// can have the same name.
    #[must_use]
    pub fn display_name(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.display_name = value.into_option();
        self
    }

    /// Instructions for Claude, up to 10,000 bytes (UTF-8), added to the instructions of every session
    /// that can use the Bundle. Null or an empty string clears them.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn instructions(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.instructions = value.into();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<BundleUpdateParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<BundleUpdateParams> {
        BundleUpdateParams::new(self)
    }
}

impl IntoParams<BundleUpdateParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<BundleUpdateParams> {
        BundleUpdateParams::new(self)
    }
}

impl IntoParams<BundleUpdateParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<BundleUpdateParams> {
        BundleUpdateParams::new(self)
    }
}

/// Parameters for [`Bundles::list`](crate::resources::beta::organization::claude_tag::bundles::Bundles::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct BundleListParams {
    /// Number of items to return per page, between 1 and 100\. Defaults to 20\.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// Opaque cursor from a previous response's `next_page`.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl BundleListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of items to return per page, between 1 and 100\. Defaults to 20\.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Opaque cursor from a previous response's `next_page`.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl BundleCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.bundles.create",
                    "/v1/organizations/claude_tag/bundles",
                )
                .created_id("anthropic.organization.claude_tag.bundle.id", "id")
            },
            http::Method::POST,
            "/v1/organizations/claude_tag/bundles",
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "experimental-claude-tag-2026-10-21",
        )
        .qualifiers(&[("beta", "true")])
        .non_idempotent()
        .json(self)
    }
}

impl BundleRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/claude_tag/bundles/{}",
            crate::dispatch::path_segment("bundle_id", &self.bundle_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.bundles.retrieve",
                    "/v1/organizations/claude_tag/bundles/{bundle_id}",
                )
                .path_ids(&["anthropic.organization.claude_tag.bundle.id"])
            },
            http::Method::GET,
            path,
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "experimental-claude-tag-2026-10-21",
        )
        .qualifiers(&[("beta", "true")]))
    }
}

impl BundleUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/claude_tag/bundles/{}",
            crate::dispatch::path_segment("bundle_id", &self.bundle_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.bundles.update",
                    "/v1/organizations/claude_tag/bundles/{bundle_id}",
                )
                .path_ids(&["anthropic.organization.claude_tag.bundle.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "experimental-claude-tag-2026-10-21",
        )
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl BundleListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.bundles.list",
                    "/v1/organizations/claude_tag/bundles",
                )
                .query(&["limit", "page"])
            },
            http::Method::GET,
            "/v1/organizations/claude_tag/bundles",
        )
        .query("limit", &self.limit)
        .query("page", &self.page)
        .list_header(
            "anthropic-beta",
            &self.betas,
            "experimental-claude-tag-2026-10-21",
        )
        .qualifiers(&[("beta", "true")])
    }
}

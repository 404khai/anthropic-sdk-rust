// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use wire_derive::Object;

use crate::{IntoParams, Nullable, dispatch::RequestParts, types::beta::AnthropicBeta, wire::Rest};

/// The Plugins a Bundle holds, which load in the sessions that can use the Bundle.
///
/// On the wire: a JSON object with `"type": "bundle_plugins"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "bundle_plugins")]
#[non_exhaustive]
pub struct BetaClaudeTagBundlePlugins {
    /// The Bundle's identifier. Starts with `capp_`.
    pub bundle_id: String,
    /// The Plugins' identifiers, in the order the Bundle holds them. Each starts with `plugin_`, except
    /// that an entry added in claude.ai can have another form. Empty when it holds none.
    pub plugin_ids: Vec<String>,
    pub(crate) rest: Rest,
}

impl BetaClaudeTagBundlePlugins {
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

/// Parameters for [`Plugins::retrieve`](crate::resources::beta::organization::claude_tag::bundles::plugins::Plugins::retrieve).
///
/// `bundle_id` is the only required value, so the method also accepts it alone: `retrieve("…")`. Use
/// this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PluginRetrieveParams {
    /// The Bundle's identifier, starting with `capp_`.
    pub bundle_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl PluginRetrieveParams {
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

impl IntoParams<PluginRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<PluginRetrieveParams> {
        PluginRetrieveParams::new(self)
    }
}

impl IntoParams<PluginRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<PluginRetrieveParams> {
        PluginRetrieveParams::new(self)
    }
}

impl IntoParams<PluginRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<PluginRetrieveParams> {
        PluginRetrieveParams::new(self)
    }
}

/// Parameters for [`Plugins::update`](crate::resources::beta::organization::claude_tag::bundles::plugins::Plugins::update).
///
/// `bundle_id` is the only required value, so the method also accepts it alone: `update("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct PluginUpdateParams {
    /// The Bundle's identifier, starting with `capp_`.
    #[wire(beside)]
    pub bundle_id: String,
    /// The Plugins the Bundle is to hold, which replace the whole list. Each one the update adds is
    /// an identifier starting with `plugin_`, and entries the Bundle already holds can be sent back as
    /// they are. At most 200 distinct entries when the update adds one. Null or an empty list clears it.
    pub plugin_ids: Nullable<Vec<String>>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl PluginUpdateParams {
    /// Creates the params from the required `bundle_id`.
    #[must_use]
    pub fn new(bundle_id: impl Into<String>) -> Self {
        Self {
            bundle_id: bundle_id.into(),
            plugin_ids: Nullable::Unset,
            betas: None,
            rest: Rest::NONE,
        }
    }

    /// The Plugins the Bundle is to hold, which replace the whole list. Each one the update adds is
    /// an identifier starting with `plugin_`, and entries the Bundle already holds can be sent back as
    /// they are. At most 200 distinct entries when the update adds one. Null or an empty list clears it.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn plugin_ids(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.plugin_ids = value.into();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`plugin_ids`](field@Self::plugin_ids).
    #[must_use]
    pub fn add_plugin_id(mut self, value: impl Into<String>) -> Self {
        self.plugin_ids.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<PluginUpdateParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<PluginUpdateParams> {
        PluginUpdateParams::new(self)
    }
}

impl IntoParams<PluginUpdateParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<PluginUpdateParams> {
        PluginUpdateParams::new(self)
    }
}

impl IntoParams<PluginUpdateParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<PluginUpdateParams> {
        PluginUpdateParams::new(self)
    }
}

impl PluginRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/claude_tag/bundles/{}/plugins",
            crate::dispatch::path_segment("bundle_id", &self.bundle_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.bundles.plugins.retrieve",
                    "/v1/organizations/claude_tag/bundles/{bundle_id}/plugins",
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

impl PluginUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/claude_tag/bundles/{}/plugins",
            crate::dispatch::path_segment("bundle_id", &self.bundle_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.bundles.plugins.update",
                    "/v1/organizations/claude_tag/bundles/{bundle_id}/plugins",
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

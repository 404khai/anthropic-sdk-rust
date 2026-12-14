// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use wire_derive::Object;

use crate::{
    IntoParams, Nullable, Timestamp, dispatch::RequestParts, types::beta::AnthropicBeta, wire::Rest,
};

/// Params and responses of `client.beta().tunnels().certificates()`.
///
/// - [`create`](crate::resources::beta::tunnels::certificates::Certificates::create) takes [`CertificateCreateParams`](crate::types::beta::tunnels::certificates::CertificateCreateParams) and returns [`BetaTunnelCertificate`](crate::types::beta::tunnels::certificates::BetaTunnelCertificate).
/// - [`retrieve`](crate::resources::beta::tunnels::certificates::Certificates::retrieve) takes [`CertificateRetrieveParams`](crate::types::beta::tunnels::certificates::CertificateRetrieveParams) and returns [`BetaTunnelCertificate`](crate::types::beta::tunnels::certificates::BetaTunnelCertificate).
/// - [`list`](crate::resources::beta::tunnels::certificates::Certificates::list) takes [`CertificateListParams`](crate::types::beta::tunnels::certificates::CertificateListParams) and returns pages of [`BetaTunnelCertificate`](crate::types::beta::tunnels::certificates::BetaTunnelCertificate).
/// - [`archive`](crate::resources::beta::tunnels::certificates::Certificates::archive) takes [`CertificateArchiveParams`](crate::types::beta::tunnels::certificates::CertificateArchiveParams) and returns [`BetaTunnelCertificate`](crate::types::beta::tunnels::certificates::BetaTunnelCertificate).
pub mod certificates;

/// An MCP tunnel.
///
/// On the wire: a JSON object with `"type": "tunnel"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "tunnel")]
#[non_exhaustive]
pub struct BetaTunnel {
    /// Unique identifier for the tunnel, prefixed with `tnl_`.
    pub id: String,
    /// RFC 3339 datetime string indicating when the tunnel was archived. Null if it is not archived.
    #[wire(required)]
    pub archived_at: Option<Timestamp>,
    /// RFC 3339 datetime string indicating when the tunnel was created.
    pub created_at: Timestamp,
    /// Human-readable name for the tunnel (1-255 characters). Null if unset.
    #[wire(required)]
    pub display_name: Option<String>,
    /// Anthropic-assigned hostname for the tunnel. MCP server URLs whose host is a subdomain of this
    /// value are routed through the tunnel. Globally unique and never reused, even after the tunnel
    /// is archived.
    pub domain: String,
    pub(crate) rest: Rest,
}

impl BetaTunnel {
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

/// A tunnel's connector token.
///
/// On the wire: a JSON object with `"type": "tunnel_token"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "tunnel_token")]
#[non_exhaustive]
pub struct BetaTunnelToken {
    /// Stable identifier for the current token value. Changes when the token is rotated.
    pub id: String,
    /// The connector token used to run the tunnel. Treat as a credential.
    #[wire(secret)]
    pub tunnel_token: String,
    pub(crate) rest: Rest,
}

impl BetaTunnelToken {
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

/// Parameters for [`Tunnels::create`](crate::resources::beta::tunnels::Tunnels::create).
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. Unknown keys in deserialized JSON are kept and sent
/// with the request.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct TunnelCreateParams {
    /// Optional human-readable name for the tunnel (1-255 characters).
    pub display_name: Nullable<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `mcp-tunnels-2026-06-22`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    #[wire(beside)]
    pub workspace_id: Option<String>,
    pub(crate) rest: Rest,
}

impl TunnelCreateParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Optional human-readable name for the tunnel (1-255 characters).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn display_name(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.display_name = value.into();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `mcp-tunnels-2026-06-22`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// Parameters for [`Tunnels::retrieve`](crate::resources::beta::tunnels::Tunnels::retrieve).
///
/// `tunnel_id` is the only required value, so the method also accepts it alone: `retrieve("…")`. Use
/// this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TunnelRetrieveParams {
    /// ID of the tunnel (`tnl_...`).
    pub tunnel_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `mcp-tunnels-2026-06-22`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    pub workspace_id: Option<String>,
}

impl TunnelRetrieveParams {
    /// Creates the params from the required `tunnel_id`.
    #[must_use]
    pub fn new(tunnel_id: impl Into<String>) -> Self {
        Self {
            tunnel_id: tunnel_id.into(),
            betas: None,
            workspace_id: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `mcp-tunnels-2026-06-22`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<TunnelRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<TunnelRetrieveParams> {
        TunnelRetrieveParams::new(self)
    }
}

impl IntoParams<TunnelRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<TunnelRetrieveParams> {
        TunnelRetrieveParams::new(self)
    }
}

impl IntoParams<TunnelRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<TunnelRetrieveParams> {
        TunnelRetrieveParams::new(self)
    }
}

/// Parameters for [`Tunnels::list`](crate::resources::beta::tunnels::Tunnels::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct TunnelListParams {
    /// Whether to include archived tunnels in the results. Defaults to false.
    ///
    /// Sent as the `include_archived` query parameter.
    pub include_archived: Option<bool>,
    /// Maximum number of tunnels to return per page. Defaults to 20, maximum 1000\.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// Opaque pagination cursor from a previous `list_tunnels` response.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `mcp-tunnels-2026-06-22`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    pub workspace_id: Option<String>,
}

impl TunnelListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether to include archived tunnels in the results. Defaults to false.
    #[must_use]
    pub fn include_archived(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.include_archived = value.into_option();
        self
    }

    /// Maximum number of tunnels to return per page. Defaults to 20, maximum 1000\.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Opaque pagination cursor from a previous `list_tunnels` response.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `mcp-tunnels-2026-06-22`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// Parameters for [`Tunnels::archive`](crate::resources::beta::tunnels::Tunnels::archive).
///
/// `tunnel_id` is the only required value, so the method also accepts it alone: `archive("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TunnelArchiveParams {
    /// ID of the tunnel (`tnl_...`).
    pub tunnel_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `mcp-tunnels-2026-06-22`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    pub workspace_id: Option<String>,
}

impl TunnelArchiveParams {
    /// Creates the params from the required `tunnel_id`.
    #[must_use]
    pub fn new(tunnel_id: impl Into<String>) -> Self {
        Self {
            tunnel_id: tunnel_id.into(),
            betas: None,
            workspace_id: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `mcp-tunnels-2026-06-22`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<TunnelArchiveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<TunnelArchiveParams> {
        TunnelArchiveParams::new(self)
    }
}

impl IntoParams<TunnelArchiveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<TunnelArchiveParams> {
        TunnelArchiveParams::new(self)
    }
}

impl IntoParams<TunnelArchiveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<TunnelArchiveParams> {
        TunnelArchiveParams::new(self)
    }
}

/// Parameters for [`Tunnels::reveal_token`](crate::resources::beta::tunnels::Tunnels::reveal_token).
///
/// `tunnel_id` is the only required value, so the method also accepts it alone: `reveal_token("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TunnelRevealTokenParams {
    /// ID of the tunnel (`tnl_...`).
    pub tunnel_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `mcp-tunnels-2026-06-22`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    pub workspace_id: Option<String>,
}

impl TunnelRevealTokenParams {
    /// Creates the params from the required `tunnel_id`.
    #[must_use]
    pub fn new(tunnel_id: impl Into<String>) -> Self {
        Self {
            tunnel_id: tunnel_id.into(),
            betas: None,
            workspace_id: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `mcp-tunnels-2026-06-22`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<TunnelRevealTokenParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<TunnelRevealTokenParams> {
        TunnelRevealTokenParams::new(self)
    }
}

impl IntoParams<TunnelRevealTokenParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<TunnelRevealTokenParams> {
        TunnelRevealTokenParams::new(self)
    }
}

impl IntoParams<TunnelRevealTokenParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<TunnelRevealTokenParams> {
        TunnelRevealTokenParams::new(self)
    }
}

/// Parameters for [`Tunnels::rotate_token`](crate::resources::beta::tunnels::Tunnels::rotate_token).
///
/// `tunnel_id` is the only required value, so the method also accepts it alone: `rotate_token("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct TunnelRotateTokenParams {
    /// ID of the tunnel (`tnl_...`).
    #[wire(beside)]
    pub tunnel_id: String,
    /// Optional free-text reason for the rotation, recorded for audit.
    pub reason: Nullable<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `mcp-tunnels-2026-06-22`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    #[wire(beside)]
    pub workspace_id: Option<String>,
    pub(crate) rest: Rest,
}

impl TunnelRotateTokenParams {
    /// Creates the params from the required `tunnel_id`.
    #[must_use]
    pub fn new(tunnel_id: impl Into<String>) -> Self {
        Self {
            tunnel_id: tunnel_id.into(),
            reason: Nullable::Unset,
            betas: None,
            workspace_id: None,
            rest: Rest::NONE,
        }
    }

    /// Optional free-text reason for the rotation, recorded for audit.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn reason(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.reason = value.into();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `mcp-tunnels-2026-06-22`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<TunnelRotateTokenParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<TunnelRotateTokenParams> {
        TunnelRotateTokenParams::new(self)
    }
}

impl IntoParams<TunnelRotateTokenParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<TunnelRotateTokenParams> {
        TunnelRotateTokenParams::new(self)
    }
}

impl IntoParams<TunnelRotateTokenParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<TunnelRotateTokenParams> {
        TunnelRotateTokenParams::new(self)
    }
}

impl TunnelCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new("anthropic.tunnels.create", "/v1/tunnels")
                    .created_id("anthropic.tunnel.id", "id")
            },
            http::Method::POST,
            "/v1/tunnels",
        )
        .list_header("anthropic-beta", &self.betas, "mcp-tunnels-2026-06-22")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
        .non_idempotent()
        .json(self)
    }
}

impl TunnelRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/tunnels/{}",
            crate::dispatch::path_segment("tunnel_id", &self.tunnel_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.tunnels.retrieve",
                    "/v1/tunnels/{tunnel_id}",
                )
                .path_ids(&["anthropic.tunnel.id"])
            },
            http::Method::GET,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "mcp-tunnels-2026-06-22")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl TunnelListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new("anthropic.tunnels.list", "/v1/tunnels").query(&[
                    "include_archived",
                    "limit",
                    "page",
                ])
            },
            http::Method::GET,
            "/v1/tunnels",
        )
        .query("include_archived", &self.include_archived)
        .query("limit", &self.limit)
        .query("page", &self.page)
        .list_header("anthropic-beta", &self.betas, "mcp-tunnels-2026-06-22")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
    }
}

impl TunnelArchiveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/tunnels/{}/archive",
            crate::dispatch::path_segment("tunnel_id", &self.tunnel_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.tunnels.archive",
                    "/v1/tunnels/{tunnel_id}/archive",
                )
                .path_ids(&["anthropic.tunnel.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "mcp-tunnels-2026-06-22")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl TunnelRevealTokenParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/tunnels/{}/reveal_token",
            crate::dispatch::path_segment("tunnel_id", &self.tunnel_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.tunnels.reveal_token",
                    "/v1/tunnels/{tunnel_id}/reveal_token",
                )
                .path_ids(&["anthropic.tunnel.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "mcp-tunnels-2026-06-22")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl TunnelRotateTokenParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/tunnels/{}/rotate_token",
            crate::dispatch::path_segment("tunnel_id", &self.tunnel_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.tunnels.rotate_token",
                    "/v1/tunnels/{tunnel_id}/rotate_token",
                )
                .path_ids(&["anthropic.tunnel.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "mcp-tunnels-2026-06-22")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

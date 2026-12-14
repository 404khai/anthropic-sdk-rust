// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, marker::PhantomData};

use serde_json::Value;
use wire_derive::Object;

use crate::{
    IntoParams, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::beta::AnthropicBeta,
    wire::{Rest, Wire},
};

/// A CA certificate attached to a tunnel.
///
/// On the wire: a JSON object with `"type": "tunnel_certificate"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "tunnel_certificate")]
#[non_exhaustive]
pub struct BetaTunnelCertificate {
    /// Unique identifier for the certificate, prefixed with `tcrt_`.
    pub id: String,
    /// RFC 3339 datetime string indicating when the certificate was archived. Null if it is still in
    /// the trusted set.
    #[wire(required)]
    pub archived_at: Option<Timestamp>,
    /// RFC 3339 datetime string indicating when the certificate was registered.
    pub created_at: Timestamp,
    /// RFC 3339 datetime string indicating when the certificate expires, or `null` if it does not expire.
    #[wire(required)]
    pub expires_at: Option<Timestamp>,
    /// Lowercase hex SHA-256 fingerprint of the certificate's DER encoding.
    pub fingerprint: String,
    /// ID of the tunnel the certificate is registered against.
    pub tunnel_id: String,
    pub(crate) rest: Rest,
}

impl BetaTunnelCertificate {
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

/// Parameters for [`Certificates::create`](crate::resources::beta::tunnels::certificates::Certificates::create).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct CertificateCreateParams {
    /// ID of the tunnel (`tnl_...`).
    #[wire(beside)]
    pub tunnel_id: String,
    /// PEM-encoded X.509 CA certificate. Must contain exactly one certificate and no private-key material.
    /// Maximum 8KB.
    pub ca_certificate_pem: String,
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

impl CertificateCreateParams {
    /// PEM-encoded X.509 CA certificate. Must contain exactly one certificate and no private-key material.
    /// Maximum 8KB.
    #[must_use]
    pub fn ca_certificate_pem(mut self, value: impl Into<String>) -> Self {
        self.ca_certificate_pem = value.into();
        self.rest.reset(Self::SHAPE, "ca_certificate_pem");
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

/// A builder for [`CertificateCreateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `tunnel_id`
/// - `ca_certificate_pem`
#[must_use]
pub struct CertificateCreateParamsBuilder<_S>(CertificateCreateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum tunnel_id {}

    #[derive(Debug)]
    pub enum ca_certificate_pem {}

    impl CertificateCreateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](CertificateCreateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> CertificateCreateParamsBuilder<(Unset<tunnel_id>, Unset<ca_certificate_pem>)> {
            let blank = Self {
                tunnel_id: Wire::empty(),
                ca_certificate_pem: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
                rest: Rest::NONE,
            };
            CertificateCreateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> CertificateCreateParamsBuilder<(_S1, _S2)> {
    /// Sets [`tunnel_id`](field@CertificateCreateParams::tunnel_id).
    #[inline]
    pub fn tunnel_id(
        mut self,
        value: impl Into<String>,
    ) -> CertificateCreateParamsBuilder<(Set, _S2)> {
        self.0.tunnel_id = value.into();
        CertificateCreateParamsBuilder(self.0, PhantomData)
    }

    /// PEM-encoded X.509 CA certificate. Must contain exactly one certificate and no private-key material.
    /// Maximum 8KB.
    #[inline]
    pub fn ca_certificate_pem(
        mut self,
        value: impl Into<String>,
    ) -> CertificateCreateParamsBuilder<(_S1, Set)> {
        self.0 = self.0.ca_certificate_pem(value);
        CertificateCreateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> CertificateCreateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> CertificateCreateParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `mcp-tunnels-2026-06-22`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    #[inline]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.workspace_id(value);
        self
    }

    /// Appends to [`betas`](field@CertificateCreateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`CertificateCreateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for CertificateCreateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for CertificateCreateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("CertificateCreateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Certificates::retrieve`](crate::resources::beta::tunnels::certificates::Certificates::retrieve).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CertificateRetrieveParams {
    /// ID of the tunnel (`tnl_...`).
    pub tunnel_id: String,
    /// ID of the certificate (`tcrt_...`).
    pub certificate_id: String,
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

impl CertificateRetrieveParams {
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

/// A builder for [`CertificateRetrieveParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `tunnel_id`
/// - `certificate_id`
#[must_use]
pub struct CertificateRetrieveParamsBuilder<_S>(CertificateRetrieveParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum tunnel_id {}

    #[derive(Debug)]
    pub enum certificate_id {}

    impl CertificateRetrieveParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](CertificateRetrieveParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> CertificateRetrieveParamsBuilder<(Unset<tunnel_id>, Unset<certificate_id>)> {
            let blank = Self {
                tunnel_id: Wire::empty(),
                certificate_id: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
            };
            CertificateRetrieveParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> CertificateRetrieveParamsBuilder<(_S1, _S2)> {
    /// Sets [`tunnel_id`](field@CertificateRetrieveParams::tunnel_id).
    #[inline]
    pub fn tunnel_id(
        mut self,
        value: impl Into<String>,
    ) -> CertificateRetrieveParamsBuilder<(Set, _S2)> {
        self.0.tunnel_id = value.into();
        CertificateRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`certificate_id`](field@CertificateRetrieveParams::certificate_id).
    #[inline]
    pub fn certificate_id(
        mut self,
        value: impl Into<String>,
    ) -> CertificateRetrieveParamsBuilder<(_S1, Set)> {
        self.0.certificate_id = value.into();
        CertificateRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> CertificateRetrieveParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> CertificateRetrieveParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `mcp-tunnels-2026-06-22`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    #[inline]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.workspace_id(value);
        self
    }

    /// Appends to [`betas`](field@CertificateRetrieveParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for CertificateRetrieveParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for CertificateRetrieveParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("CertificateRetrieveParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Certificates::list`](crate::resources::beta::tunnels::certificates::Certificates::list).
///
/// `tunnel_id` is the only required value, so the method also accepts it alone: `list("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CertificateListParams {
    /// ID of the tunnel (`tnl_...`).
    pub tunnel_id: String,
    /// Whether to include archived certificates in the results. Defaults to false.
    ///
    /// Sent as the `include_archived` query parameter.
    pub include_archived: Option<bool>,
    /// Maximum number of certificates to return per page. Defaults to 20, maximum 1000\.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// Opaque pagination cursor from a previous `list_tunnel_certificates` response.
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

impl CertificateListParams {
    /// Creates the params from the required `tunnel_id`.
    #[must_use]
    pub fn new(tunnel_id: impl Into<String>) -> Self {
        Self {
            tunnel_id: tunnel_id.into(),
            include_archived: None,
            limit: None,
            page: None,
            betas: None,
            workspace_id: None,
        }
    }

    /// Whether to include archived certificates in the results. Defaults to false.
    #[must_use]
    pub fn include_archived(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.include_archived = value.into_option();
        self
    }

    /// Maximum number of certificates to return per page. Defaults to 20, maximum 1000\.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Opaque pagination cursor from a previous `list_tunnel_certificates` response.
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

impl IntoParams<CertificateListParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<CertificateListParams> {
        CertificateListParams::new(self)
    }
}

impl IntoParams<CertificateListParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<CertificateListParams> {
        CertificateListParams::new(self)
    }
}

impl IntoParams<CertificateListParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<CertificateListParams> {
        CertificateListParams::new(self)
    }
}

/// Parameters for [`Certificates::archive`](crate::resources::beta::tunnels::certificates::Certificates::archive).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CertificateArchiveParams {
    /// ID of the tunnel (`tnl_...`).
    pub tunnel_id: String,
    /// ID of the certificate to archive (`tcrt_...`).
    pub certificate_id: String,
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

impl CertificateArchiveParams {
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

/// A builder for [`CertificateArchiveParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `tunnel_id`
/// - `certificate_id`
#[must_use]
pub struct CertificateArchiveParamsBuilder<_S>(CertificateArchiveParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum tunnel_id {}

    #[derive(Debug)]
    pub enum certificate_id {}

    impl CertificateArchiveParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](CertificateArchiveParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> CertificateArchiveParamsBuilder<(Unset<tunnel_id>, Unset<certificate_id>)> {
            let blank = Self {
                tunnel_id: Wire::empty(),
                certificate_id: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
            };
            CertificateArchiveParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> CertificateArchiveParamsBuilder<(_S1, _S2)> {
    /// Sets [`tunnel_id`](field@CertificateArchiveParams::tunnel_id).
    #[inline]
    pub fn tunnel_id(
        mut self,
        value: impl Into<String>,
    ) -> CertificateArchiveParamsBuilder<(Set, _S2)> {
        self.0.tunnel_id = value.into();
        CertificateArchiveParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`certificate_id`](field@CertificateArchiveParams::certificate_id).
    #[inline]
    pub fn certificate_id(
        mut self,
        value: impl Into<String>,
    ) -> CertificateArchiveParamsBuilder<(_S1, Set)> {
        self.0.certificate_id = value.into();
        CertificateArchiveParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> CertificateArchiveParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> CertificateArchiveParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `mcp-tunnels-2026-06-22`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    #[inline]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.workspace_id(value);
        self
    }

    /// Appends to [`betas`](field@CertificateArchiveParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for CertificateArchiveParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for CertificateArchiveParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("CertificateArchiveParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl CertificateCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/tunnels/{}/certificates",
            crate::dispatch::path_segment("tunnel_id", &self.tunnel_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.tunnels.certificates.create",
                    "/v1/tunnels/{tunnel_id}/certificates",
                )
                .path_ids(&["anthropic.tunnel.id"])
                .created_id("anthropic.tunnel.certificate.id", "id")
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

impl CertificateRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/tunnels/{}/certificates/{}",
            crate::dispatch::path_segment("tunnel_id", &self.tunnel_id)?,
            crate::dispatch::path_segment("certificate_id", &self.certificate_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.tunnels.certificates.retrieve",
                    "/v1/tunnels/{tunnel_id}/certificates/{certificate_id}",
                )
                .path_ids(&["anthropic.tunnel.id", "anthropic.tunnel.certificate.id"])
            },
            http::Method::GET,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "mcp-tunnels-2026-06-22")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl CertificateListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/tunnels/{}/certificates",
            crate::dispatch::path_segment("tunnel_id", &self.tunnel_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.tunnels.certificates.list",
                    "/v1/tunnels/{tunnel_id}/certificates",
                )
                .query(&["include_archived", "limit", "page"])
                .path_ids(&["anthropic.tunnel.id"])
            },
            http::Method::GET,
            path,
        )
        .query("include_archived", &self.include_archived)
        .query("limit", &self.limit)
        .query("page", &self.page)
        .list_header("anthropic-beta", &self.betas, "mcp-tunnels-2026-06-22")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl CertificateArchiveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/tunnels/{}/certificates/{}/archive",
            crate::dispatch::path_segment("tunnel_id", &self.tunnel_id)?,
            crate::dispatch::path_segment("certificate_id", &self.certificate_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.tunnels.certificates.archive",
                    "/v1/tunnels/{tunnel_id}/certificates/{certificate_id}/archive",
                )
                .path_ids(&["anthropic.tunnel.id", "anthropic.tunnel.certificate.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "mcp-tunnels-2026-06-22")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

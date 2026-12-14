// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use wire_derive::Object;

use crate::{
    IntoParams, Timestamp,
    dispatch::RequestParts,
    types::beta::{AnthropicBeta, organization::connectors::BetaDirectoryConnector},
    wire::Rest,
};

/// Stops the organization's members from asking for one directory connector. It has no ID of its own
/// and is addressed by `directory_connector.id`.
///
/// On the wire: a JSON object with `"type": "connector_request_block"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "connector_request_block")]
#[non_exhaustive]
pub struct BetaConnectorRequestBlock {
    /// RFC 3339 datetime string: when the block was last set. Setting a block through this API when one
    /// is already present does not change it, and an owner who declines the connector with a block again
    /// in claude.ai moves it.
    pub created_at: Timestamp,
    /// The blocked directory connector. When the connector directory does not show the listing to the
    /// organization, only `id` is set.
    #[wire(lazy)]
    pub directory_connector: BetaDirectoryConnector,
    pub(crate) rest: Rest,
}

impl BetaConnectorRequestBlock {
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

/// Returned by [`ConnectorRequestBlocks::delete`].
///
/// On the wire: a JSON object with `"type": "connector_request_block_deleted"`.
///
/// [`ConnectorRequestBlocks::delete`]: crate::resources::beta::organization::connector_request_blocks::ConnectorRequestBlocks::delete
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "connector_request_block_deleted")]
#[non_exhaustive]
pub struct BetaDeletedConnectorRequestBlock {
    /// The directory connector whose block was removed (prefixed `mcpd_`).
    pub directory_connector_id: String,
    pub(crate) rest: Rest,
}

impl BetaDeletedConnectorRequestBlock {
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

/// Parameters for [`ConnectorRequestBlocks::retrieve`](crate::resources::beta::organization::connector_request_blocks::ConnectorRequestBlocks::retrieve).
///
/// `directory_connector_id` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ConnectorRequestBlockRetrieveParams {
    /// ID of the connector's listing in the connector directory (prefixed `mcpd_`), the same ID as `directory_connector.id`
    /// on Connector Requests and Connector Request Blocks.
    pub directory_connector_id: String,
    /// For a `read:compliance_org_data` or `read:org_audit` key created for all of a parent organization's
    /// linked organizations: a child organization of that parent to read instead of the organization
    /// the key was created in, given as the organization's UUID or its `org_`-prefixed ID. A value that
    /// is neither returns a 400; an organization that is not a child of the key's parent, or where the
    /// Connectors API is not available, returns a 404\. Any other key may pass only its own organization's
    /// ID here; another organization returns a 404\. A key with no organization of its own must always
    /// pass `organization_id`.
    ///
    /// Sent as the `organization_id` query parameter.
    pub organization_id: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-connectors-2026-09-16`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl ConnectorRequestBlockRetrieveParams {
    /// Creates the params from the required `directory_connector_id`.
    #[must_use]
    pub fn new(directory_connector_id: impl Into<String>) -> Self {
        Self {
            directory_connector_id: directory_connector_id.into(),
            organization_id: None,
            betas: None,
        }
    }

    /// For a `read:compliance_org_data` or `read:org_audit` key created for all of a parent organization's
    /// linked organizations: a child organization of that parent to read instead of the organization
    /// the key was created in, given as the organization's UUID or its `org_`-prefixed ID. A value that
    /// is neither returns a 400; an organization that is not a child of the key's parent, or where the
    /// Connectors API is not available, returns a 404\. Any other key may pass only its own organization's
    /// ID here; another organization returns a 404\. A key with no organization of its own must always
    /// pass `organization_id`.
    #[must_use]
    pub fn organization_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.organization_id = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-connectors-2026-09-16`.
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

impl IntoParams<ConnectorRequestBlockRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<ConnectorRequestBlockRetrieveParams> {
        ConnectorRequestBlockRetrieveParams::new(self)
    }
}

impl IntoParams<ConnectorRequestBlockRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<ConnectorRequestBlockRetrieveParams> {
        ConnectorRequestBlockRetrieveParams::new(self)
    }
}

impl IntoParams<ConnectorRequestBlockRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<ConnectorRequestBlockRetrieveParams> {
        ConnectorRequestBlockRetrieveParams::new(self)
    }
}

/// Parameters for [`ConnectorRequestBlocks::list`](crate::resources::beta::organization::connector_request_blocks::ConnectorRequestBlocks::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct ConnectorRequestBlockListParams {
    /// Page size; default 20, max 1000\.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// For a `read:compliance_org_data` or `read:org_audit` key created for all of a parent organization's
    /// linked organizations: a child organization of that parent to read instead of the organization
    /// the key was created in, given as the organization's UUID or its `org_`-prefixed ID. A value that
    /// is neither returns a 400; an organization that is not a child of the key's parent, or where the
    /// Connectors API is not available, returns a 404\. Any other key may pass only its own organization's
    /// ID here; another organization returns a 404\. A key with no organization of its own must always
    /// pass `organization_id`.
    ///
    /// Sent as the `organization_id` query parameter.
    pub organization_id: Option<String>,
    /// Opaque cursor from a previous response's `next_page`.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-connectors-2026-09-16`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl ConnectorRequestBlockListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Page size; default 20, max 1000\.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// For a `read:compliance_org_data` or `read:org_audit` key created for all of a parent organization's
    /// linked organizations: a child organization of that parent to read instead of the organization
    /// the key was created in, given as the organization's UUID or its `org_`-prefixed ID. A value that
    /// is neither returns a 400; an organization that is not a child of the key's parent, or where the
    /// Connectors API is not available, returns a 404\. Any other key may pass only its own organization's
    /// ID here; another organization returns a 404\. A key with no organization of its own must always
    /// pass `organization_id`.
    #[must_use]
    pub fn organization_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.organization_id = value.into_option();
        self
    }

    /// Opaque cursor from a previous response's `next_page`.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-connectors-2026-09-16`.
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

/// Parameters for [`ConnectorRequestBlocks::delete`](crate::resources::beta::organization::connector_request_blocks::ConnectorRequestBlocks::delete).
///
/// `directory_connector_id` is the only required value, so the method also accepts it alone: `delete("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ConnectorRequestBlockDeleteParams {
    /// ID of the connector's listing in the connector directory (prefixed `mcpd_`), the same ID as `directory_connector.id`
    /// on Connector Requests and Connector Request Blocks.
    pub directory_connector_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-connectors-2026-09-16`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl ConnectorRequestBlockDeleteParams {
    /// Creates the params from the required `directory_connector_id`.
    #[must_use]
    pub fn new(directory_connector_id: impl Into<String>) -> Self {
        Self {
            directory_connector_id: directory_connector_id.into(),
            betas: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-connectors-2026-09-16`.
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

impl IntoParams<ConnectorRequestBlockDeleteParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<ConnectorRequestBlockDeleteParams> {
        ConnectorRequestBlockDeleteParams::new(self)
    }
}

impl IntoParams<ConnectorRequestBlockDeleteParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<ConnectorRequestBlockDeleteParams> {
        ConnectorRequestBlockDeleteParams::new(self)
    }
}

impl IntoParams<ConnectorRequestBlockDeleteParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<ConnectorRequestBlockDeleteParams> {
        ConnectorRequestBlockDeleteParams::new(self)
    }
}

/// Parameters for [`ConnectorRequestBlocks::set`](crate::resources::beta::organization::connector_request_blocks::ConnectorRequestBlocks::set).
///
/// `directory_connector_id` is the only required value, so the method also accepts it alone: `set("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ConnectorRequestBlockSetParams {
    /// ID of the connector's listing in the connector directory (prefixed `mcpd_`), the same ID as `directory_connector.id`
    /// on Connector Requests and Connector Request Blocks.
    pub directory_connector_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-connectors-2026-09-16`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl ConnectorRequestBlockSetParams {
    /// Creates the params from the required `directory_connector_id`.
    #[must_use]
    pub fn new(directory_connector_id: impl Into<String>) -> Self {
        Self {
            directory_connector_id: directory_connector_id.into(),
            betas: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-connectors-2026-09-16`.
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

impl IntoParams<ConnectorRequestBlockSetParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<ConnectorRequestBlockSetParams> {
        ConnectorRequestBlockSetParams::new(self)
    }
}

impl IntoParams<ConnectorRequestBlockSetParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<ConnectorRequestBlockSetParams> {
        ConnectorRequestBlockSetParams::new(self)
    }
}

impl IntoParams<ConnectorRequestBlockSetParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<ConnectorRequestBlockSetParams> {
        ConnectorRequestBlockSetParams::new(self)
    }
}

impl ConnectorRequestBlockRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/connector_request_blocks/{}",
            crate::dispatch::path_segment("directory_connector_id", &self.directory_connector_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.connector_request_blocks.retrieve",
                    "/v1/organizations/connector_request_blocks/{directory_connector_id}",
                )
                .query(&["organization_id"])
                .path_ids(&["anthropic.organization.connector_request_block.id"])
            },
            http::Method::GET,
            path,
        )
        .query("organization_id", &self.organization_id)
        .list_header("anthropic-beta", &self.betas, "ce-connectors-2026-09-16")
        .qualifiers(&[("beta", "true")]))
    }
}

impl ConnectorRequestBlockListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.connector_request_blocks.list",
                    "/v1/organizations/connector_request_blocks",
                )
                .query(&["limit", "organization_id", "page"])
            },
            http::Method::GET,
            "/v1/organizations/connector_request_blocks",
        )
        .query("limit", &self.limit)
        .query("organization_id", &self.organization_id)
        .query("page", &self.page)
        .list_header("anthropic-beta", &self.betas, "ce-connectors-2026-09-16")
        .qualifiers(&[("beta", "true")])
    }
}

impl ConnectorRequestBlockDeleteParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/connector_request_blocks/{}",
            crate::dispatch::path_segment("directory_connector_id", &self.directory_connector_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.connector_request_blocks.delete",
                    "/v1/organizations/connector_request_blocks/{directory_connector_id}",
                )
                .path_ids(&["anthropic.organization.connector_request_block.id"])
            },
            http::Method::DELETE,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "ce-connectors-2026-09-16")
        .qualifiers(&[("beta", "true")]))
    }
}

impl ConnectorRequestBlockSetParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/connector_request_blocks/{}",
            crate::dispatch::path_segment("directory_connector_id", &self.directory_connector_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.connector_request_blocks.set",
                    "/v1/organizations/connector_request_blocks/{directory_connector_id}",
                )
                .path_ids(&["anthropic.organization.connector_request_block.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "ce-connectors-2026-09-16")
        .qualifiers(&[("beta", "true")]))
    }
}

#[doc(no_inline)]
pub use crate::types::beta::BetaBlockNotRecordedErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaBlockNotRemovedErrorDetails;

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use wire_derive::{Object, StringEnum, Union};

use crate::{
    IntoParams, Timestamp,
    dispatch::RequestParts,
    types::{
        UnknownValue, UnknownVariant,
        beta::{
            AnthropicBeta,
            organization::connectors::{
                BetaConnectorApiActor, BetaConnectorUserActor, BetaDirectoryConnector,
            },
        },
    },
    wire::Rest,
};

/// Params and responses of `client.beta().organization().connector_requests().requesters()`.
///
/// - [`list`](crate::resources::beta::organization::connector_requests::requesters::Requesters::list) takes [`RequesterListParams`](crate::types::beta::organization::connector_requests::requesters::RequesterListParams) and returns pages of [`BetaConnectorRequestRequester`](crate::types::beta::organization::connector_requests::requesters::BetaConnectorRequestRequester).
pub mod requesters;

/// The requests the organization's current members made for one directory connector, gathered into one
/// object. It has no ID of its own and is addressed by `directory_connector.id`.
///
/// On the wire: a JSON object with `"type": "connector_request"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "connector_request")]
#[non_exhaustive]
pub struct BetaConnectorRequest {
    /// Whether a Connector Request Block is set on the connector, so that members cannot ask for it.
    pub blocked: bool,
    /// ID of the organization's Connector for this listing (prefixed `mcpsrv_`), however it was added.
    /// null while the organization has none, including after it removed one.
    #[wire(required)]
    pub connector_id: Option<String>,
    /// RFC 3339 datetime string: when the earliest of its current requesters asked.
    pub created_at: Timestamp,
    /// The directory connector the members asked for.
    #[wire(lazy)]
    pub directory_connector: BetaDirectoryConnector,
    /// RFC 3339 datetime string: when a member most recently asked.
    pub latest_requested_at: Timestamp,
    /// Identifies the decision that `status` reports (prefixed `rsln_`); the same on every requester
    /// that decision answered. null while `pending`, or when that decision was made before decisions
    /// had identifiers.
    #[wire(required)]
    pub resolution_id: Option<String>,
    /// RFC 3339 datetime string: when the decision that `status` reports was made; null while `pending`.
    #[wire(required)]
    pub resolved_at: Option<Timestamp>,
    /// Who made the decision that `status` reports: an `api_actor` for an Admin API key, named even
    /// after the key is deleted, or a `user_actor` for an owner in claude.ai. null while `pending`,
    /// when the deciding owner has left the organization or deleted their account, or when Anthropic
    /// enabled the connector.
    #[wire(required, lazy)]
    pub resolved_by: Option<BetaConnectorRequestResolvedBy>,
    /// `pending` while any member is waiting for a decision; otherwise the most recent decision, `approved`
    /// or `denied`, whether made through this API or in claude.ai. It reports the requests, not whether
    /// the connector is enabled now.
    pub status: BetaConnectorRequestStatus,
    pub(crate) rest: Rest,
}

impl BetaConnectorRequest {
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

/// The type of the [`BetaConnectorRequest::resolved_by`] and [`BetaConnectorRequestRequester::resolved_by`] fields.
///
/// [`BetaConnectorRequest::resolved_by`]: field@crate::types::beta::organization::connector_requests::BetaConnectorRequest::resolved_by
/// [`BetaConnectorRequestRequester::resolved_by`]: field@crate::types::beta::organization::connector_requests::requesters::BetaConnectorRequestRequester::resolved_by
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaConnectorRequestResolvedBy {
    /// A member of the organization, by identity only: their user ID, name and email address.
    ///
    /// `"type": "user_actor"`
    #[wire("user_actor")]
    UserActor(BetaConnectorUserActor),
    /// The Admin API key that acted, identified by its ID.
    ///
    /// `"type": "api_actor"`
    #[wire("api_actor")]
    ApiActor(BetaConnectorApiActor),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaConnectorRequestResolvedBy {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::UserActor(_) => "user_actor",
            Self::ApiActor(_) => "api_actor",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaConnectorUserActor> for BetaConnectorRequestResolvedBy {
    #[inline]
    fn from(value: BetaConnectorUserActor) -> Self {
        Self::UserActor(value)
    }
}

impl From<BetaConnectorApiActor> for BetaConnectorRequestResolvedBy {
    #[inline]
    fn from(value: BetaConnectorApiActor) -> Self {
        Self::ApiActor(value)
    }
}

/// The element type of the `status` parameter of [`ConnectorRequestListParams`] and [`RequesterListParams`].
///
/// Also the type of the [`BetaConnectorRequest::status`] and [`BetaConnectorRequestRequester::status`] fields.
///
/// [`ConnectorRequestListParams`]: crate::types::beta::organization::connector_requests::ConnectorRequestListParams
/// [`RequesterListParams`]: crate::types::beta::organization::connector_requests::requesters::RequesterListParams
/// [`BetaConnectorRequest::status`]: field@crate::types::beta::organization::connector_requests::BetaConnectorRequest::status
/// [`BetaConnectorRequestRequester::status`]: field@crate::types::beta::organization::connector_requests::requesters::BetaConnectorRequestRequester::status
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaConnectorRequestStatus {
    /// Wire value: `approved`.
    Approved,
    /// Wire value: `denied`.
    Denied,
    /// Wire value: `pending`.
    Pending,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaConnectorRequestStatus {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Approved => "approved",
            Self::Denied => "denied",
            Self::Pending => "pending",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["approved", "denied", "pending"]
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
            "approved" => Some(Self::Approved),
            "denied" => Some(Self::Denied),
            "pending" => Some(Self::Pending),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaConnectorRequestStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaConnectorRequestStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaConnectorRequestStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaConnectorRequestStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaConnectorRequestStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaConnectorRequestStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Parameters for [`ConnectorRequests::retrieve`](crate::resources::beta::organization::connector_requests::ConnectorRequests::retrieve).
///
/// `directory_connector_id` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ConnectorRequestRetrieveParams {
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

impl ConnectorRequestRetrieveParams {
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

impl IntoParams<ConnectorRequestRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<ConnectorRequestRetrieveParams> {
        ConnectorRequestRetrieveParams::new(self)
    }
}

impl IntoParams<ConnectorRequestRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<ConnectorRequestRetrieveParams> {
        ConnectorRequestRetrieveParams::new(self)
    }
}

impl IntoParams<ConnectorRequestRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<ConnectorRequestRetrieveParams> {
        ConnectorRequestRetrieveParams::new(self)
    }
}

/// Parameters for [`ConnectorRequests::list`](crate::resources::beta::organization::connector_requests::ConnectorRequests::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct ConnectorRequestListParams {
    /// Only the Connector Requests these members asked for (user IDs, prefixed `user_`); at most 100\.
    ///
    /// Sent as the `actor_ids[]` query parameter, once for each item.
    pub actor_ids: Option<Vec<String>>,
    /// Only the Connector Requests for these directory connectors (prefixed `mcpd_`); at most 100\.
    ///
    /// Sent as the `directory_connector_ids[]` query parameter, once for each item.
    pub directory_connector_ids: Option<Vec<String>>,
    /// Page size; default 20, max 100\.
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
    /// Only Connector Requests with these statuses. Omit for all.
    ///
    /// Sent as the `status[]` query parameter, once for each item.
    pub status: Option<Vec<BetaConnectorRequestStatus>>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-connectors-2026-09-16`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl ConnectorRequestListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Only the Connector Requests these members asked for (user IDs, prefixed `user_`); at most 100\.
    #[must_use]
    pub fn actor_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.actor_ids = value.into_option();
        self
    }

    /// Only the Connector Requests for these directory connectors (prefixed `mcpd_`); at most 100\.
    #[must_use]
    pub fn directory_connector_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.directory_connector_ids = value.into_option();
        self
    }

    /// Page size; default 20, max 100\.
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

    /// Only Connector Requests with these statuses. Omit for all.
    #[must_use]
    pub fn status(
        mut self,
        value: impl crate::IntoOption<Vec<BetaConnectorRequestStatus>>,
    ) -> Self {
        self.status = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-connectors-2026-09-16`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`actor_ids`](field@Self::actor_ids).
    #[must_use]
    pub fn add_actor_id(mut self, value: impl Into<String>) -> Self {
        self.actor_ids.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`directory_connector_ids`](field@Self::directory_connector_ids).
    #[must_use]
    pub fn add_directory_connector_id(mut self, value: impl Into<String>) -> Self {
        self.directory_connector_ids
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`status`](field@Self::status).
    #[must_use]
    pub fn add_status(mut self, value: impl Into<BetaConnectorRequestStatus>) -> Self {
        self.status.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// Parameters for [`ConnectorRequests::approve`](crate::resources::beta::organization::connector_requests::ConnectorRequests::approve).
///
/// `directory_connector_id` is the only required value, so the method also accepts it alone: `approve("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ConnectorRequestApproveParams {
    /// ID of the connector's listing in the connector directory (prefixed `mcpd_`), the same ID as `directory_connector.id`
    /// on Connector Requests and Connector Request Blocks.
    pub directory_connector_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-connectors-2026-09-16`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl ConnectorRequestApproveParams {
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

impl IntoParams<ConnectorRequestApproveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<ConnectorRequestApproveParams> {
        ConnectorRequestApproveParams::new(self)
    }
}

impl IntoParams<ConnectorRequestApproveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<ConnectorRequestApproveParams> {
        ConnectorRequestApproveParams::new(self)
    }
}

impl IntoParams<ConnectorRequestApproveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<ConnectorRequestApproveParams> {
        ConnectorRequestApproveParams::new(self)
    }
}

/// Parameters for [`ConnectorRequests::deny`](crate::resources::beta::organization::connector_requests::ConnectorRequests::deny).
///
/// `directory_connector_id` is the only required value, so the method also accepts it alone: `deny("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct ConnectorRequestDenyParams {
    /// ID of the connector's listing in the connector directory (prefixed `mcpd_`), the same ID as `directory_connector.id`
    /// on Connector Requests and Connector Request Blocks.
    #[wire(beside)]
    pub directory_connector_id: String,
    /// Also set a Connector Request Block on the connector, so that members can no longer ask for it.
    /// Defaults to `false`.
    pub block: Option<bool>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-connectors-2026-09-16`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl ConnectorRequestDenyParams {
    /// Creates the params from the required `directory_connector_id`.
    #[must_use]
    pub fn new(directory_connector_id: impl Into<String>) -> Self {
        Self {
            directory_connector_id: directory_connector_id.into(),
            block: None,
            betas: None,
            rest: Rest::NONE,
        }
    }

    /// Also set a Connector Request Block on the connector, so that members can no longer ask for it.
    /// Defaults to `false`.
    #[must_use]
    pub fn block(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.block = value.into_option();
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

impl IntoParams<ConnectorRequestDenyParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<ConnectorRequestDenyParams> {
        ConnectorRequestDenyParams::new(self)
    }
}

impl IntoParams<ConnectorRequestDenyParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<ConnectorRequestDenyParams> {
        ConnectorRequestDenyParams::new(self)
    }
}

impl IntoParams<ConnectorRequestDenyParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<ConnectorRequestDenyParams> {
        ConnectorRequestDenyParams::new(self)
    }
}

impl ConnectorRequestRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/connector_requests/{}",
            crate::dispatch::path_segment("directory_connector_id", &self.directory_connector_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.connector_requests.retrieve",
                    "/v1/organizations/connector_requests/{directory_connector_id}",
                )
                .query(&["organization_id"])
                .path_ids(&["anthropic.organization.connector_request.id"])
            },
            http::Method::GET,
            path,
        )
        .query("organization_id", &self.organization_id)
        .list_header("anthropic-beta", &self.betas, "ce-connectors-2026-09-16")
        .qualifiers(&[("beta", "true")]))
    }
}

impl ConnectorRequestListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.connector_requests.list",
                    "/v1/organizations/connector_requests",
                )
                .query(&[
                    "actor_ids",
                    "directory_connector_ids",
                    "limit",
                    "organization_id",
                    "page",
                    "status",
                ])
            },
            http::Method::GET,
            "/v1/organizations/connector_requests",
        )
        .query("actor_ids", &self.actor_ids)
        .query("directory_connector_ids", &self.directory_connector_ids)
        .query("limit", &self.limit)
        .query("organization_id", &self.organization_id)
        .query("page", &self.page)
        .query("status", &self.status)
        .list_header("anthropic-beta", &self.betas, "ce-connectors-2026-09-16")
        .qualifiers(&[("beta", "true")])
    }
}

impl ConnectorRequestApproveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/connector_requests/{}/approve",
            crate::dispatch::path_segment("directory_connector_id", &self.directory_connector_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.connector_requests.approve",
                    "/v1/organizations/connector_requests/{directory_connector_id}/approve",
                )
                .path_ids(&["anthropic.organization.connector_request.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "ce-connectors-2026-09-16")
        .qualifiers(&[("beta", "true")]))
    }
}

impl ConnectorRequestDenyParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/connector_requests/{}/deny",
            crate::dispatch::path_segment("directory_connector_id", &self.directory_connector_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.connector_requests.deny",
                    "/v1/organizations/connector_requests/{directory_connector_id}/deny",
                )
                .path_ids(&["anthropic.organization.connector_request.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "ce-connectors-2026-09-16")
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

#[doc(no_inline)]
pub use crate::types::beta::BetaConnectorRequestApprovedErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaConnectorRequestDeniedErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaTooManyConnectorRequestsErrorDetails;

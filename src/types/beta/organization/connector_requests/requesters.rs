// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use wire_derive::{Object, Union};

use crate::{
    IntoParams, Timestamp,
    dispatch::RequestParts,
    types::{
        UnknownVariant,
        beta::{
            AnthropicBeta,
            organization::{
                connector_requests::{BetaConnectorRequestResolvedBy, BetaConnectorRequestStatus},
                connectors::{BetaConnectorApiActor, BetaConnectorUserActor},
            },
        },
    },
    wire::Rest,
};

/// One member's request for the connector, listed under its Connector Request. A member who asked again
/// after a decision appears once per request. It has no ID.
///
/// On the wire: a JSON object with `"type": "connector_request_requester"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "connector_request_requester")]
#[non_exhaustive]
pub struct BetaConnectorRequestRequester {
    /// The member who asked, as a `user_actor`.
    #[wire(lazy)]
    pub actor: BetaConnectorRequestRequesterActor,
    /// RFC 3339 datetime string: when the member asked.
    pub created_at: Timestamp,
    /// The Connector Request this entry belongs to: the directory connector's ID (prefixed `mcpd_`).
    pub directory_connector_id: String,
    /// Identifies the decision that answered this request (prefixed `rsln_`), as on a Connector Request's
    /// `resolution_id`, and null in the same cases.
    #[wire(required)]
    pub resolution_id: Option<String>,
    /// RFC 3339 datetime string: when this request was decided; null while `pending`.
    #[wire(required)]
    pub resolved_at: Option<Timestamp>,
    /// Who decided this request, as on a Connector Request's `resolved_by`, and null in the same cases.
    #[wire(required, lazy)]
    pub resolved_by: Option<BetaConnectorRequestResolvedBy>,
    /// `pending` until this request is decided, then `approved` or `denied`.
    pub status: BetaConnectorRequestStatus,
    pub(crate) rest: Rest,
}

/// The member who asked, as a `user_actor`.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaConnectorRequestRequesterActor {
    /// A member of the organization, by identity only: their user ID, name and email address.
    ///
    /// `"type": "user_actor"`
    #[doc(alias = "user_actor")]
    #[wire("user_actor")]
    User(BetaConnectorUserActor),
    /// The Admin API key that acted, identified by its ID.
    ///
    /// `"type": "api_actor"`
    #[doc(alias = "api_actor")]
    #[wire("api_actor")]
    Api(BetaConnectorApiActor),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaConnectorRequestRequesterActor {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::User(_) => "user_actor",
            Self::Api(_) => "api_actor",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaConnectorUserActor> for BetaConnectorRequestRequesterActor {
    #[inline]
    fn from(value: BetaConnectorUserActor) -> Self {
        Self::User(value)
    }
}

impl From<BetaConnectorApiActor> for BetaConnectorRequestRequesterActor {
    #[inline]
    fn from(value: BetaConnectorApiActor) -> Self {
        Self::Api(value)
    }
}

/// Parameters for [`Requesters::list`](crate::resources::beta::organization::connector_requests::requesters::Requesters::list).
///
/// `directory_connector_id` is the only required value, so the method also accepts it alone: `list("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RequesterListParams {
    /// ID of the connector's listing in the connector directory (prefixed `mcpd_`), the same ID as `directory_connector.id`
    /// on Connector Requests and Connector Request Blocks.
    pub directory_connector_id: String,
    /// Only these members' requests (user IDs, prefixed `user_`); at most 100\.
    ///
    /// Sent as the `actor_ids[]` query parameter, once for each item.
    pub actor_ids: Option<Vec<String>>,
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
    /// Only the requests these decisions answered (`resolution_id` values, prefixed `rsln_`); at most 100\.
    ///
    /// Sent as the `resolution_ids[]` query parameter, once for each item.
    pub resolution_ids: Option<Vec<String>>,
    /// Only requests with these statuses. Omit for all.
    ///
    /// Sent as the `status[]` query parameter, once for each item.
    pub status: Option<Vec<BetaConnectorRequestStatus>>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-connectors-2026-09-16`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl RequesterListParams {
    /// Creates the params from the required `directory_connector_id`.
    #[must_use]
    pub fn new(directory_connector_id: impl Into<String>) -> Self {
        Self {
            directory_connector_id: directory_connector_id.into(),
            actor_ids: None,
            limit: None,
            organization_id: None,
            page: None,
            resolution_ids: None,
            status: None,
            betas: None,
        }
    }

    /// Only these members' requests (user IDs, prefixed `user_`); at most 100\.
    #[must_use]
    pub fn actor_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.actor_ids = value.into_option();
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

    /// Only the requests these decisions answered (`resolution_id` values, prefixed `rsln_`); at most 100\.
    #[must_use]
    pub fn resolution_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.resolution_ids = value.into_option();
        self
    }

    /// Only requests with these statuses. Omit for all.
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

    /// Appends to [`resolution_ids`](field@Self::resolution_ids).
    #[must_use]
    pub fn add_resolution_id(mut self, value: impl Into<String>) -> Self {
        self.resolution_ids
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

impl IntoParams<RequesterListParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<RequesterListParams> {
        RequesterListParams::new(self)
    }
}

impl IntoParams<RequesterListParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<RequesterListParams> {
        RequesterListParams::new(self)
    }
}

impl IntoParams<RequesterListParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<RequesterListParams> {
        RequesterListParams::new(self)
    }
}

impl RequesterListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/connector_requests/{}/requesters",
            crate::dispatch::path_segment("directory_connector_id", &self.directory_connector_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.connector_requests.requesters.list",
                    "/v1/organizations/connector_requests/{directory_connector_id}/requesters",
                )
                .query(&[
                    "actor_ids",
                    "limit",
                    "organization_id",
                    "page",
                    "resolution_ids",
                    "status",
                ])
                .path_ids(&["anthropic.organization.connector_request.id"])
            },
            http::Method::GET,
            path,
        )
        .query("actor_ids", &self.actor_ids)
        .query("limit", &self.limit)
        .query("organization_id", &self.organization_id)
        .query("page", &self.page)
        .query("resolution_ids", &self.resolution_ids)
        .query("status", &self.status)
        .list_header("anthropic-beta", &self.betas, "ce-connectors-2026-09-16")
        .qualifiers(&[("beta", "true")]))
    }
}

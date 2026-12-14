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

/// One of a tag key's listed values.
///
/// On the wire: a JSON object with `"type": "project_tag_value"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "project_tag_value")]
#[non_exhaustive]
pub struct BetaProjectTagValue {
    /// RFC 3339 datetime at which the value was archived, or `null` while it is active.
    #[wire(required)]
    pub archived_at: Option<Timestamp>,
    /// RFC 3339 datetime at which the tag key first had this value, whether it was added to the list
    /// or set on a project.
    pub created_at: Timestamp,
    /// ID of the tag key the value belongs to (prefixed `tkey_`).
    pub project_tag_key_id: String,
    /// The value's text. Unique within its tag key and matched exactly, including letter case.
    pub value: String,
    pub(crate) rest: Rest,
}

impl BetaProjectTagValue {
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

/// Parameters for [`Values::create`](crate::resources::beta::organization::apps::project_tag_keys::values::Values::create).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct ValueCreateParams {
    /// ID of the tag key (prefixed `tkey_`).
    #[wire(beside)]
    pub project_tag_key_id: String,
    /// The value to add, 1 to 256 characters. A value that's already on the list, compared exactly and
    /// case-sensitively, is returned unchanged. If it's archived, it stays archived, so check `archived_at`
    /// in the response.
    pub value: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-project-tags-2026-10-09`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl ValueCreateParams {
    /// The value to add, 1 to 256 characters. A value that's already on the list, compared exactly and
    /// case-sensitively, is returned unchanged. If it's archived, it stays archived, so check `archived_at`
    /// in the response.
    #[must_use]
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self.rest.reset(Self::SHAPE, "value");
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-project-tags-2026-10-09`.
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

/// A builder for [`ValueCreateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `project_tag_key_id`
/// - `value`
#[must_use]
pub struct ValueCreateParamsBuilder<_S>(ValueCreateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum project_tag_key_id {}

    #[derive(Debug)]
    pub enum value {}

    impl ValueCreateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](ValueCreateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> ValueCreateParamsBuilder<(Unset<project_tag_key_id>, Unset<value>)> {
            let blank = Self {
                project_tag_key_id: Wire::empty(),
                value: Wire::empty(),
                betas: Wire::empty(),
                rest: Rest::NONE,
            };
            ValueCreateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> ValueCreateParamsBuilder<(_S1, _S2)> {
    /// Sets [`project_tag_key_id`](field@ValueCreateParams::project_tag_key_id).
    #[inline]
    pub fn project_tag_key_id(
        mut self,
        value: impl Into<String>,
    ) -> ValueCreateParamsBuilder<(Set, _S2)> {
        self.0.project_tag_key_id = value.into();
        ValueCreateParamsBuilder(self.0, PhantomData)
    }

    /// The value to add, 1 to 256 characters. A value that's already on the list, compared exactly and
    /// case-sensitively, is returned unchanged. If it's archived, it stays archived, so check `archived_at`
    /// in the response.
    #[inline]
    pub fn value(mut self, value: impl Into<String>) -> ValueCreateParamsBuilder<(_S1, Set)> {
        self.0 = self.0.value(value);
        ValueCreateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> ValueCreateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> ValueCreateParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-project-tags-2026-10-09`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@ValueCreateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`ValueCreateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for ValueCreateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for ValueCreateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("ValueCreateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Values::list`](crate::resources::beta::organization::apps::project_tag_keys::values::Values::list).
///
/// `project_tag_key_id` is the only required value, so the method also accepts it alone: `list("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ValueListParams {
    /// ID of the tag key (prefixed `tkey_`).
    pub project_tag_key_id: String,
    /// Whether to include archived values. Defaults to `false`.
    ///
    /// Sent as the `include_archived` query parameter.
    pub include_archived: Option<bool>,
    /// Number of items to return per page.
    ///
    /// Defaults to `20`. Ranges from `1` to `100`.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Cursor from the previous response's `next_page`. Send it with the same `include_archived` and
    /// `prefix` as that request. Otherwise, the request returns `400`.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Only return values that begin with this text, ignoring letter case. Must be 1 to 256 characters.
    ///
    /// Sent as the `prefix` query parameter.
    pub prefix: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-project-tags-2026-10-09`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl ValueListParams {
    /// Creates the params from the required `project_tag_key_id`.
    #[must_use]
    pub fn new(project_tag_key_id: impl Into<String>) -> Self {
        Self {
            project_tag_key_id: project_tag_key_id.into(),
            include_archived: None,
            limit: None,
            page: None,
            prefix: None,
            betas: None,
        }
    }

    /// Whether to include archived values. Defaults to `false`.
    #[must_use]
    pub fn include_archived(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.include_archived = value.into_option();
        self
    }

    /// Number of items to return per page.
    ///
    /// See the [`limit`](field@Self::limit) field for details.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Cursor from the previous response's `next_page`. Send it with the same `include_archived` and
    /// `prefix` as that request. Otherwise, the request returns `400`.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Only return values that begin with this text, ignoring letter case. Must be 1 to 256 characters.
    #[must_use]
    pub fn prefix(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.prefix = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-project-tags-2026-10-09`.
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

impl IntoParams<ValueListParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<ValueListParams> {
        ValueListParams::new(self)
    }
}

impl IntoParams<ValueListParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<ValueListParams> {
        ValueListParams::new(self)
    }
}

impl IntoParams<ValueListParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<ValueListParams> {
        ValueListParams::new(self)
    }
}

impl ValueCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/apps/project_tag_keys/{}/values",
            crate::dispatch::path_segment("project_tag_key_id", &self.project_tag_key_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.apps.project_tag_keys.values.create",
                    "/v1/organizations/apps/project_tag_keys/{project_tag_key_id}/values",
                )
                .path_ids(&["anthropic.organization.app.project_tag_key.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "ce-project-tags-2026-10-09")
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl ValueListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/apps/project_tag_keys/{}/values",
            crate::dispatch::path_segment("project_tag_key_id", &self.project_tag_key_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.apps.project_tag_keys.values.list",
                    "/v1/organizations/apps/project_tag_keys/{project_tag_key_id}/values",
                )
                .query(&["include_archived", "limit", "page", "prefix"])
                .path_ids(&["anthropic.organization.app.project_tag_key.id"])
            },
            http::Method::GET,
            path,
        )
        .query("include_archived", &self.include_archived)
        .query("limit", &self.limit)
        .query("page", &self.page)
        .query("prefix", &self.prefix)
        .list_header("anthropic-beta", &self.betas, "ce-project-tags-2026-10-09")
        .qualifiers(&[("beta", "true")]))
    }
}

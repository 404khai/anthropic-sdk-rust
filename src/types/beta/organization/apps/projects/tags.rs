// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, collections::BTreeMap, marker::PhantomData};

use serde_json::Value;
use wire_derive::Object;

use crate::{
    IntoParams,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::beta::AnthropicBeta,
    wire::{Rest, Wire},
};

/// A project's tags.
///
/// On the wire: a JSON object with `"type": "project_tags"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "project_tags")]
#[non_exhaustive]
pub struct BetaProjectTags {
    /// The project's ID. Treat it as an opaque string.
    pub claude_project_id: String,
    /// The project's tags. Each name is a tag key's `key`, and each value is the project's value for
    /// that key. Archived keys are included. A key with no value is absent, and the object is empty
    /// when the project has no tags.
    pub tags: BTreeMap<String, String>,
    pub(crate) rest: Rest,
}

impl BetaProjectTags {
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

/// Parameters for [`Tags::retrieve`](crate::resources::beta::organization::apps::projects::tags::Tags::retrieve).
///
/// `claude_project_id` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TagRetrieveParams {
    /// ID of the project. Treat it as an opaque string. These endpoints don't list projects. To get the
    /// ID, see [Find a project's ID](https://platform.claude.com/docs/en/manage-claude/project-tags#find-a-projects-id).
    pub claude_project_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-project-tags-2026-10-09`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl TagRetrieveParams {
    /// Creates the params from the required `claude_project_id`.
    #[must_use]
    pub fn new(claude_project_id: impl Into<String>) -> Self {
        Self {
            claude_project_id: claude_project_id.into(),
            betas: None,
        }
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

impl IntoParams<TagRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<TagRetrieveParams> {
        TagRetrieveParams::new(self)
    }
}

impl IntoParams<TagRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<TagRetrieveParams> {
        TagRetrieveParams::new(self)
    }
}

impl IntoParams<TagRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<TagRetrieveParams> {
        TagRetrieveParams::new(self)
    }
}

/// Parameters for [`Tags::update`](crate::resources::beta::organization::apps::projects::tags::Tags::update).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct TagUpdateParams {
    /// ID of the project. Treat it as an opaque string. These endpoints don't list projects. To get the
    /// ID, see [Find a project's ID](https://platform.claude.com/docs/en/manage-claude/project-tags#find-a-projects-id).
    #[wire(beside)]
    pub claude_project_id: String,
    /// Changes to merge into the project's tags, at most 64 tag keys. Each name must match a tag key's
    /// `key` exactly, including letter case. A string of 1 to 256 characters sets or replaces the tag
    /// key's value, and `null` removes it. Tag keys that you don't name keep their values, and `{}` changes nothing.
    pub tags: BTreeMap<String, Option<String>>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-project-tags-2026-10-09`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl TagUpdateParams {
    /// Changes to merge into the project's tags, at most 64 tag keys. Each name must match a tag key's
    /// `key` exactly, including letter case. A string of 1 to 256 characters sets or replaces the tag
    /// key's value, and `null` removes it. Tag keys that you don't name keep their values, and `{}` changes nothing.
    #[must_use]
    pub fn tags(
        mut self,
        value: impl IntoIterator<Item = (impl Into<String>, impl crate::types::TextOrNull)>,
    ) -> Self {
        self.tags = value
            .into_iter()
            .map(|(key, value)| (key.into(), value.into_option()))
            .collect();
        self.rest.reset(Self::SHAPE, "tags");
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

/// A builder for [`TagUpdateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `claude_project_id`
/// - `tags`
#[must_use]
pub struct TagUpdateParamsBuilder<_S>(TagUpdateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum claude_project_id {}

    #[derive(Debug)]
    pub enum tags {}

    impl TagUpdateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](TagUpdateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> TagUpdateParamsBuilder<(Unset<claude_project_id>, Unset<tags>)> {
            let blank = Self {
                claude_project_id: Wire::empty(),
                tags: Wire::empty(),
                betas: Wire::empty(),
                rest: Rest::NONE,
            };
            TagUpdateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> TagUpdateParamsBuilder<(_S1, _S2)> {
    /// Sets [`claude_project_id`](field@TagUpdateParams::claude_project_id).
    #[inline]
    pub fn claude_project_id(
        mut self,
        value: impl Into<String>,
    ) -> TagUpdateParamsBuilder<(Set, _S2)> {
        self.0.claude_project_id = value.into();
        TagUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Changes to merge into the project's tags, at most 64 tag keys. Each name must match a tag key's
    /// `key` exactly, including letter case. A string of 1 to 256 characters sets or replaces the tag
    /// key's value, and `null` removes it. Tag keys that you don't name keep their values, and `{}` changes nothing.
    #[inline]
    pub fn tags(
        mut self,
        value: impl IntoIterator<Item = (impl Into<String>, impl crate::types::TextOrNull)>,
    ) -> TagUpdateParamsBuilder<(_S1, Set)> {
        self.0 = self.0.tags(value);
        TagUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> TagUpdateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> TagUpdateParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-project-tags-2026-10-09`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@TagUpdateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`TagUpdateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for TagUpdateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for TagUpdateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("TagUpdateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl TagRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/apps/projects/{}/tags",
            crate::dispatch::path_segment("claude_project_id", &self.claude_project_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.apps.projects.tags.retrieve",
                    "/v1/organizations/apps/projects/{claude_project_id}/tags",
                )
                .path_ids(&["anthropic.organization.app.project.id"])
            },
            http::Method::GET,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "ce-project-tags-2026-10-09")
        .qualifiers(&[("beta", "true")]))
    }
}

impl TagUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/apps/projects/{}/tags",
            crate::dispatch::path_segment("claude_project_id", &self.claude_project_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.apps.projects.tags.update",
                    "/v1/organizations/apps/projects/{claude_project_id}/tags",
                )
                .path_ids(&["anthropic.organization.app.project.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "ce-project-tags-2026-10-09")
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

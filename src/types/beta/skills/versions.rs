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

/// Returned by [`Versions::delete`].
///
/// On the wire: a JSON object with `"type": "skill_version_deleted"`.
///
/// [`Versions::delete`]: crate::resources::beta::skills::versions::Versions::delete
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "skill_version_deleted")]
#[non_exhaustive]
pub struct BetaDeletedSkillVersion {
    /// Unique identifier for this Skill Version. The id addresses the version in paths and pins it in references.
    #[deprecated(note = "Use `skill_version_id` instead; `id` always has the same value.")]
    pub id: String,
    /// ID of the deleted Skill Version.
    pub skill_version_id: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaDeletedSkillVersion {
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

/// Returned by [`Versions::create`] and [`Versions::retrieve`].
///
/// Also the item type of pages returned by [`Versions::list`].
///
/// On the wire: a JSON object with `"type": "skill_version"`.
///
/// [`Versions::create`]: crate::resources::beta::skills::versions::Versions::create
/// [`Versions::retrieve`]: crate::resources::beta::skills::versions::Versions::retrieve
/// [`Versions::list`]: crate::resources::beta::skills::versions::Versions::list
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "skill_version")]
#[non_exhaustive]
pub struct BetaSkillVersion {
    /// Unique identifier for this Skill Version. The id addresses the version in paths and pins it in references.
    pub id: String,
    /// ISO 8601 timestamp of when the skill was created.
    pub created_at: Timestamp,
    /// Description of the skill version.
    ///
    /// This is extracted from the SKILL.md file in the skill upload.
    pub description: String,
    /// The Skill's immutable kebab-case slug, set at creation from the first upload's SKILL.md frontmatter
    /// `name` (or its enclosing directory). Every later upload must resolve to the same value. Also the
    /// top-level directory of the Skill's mounted files and the base name of a downloaded archive.
    pub name: String,
    /// Unique identifier for the skill.
    ///
    /// The format and length of IDs may change over time.
    pub skill_id: String,
    pub(crate) rest: Rest,
}

impl BetaSkillVersion {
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

/// Parameters for [`Versions::create`](crate::resources::beta::skills::versions::Versions::create).
///
/// Contains an [`Upload`](crate::Upload), which may own a stream, so this struct implements neither `Clone`
/// nor `PartialEq`. Build a new value for each call.
#[derive(Object)]
#[wire(upload)]
#[non_exhaustive]
pub struct VersionCreateParams {
    /// Unique identifier for the skill.
    ///
    /// The format and length of IDs may change over time.
    #[wire(beside)]
    pub skill_id: String,
    /// Files to upload for the skill.
    ///
    /// All files must be in the same top-level directory and must include a SKILL.md file at the root
    /// of that directory.
    #[wire(beside)]
    pub files: Vec<crate::Upload>,
    /// Optional header to specify the beta version(s) you want to use.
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

impl VersionCreateParams {
    /// Optional header to specify the beta version(s) you want to use.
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

    /// Appends to [`files`](field@Self::files).
    #[must_use]
    pub fn add_file(mut self, value: impl Into<crate::Upload>) -> Self {
        self.files.push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }

    /// Builds the `multipart/form-data` body: the fields as text
    /// parts, then each upload as a file part.
    #[inline]
    pub(crate) fn into_form(self) -> crate::multipart::Form {
        let mut form = crate::multipart::Form::new();
        form.fields(crate::wire::view_of(&self));
        form.files("files", self.files);
        form
    }
}

/// A builder for [`VersionCreateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `skill_id`
/// - `files`
#[must_use]
pub struct VersionCreateParamsBuilder<_S>(VersionCreateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum skill_id {}

    #[derive(Debug)]
    pub enum files {}

    impl VersionCreateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](VersionCreateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> VersionCreateParamsBuilder<(Unset<skill_id>, Unset<files>)> {
            let blank = Self {
                skill_id: Wire::empty(),
                files: Vec::new(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
                rest: Rest::NONE,
            };
            VersionCreateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> VersionCreateParamsBuilder<(_S1, _S2)> {
    /// Sets [`skill_id`](field@VersionCreateParams::skill_id).
    #[inline]
    pub fn skill_id(mut self, value: impl Into<String>) -> VersionCreateParamsBuilder<(Set, _S2)> {
        self.0.skill_id = value.into();
        VersionCreateParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`files`](field@VersionCreateParams::files).
    #[inline]
    pub fn files(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::Upload>>,
    ) -> VersionCreateParamsBuilder<(_S1, Set)> {
        self.0.files = value.into_iter().map(Into::into).collect();
        VersionCreateParamsBuilder(self.0, PhantomData)
    }

    /// Appends to [`files`](field@VersionCreateParams::files).
    #[inline]
    pub fn add_file(
        mut self,
        value: impl Into<crate::Upload>,
    ) -> VersionCreateParamsBuilder<(_S1, Set)> {
        self.0 = self.0.add_file(value);
        VersionCreateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> VersionCreateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> VersionCreateParamsBuilder<_S> {
    /// Optional header to specify the beta version(s) you want to use.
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

    /// Appends to [`betas`](field@VersionCreateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`VersionCreateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::fmt::Debug for VersionCreateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("VersionCreateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Versions::retrieve`](crate::resources::beta::skills::versions::Versions::retrieve).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct VersionRetrieveParams {
    /// Unique identifier for the skill.
    ///
    /// The format and length of IDs may change over time.
    pub skill_id: String,
    /// Identifies the skill version: a version ID, or the literal `latest` for the skill's most recent version.
    ///
    /// Requests carrying the `skills-2025-10-02` beta header address versions by their Unix epoch timestamp
    /// instead (e.g., "1759178010641129").
    pub version: String,
    /// Optional header to specify the beta version(s) you want to use.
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

impl VersionRetrieveParams {
    /// Optional header to specify the beta version(s) you want to use.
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

/// A builder for [`VersionRetrieveParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `skill_id`
/// - `version`
#[must_use]
pub struct VersionRetrieveParamsBuilder<_S>(VersionRetrieveParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum skill_id {}

    #[derive(Debug)]
    pub enum version {}

    impl VersionRetrieveParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](VersionRetrieveParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> VersionRetrieveParamsBuilder<(Unset<skill_id>, Unset<version>)> {
            let blank = Self {
                skill_id: Wire::empty(),
                version: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
            };
            VersionRetrieveParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> VersionRetrieveParamsBuilder<(_S1, _S2)> {
    /// Sets [`skill_id`](field@VersionRetrieveParams::skill_id).
    #[inline]
    pub fn skill_id(
        mut self,
        value: impl Into<String>,
    ) -> VersionRetrieveParamsBuilder<(Set, _S2)> {
        self.0.skill_id = value.into();
        VersionRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`version`](field@VersionRetrieveParams::version).
    #[inline]
    pub fn version(mut self, value: impl Into<String>) -> VersionRetrieveParamsBuilder<(_S1, Set)> {
        self.0.version = value.into();
        VersionRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> VersionRetrieveParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> VersionRetrieveParamsBuilder<_S> {
    /// Optional header to specify the beta version(s) you want to use.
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

    /// Appends to [`betas`](field@VersionRetrieveParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for VersionRetrieveParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for VersionRetrieveParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("VersionRetrieveParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Versions::list`](crate::resources::beta::skills::versions::Versions::list).
///
/// `skill_id` is the only required value, so the method also accepts it alone: `list("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct VersionListParams {
    /// Unique identifier for the skill.
    ///
    /// The format and length of IDs may change over time.
    pub skill_id: String,
    /// Number of results to return per page.
    ///
    /// Ranges from `1` to `1000`. Defaults to `20`.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Optionally set to the `next_page` token from the previous response.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Optional header to specify the beta version(s) you want to use.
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

impl VersionListParams {
    /// Creates the params from the required `skill_id`.
    #[must_use]
    pub fn new(skill_id: impl Into<String>) -> Self {
        Self {
            skill_id: skill_id.into(),
            limit: None,
            page: None,
            betas: None,
            workspace_id: None,
        }
    }

    /// Number of results to return per page.
    ///
    /// See the [`limit`](field@Self::limit) field for details.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Optionally set to the `next_page` token from the previous response.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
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

impl IntoParams<VersionListParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<VersionListParams> {
        VersionListParams::new(self)
    }
}

impl IntoParams<VersionListParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<VersionListParams> {
        VersionListParams::new(self)
    }
}

impl IntoParams<VersionListParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<VersionListParams> {
        VersionListParams::new(self)
    }
}

/// Parameters for [`Versions::delete`](crate::resources::beta::skills::versions::Versions::delete).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct VersionDeleteParams {
    /// Unique identifier for the skill.
    ///
    /// The format and length of IDs may change over time.
    pub skill_id: String,
    /// Identifies the skill version by its version ID.
    ///
    /// Requests carrying the `skills-2025-10-02` beta header address versions by their Unix epoch timestamp
    /// instead (e.g., "1759178010641129").
    pub version: String,
    /// Optional header to specify the beta version(s) you want to use.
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

impl VersionDeleteParams {
    /// Optional header to specify the beta version(s) you want to use.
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

/// A builder for [`VersionDeleteParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `skill_id`
/// - `version`
#[must_use]
pub struct VersionDeleteParamsBuilder<_S>(VersionDeleteParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum skill_id {}

    #[derive(Debug)]
    pub enum version {}

    impl VersionDeleteParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](VersionDeleteParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> VersionDeleteParamsBuilder<(Unset<skill_id>, Unset<version>)> {
            let blank = Self {
                skill_id: Wire::empty(),
                version: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
            };
            VersionDeleteParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> VersionDeleteParamsBuilder<(_S1, _S2)> {
    /// Sets [`skill_id`](field@VersionDeleteParams::skill_id).
    #[inline]
    pub fn skill_id(mut self, value: impl Into<String>) -> VersionDeleteParamsBuilder<(Set, _S2)> {
        self.0.skill_id = value.into();
        VersionDeleteParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`version`](field@VersionDeleteParams::version).
    #[inline]
    pub fn version(mut self, value: impl Into<String>) -> VersionDeleteParamsBuilder<(_S1, Set)> {
        self.0.version = value.into();
        VersionDeleteParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> VersionDeleteParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> VersionDeleteParamsBuilder<_S> {
    /// Optional header to specify the beta version(s) you want to use.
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

    /// Appends to [`betas`](field@VersionDeleteParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for VersionDeleteParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for VersionDeleteParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("VersionDeleteParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Versions::download`](crate::resources::beta::skills::versions::Versions::download).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct VersionDownloadParams {
    /// Unique identifier for the skill.
    ///
    /// The format and length of IDs may change over time.
    pub skill_id: String,
    /// Identifies the skill version by its version ID.
    ///
    /// Requests carrying the `skills-2025-10-02` beta header address versions by their Unix epoch timestamp
    /// instead (e.g., "1759178010641129").
    pub version: String,
    /// Optional header to specify the beta version(s) you want to use.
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

impl VersionDownloadParams {
    /// Optional header to specify the beta version(s) you want to use.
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

/// A builder for [`VersionDownloadParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `skill_id`
/// - `version`
#[must_use]
pub struct VersionDownloadParamsBuilder<_S>(VersionDownloadParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum skill_id {}

    #[derive(Debug)]
    pub enum version {}

    impl VersionDownloadParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](VersionDownloadParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> VersionDownloadParamsBuilder<(Unset<skill_id>, Unset<version>)> {
            let blank = Self {
                skill_id: Wire::empty(),
                version: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
            };
            VersionDownloadParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> VersionDownloadParamsBuilder<(_S1, _S2)> {
    /// Sets [`skill_id`](field@VersionDownloadParams::skill_id).
    #[inline]
    pub fn skill_id(
        mut self,
        value: impl Into<String>,
    ) -> VersionDownloadParamsBuilder<(Set, _S2)> {
        self.0.skill_id = value.into();
        VersionDownloadParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`version`](field@VersionDownloadParams::version).
    #[inline]
    pub fn version(mut self, value: impl Into<String>) -> VersionDownloadParamsBuilder<(_S1, Set)> {
        self.0.version = value.into();
        VersionDownloadParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> VersionDownloadParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> VersionDownloadParamsBuilder<_S> {
    /// Optional header to specify the beta version(s) you want to use.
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

    /// Appends to [`betas`](field@VersionDownloadParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for VersionDownloadParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for VersionDownloadParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("VersionDownloadParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl VersionCreateParams {
    #[inline]
    pub(crate) fn into_request(self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/skills/{}/versions",
            crate::dispatch::path_segment("skill_id", &self.skill_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.skills.versions.create",
                    "/v1/skills/{skill_id}/versions",
                )
                .path_ids(&["anthropic.skill.id"])
                .created_id("anthropic.skill.version.id", "id")
            },
            http::Method::POST,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
        .non_idempotent()
        .form(self.into_form()))
    }
}

impl VersionRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/skills/{}/versions/{}",
            crate::dispatch::path_segment("skill_id", &self.skill_id)?,
            crate::dispatch::path_segment("version", &self.version)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.skills.versions.retrieve",
                    "/v1/skills/{skill_id}/versions/{version}",
                )
                .path_ids(&["anthropic.skill.id", "anthropic.skill.version.id"])
            },
            http::Method::GET,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl VersionListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/skills/{}/versions",
            crate::dispatch::path_segment("skill_id", &self.skill_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.skills.versions.list",
                    "/v1/skills/{skill_id}/versions",
                )
                .query(&["limit", "page"])
                .path_ids(&["anthropic.skill.id"])
            },
            http::Method::GET,
            path,
        )
        .query("limit", &self.limit)
        .query("page", &self.page)
        .header("anthropic-beta", &self.betas)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl VersionDeleteParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/skills/{}/versions/{}",
            crate::dispatch::path_segment("skill_id", &self.skill_id)?,
            crate::dispatch::path_segment("version", &self.version)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.skills.versions.delete",
                    "/v1/skills/{skill_id}/versions/{version}",
                )
                .path_ids(&["anthropic.skill.id", "anthropic.skill.version.id"])
            },
            http::Method::DELETE,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl VersionDownloadParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/skills/{}/versions/{}/content",
            crate::dispatch::path_segment("skill_id", &self.skill_id)?,
            crate::dispatch::path_segment("version", &self.version)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.skills.versions.download",
                    "/v1/skills/{skill_id}/versions/{version}/content",
                )
                .path_ids(&["anthropic.skill.id", "anthropic.skill.version.id"])
            },
            http::Method::GET,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

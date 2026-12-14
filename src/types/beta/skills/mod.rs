// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use wire_derive::{Object, StringEnum};

use crate::{
    IntoParams, Timestamp,
    dispatch::RequestParts,
    types::{UnknownValue, beta::AnthropicBeta},
    wire::Rest,
};

/// Params and responses of `client.beta().skills().versions()`.
///
/// - [`create`](crate::resources::beta::skills::versions::Versions::create) takes [`VersionCreateParams`](crate::types::beta::skills::versions::VersionCreateParams) and returns [`BetaSkillVersion`](crate::types::beta::skills::versions::BetaSkillVersion).
/// - [`retrieve`](crate::resources::beta::skills::versions::Versions::retrieve) takes [`VersionRetrieveParams`](crate::types::beta::skills::versions::VersionRetrieveParams) and returns [`BetaSkillVersion`](crate::types::beta::skills::versions::BetaSkillVersion).
/// - [`list`](crate::resources::beta::skills::versions::Versions::list) takes [`VersionListParams`](crate::types::beta::skills::versions::VersionListParams) and returns pages of [`BetaSkillVersion`](crate::types::beta::skills::versions::BetaSkillVersion).
/// - [`delete`](crate::resources::beta::skills::versions::Versions::delete) takes [`VersionDeleteParams`](crate::types::beta::skills::versions::VersionDeleteParams) and returns [`BetaDeletedSkillVersion`](crate::types::beta::skills::versions::BetaDeletedSkillVersion).
/// - [`download`](crate::resources::beta::skills::versions::Versions::download) takes [`VersionDownloadParams`](crate::types::beta::skills::versions::VersionDownloadParams) and returns a [`ByteStream`](crate::streaming::ByteStream).
pub mod versions;

/// Returned by [`Skills::delete`].
///
/// On the wire: a JSON object with `"type": "skill_deleted"`.
///
/// [`Skills::delete`]: crate::resources::beta::skills::Skills::delete
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "skill_deleted")]
#[non_exhaustive]
pub struct BetaDeletedSkill {
    /// Unique identifier for the skill.
    ///
    /// The format and length of IDs may change over time.
    #[deprecated(note = "Use `skill_id` instead; `id` always has the same value.")]
    pub id: String,
    /// ID of the deleted Skill.
    pub skill_id: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaDeletedSkill {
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

/// Returned by [`Skills::create`] and [`Skills::retrieve`].
///
/// Also the item type of pages returned by [`Skills::list`].
///
/// On the wire: a JSON object with `"type": "skill"`.
///
/// [`Skills::create`]: crate::resources::beta::skills::Skills::create
/// [`Skills::retrieve`]: crate::resources::beta::skills::Skills::retrieve
/// [`Skills::list`]: crate::resources::beta::skills::Skills::list
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "skill")]
#[non_exhaustive]
pub struct BetaSkill {
    /// Unique identifier for the skill.
    ///
    /// The format and length of IDs may change over time.
    pub id: String,
    /// ISO 8601 timestamp of when the skill was created.
    pub created_at: Timestamp,
    /// Human-readable, single-line label for the Skill. Maximum 255 characters. Always set: derived
    /// from the SKILL.md frontmatter `name` when omitted at creation. Not unique.
    pub display_name: String,
    /// ID of the newest Skill Version — what `latest` references resolve to. Always set: a Skill holds
    /// at least one version.
    pub latest_version_id: String,
    /// Where the Skill comes from.
    ///
    /// Possible values:
    /// * `"custom"`: authored by the platform user; private to their workspace
    /// * `"anthropic"`: published by Anthropic; shared and read-only
    /// * `"anthropic_example"`: Anthropic-published sample Skill
    /// * `"plugin"`: resolved from an installed plugin
    #[wire(lazy)]
    pub source: BetaSkillSource,
    /// ISO 8601 timestamp of when the skill was last updated.
    pub updated_at: Timestamp,
    pub(crate) rest: Rest,
}

impl BetaSkill {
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

/// The type of the [`BetaSkill::source`] field.
///
/// [`BetaSkill::source`]: field@crate::types::beta::skills::BetaSkill::source
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaSkillSource {
    /// Where the Skill comes from.
    ///
    /// Possible values:
    /// * `"custom"`: authored by the platform user; private to their workspace
    /// * `"anthropic"`: published by Anthropic; shared and read-only
    /// * `"anthropic_example"`: Anthropic-published sample Skill
    /// * `"plugin"`: resolved from an installed plugin
    #[wire(rename = "type")]
    pub source_type: BetaSkillSourceType,
    pub(crate) rest: Rest,
}

/// Where the Skill comes from.
///
/// Possible values:
/// * `"custom"`: authored by the platform user; private to their workspace
/// * `"anthropic"`: published by Anthropic; shared and read-only
/// * `"anthropic_example"`: Anthropic-published sample Skill
/// * `"plugin"`: resolved from an installed plugin
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaSkillSourceType {
    /// Authored by the platform user; private to their workspace.
    ///
    /// Wire value: `custom`.
    Custom,
    /// Published by Anthropic; shared and read-only.
    ///
    /// Wire value: `anthropic`.
    Anthropic,
    /// Anthropic-published sample Skill.
    ///
    /// Wire value: `anthropic_example`.
    AnthropicExample,
    /// Resolved from an installed plugin.
    ///
    /// Wire value: `plugin`.
    Plugin,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaSkillSourceType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Custom => "custom",
            Self::Anthropic => "anthropic",
            Self::AnthropicExample => "anthropic_example",
            Self::Plugin => "plugin",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["custom", "anthropic", "anthropic_example", "plugin"]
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
            "custom" => Some(Self::Custom),
            "anthropic" => Some(Self::Anthropic),
            "anthropic_example" => Some(Self::AnthropicExample),
            "plugin" => Some(Self::Plugin),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaSkillSourceType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaSkillSourceType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaSkillSourceType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaSkillSourceType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaSkillSourceType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaSkillSourceType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Parameters for [`Skills::create`](crate::resources::beta::skills::Skills::create).
///
/// Contains an [`Upload`](crate::Upload), which may own a stream, so this struct implements neither `Clone`
/// nor `PartialEq`. Build a new value for each call.
///
/// `files` is the only required value, so the method also accepts it alone: `create(files)`. Use this
/// struct to set optional parameters.
#[derive(Object)]
#[wire(upload)]
#[non_exhaustive]
pub struct SkillCreateParams {
    /// Files to upload for the skill.
    ///
    /// All files must be in the same top-level directory and must include a SKILL.md file at the root
    /// of that directory.
    #[wire(beside)]
    pub files: Vec<crate::Upload>,
    /// Human-readable, single-line label for the Skill. Maximum 255 characters. Always set: derived
    /// from the SKILL.md frontmatter `name` when omitted at creation. Not unique.
    #[wire(nullable)]
    pub display_name: Option<String>,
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

impl SkillCreateParams {
    /// Creates the params from the required `files`.
    #[must_use]
    pub fn new(files: impl IntoIterator<Item = impl Into<crate::Upload>>) -> Self {
        Self {
            files: files.into_iter().map(Into::into).collect(),
            display_name: None,
            betas: None,
            workspace_id: None,
            rest: Rest::NONE,
        }
    }

    /// Human-readable, single-line label for the Skill. Maximum 255 characters. Always set: derived
    /// from the SKILL.md frontmatter `name` when omitted at creation. Not unique.
    #[must_use]
    pub fn display_name(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.display_name = value.into_option();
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

impl From<Vec<crate::Upload>> for SkillCreateParams {
    #[inline]
    fn from(files: Vec<crate::Upload>) -> Self {
        Self::new(files)
    }
}

impl<const N: usize> From<[crate::Upload; N]> for SkillCreateParams {
    fn from(files: [crate::Upload; N]) -> Self {
        Self::new(files)
    }
}

impl From<crate::Upload> for SkillCreateParams {
    #[inline]
    fn from(file: crate::Upload) -> Self {
        Self::new([file])
    }
}

/// Parameters for [`Skills::retrieve`](crate::resources::beta::skills::Skills::retrieve).
///
/// `skill_id` is the only required value, so the method also accepts it alone: `retrieve("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SkillRetrieveParams {
    /// Unique identifier for the skill.
    ///
    /// The format and length of IDs may change over time.
    pub skill_id: String,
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

impl SkillRetrieveParams {
    /// Creates the params from the required `skill_id`.
    #[must_use]
    pub fn new(skill_id: impl Into<String>) -> Self {
        Self {
            skill_id: skill_id.into(),
            betas: None,
            workspace_id: None,
        }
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

impl IntoParams<SkillRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<SkillRetrieveParams> {
        SkillRetrieveParams::new(self)
    }
}

impl IntoParams<SkillRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<SkillRetrieveParams> {
        SkillRetrieveParams::new(self)
    }
}

impl IntoParams<SkillRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<SkillRetrieveParams> {
        SkillRetrieveParams::new(self)
    }
}

/// Parameters for [`Skills::list`](crate::resources::beta::skills::Skills::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct SkillListParams {
    /// Number of results to return per page.
    ///
    /// Ranges from `1` to `1000`. Defaults to `20`.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Pagination token for fetching a specific page of results.
    ///
    /// Pass the value from a previous response's `next_page` field to get the next page of results.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Filter skills by source.
    ///
    /// If provided, only skills from the specified source will be returned:
    /// * `"custom"`: only return user-created skills
    /// * `"anthropic"`: only return Anthropic-created skills
    ///
    /// Sent as the `source` query parameter.
    pub source: Option<String>,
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

impl SkillListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of results to return per page.
    ///
    /// See the [`limit`](field@Self::limit) field for details.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Pagination token for fetching a specific page of results.
    ///
    /// See the [`page`](field@Self::page) field for details.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Filter skills by source.
    ///
    /// See the [`source`](field@Self::source) field for details.
    #[must_use]
    pub fn source(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.source = value.into_option();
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

/// Parameters for [`Skills::delete`](crate::resources::beta::skills::Skills::delete).
///
/// `skill_id` is the only required value, so the method also accepts it alone: `delete("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SkillDeleteParams {
    /// Unique identifier for the skill.
    ///
    /// The format and length of IDs may change over time.
    pub skill_id: String,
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

impl SkillDeleteParams {
    /// Creates the params from the required `skill_id`.
    #[must_use]
    pub fn new(skill_id: impl Into<String>) -> Self {
        Self {
            skill_id: skill_id.into(),
            betas: None,
            workspace_id: None,
        }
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

impl IntoParams<SkillDeleteParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<SkillDeleteParams> {
        SkillDeleteParams::new(self)
    }
}

impl IntoParams<SkillDeleteParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<SkillDeleteParams> {
        SkillDeleteParams::new(self)
    }
}

impl IntoParams<SkillDeleteParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<SkillDeleteParams> {
        SkillDeleteParams::new(self)
    }
}

impl SkillCreateParams {
    #[inline]
    pub(crate) fn into_request(self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new("anthropic.skills.create", "/v1/skills")
                    .created_id("anthropic.skill.id", "id")
            },
            http::Method::POST,
            "/v1/skills",
        )
        .header("anthropic-beta", &self.betas)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
        .non_idempotent()
        .form(self.into_form())
    }
}

impl SkillRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/skills/{}",
            crate::dispatch::path_segment("skill_id", &self.skill_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.skills.retrieve",
                    "/v1/skills/{skill_id}",
                )
                .path_ids(&["anthropic.skill.id"])
            },
            http::Method::GET,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl SkillListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new("anthropic.skills.list", "/v1/skills")
                    .query(&["limit", "page", "source"])
            },
            http::Method::GET,
            "/v1/skills",
        )
        .query("limit", &self.limit)
        .query("page", &self.page)
        .query("source", &self.source)
        .header("anthropic-beta", &self.betas)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
    }
}

impl SkillDeleteParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/skills/{}",
            crate::dispatch::path_segment("skill_id", &self.skill_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new("anthropic.skills.delete", "/v1/skills/{skill_id}")
                    .path_ids(&["anthropic.skill.id"])
            },
            http::Method::DELETE,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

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

/// Indicates whether a capability is supported.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaCapabilitySupport {
    /// Whether this capability is supported by the model.
    pub supported: bool,
    pub(crate) rest: Rest,
}

/// Compaction capability details: whether the model accepts the top-level `compaction` request parameter,
/// with one entry per supported `compaction.type` value.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaCompactionCapability {
    /// Whether the summarize compaction type is supported.
    #[wire(lazy)]
    pub summarize: BetaCapabilitySupport,
    /// Whether this capability is supported by the model.
    pub supported: bool,
    pub(crate) rest: Rest,
}

/// Context management capability details.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaContextManagementCapability {
    /// Whether the clear_thinking_20251015 strategy is supported.
    #[wire(required, lazy)]
    pub clear_thinking_20251015: Option<BetaCapabilitySupport>,
    /// Whether the clear_tool_uses_20250919 strategy is supported.
    #[wire(required, lazy)]
    pub clear_tool_uses_20250919: Option<BetaCapabilitySupport>,
    /// Whether the compact_20260112 strategy is supported.
    #[wire(required, lazy)]
    pub compact_20260112: Option<BetaCapabilitySupport>,
    /// Whether this capability is supported by the model.
    pub supported: bool,
    pub(crate) rest: Rest,
}

/// Effort (reasoning_effort) capability details.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaEffortCapability {
    /// Whether the model supports high effort level.
    #[wire(lazy)]
    pub high: BetaCapabilitySupport,
    /// Whether the model supports low effort level.
    #[wire(lazy)]
    pub low: BetaCapabilitySupport,
    /// Whether the model supports max effort level.
    #[wire(lazy)]
    pub max: BetaCapabilitySupport,
    /// Whether the model supports medium effort level.
    #[wire(lazy)]
    pub medium: BetaCapabilitySupport,
    /// Whether this capability is supported by the model.
    pub supported: bool,
    /// Whether the model supports xhigh effort level.
    #[wire(required, lazy)]
    pub xhigh: Option<BetaCapabilitySupport>,
    pub(crate) rest: Rest,
}

/// Model capability information.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaModelCapabilities {
    /// Whether the model accepts async tools: the `wait_20261101` tool, a `tool_result` whose `status`
    /// is `running`, and later results for the same tool call. When `supported` is false, a request that
    /// uses any of them gets a 400 from this model.
    #[wire(lazy)]
    pub async_tools: Option<BetaCapabilitySupport>,
    /// Whether the model supports the Batch API.
    #[wire(lazy)]
    pub batch: BetaCapabilitySupport,
    /// Whether the model supports citation generation.
    #[wire(lazy)]
    pub citations: BetaCapabilitySupport,
    /// Whether code that the model runs in the code execution tool can call the request's other tools,
    /// as in programmatic tool calling and dynamic filtering for web search and web fetch. Support for
    /// the code execution tool itself is in `server_tools.code_execution`.
    #[wire(lazy)]
    pub code_execution: BetaCapabilitySupport,
    /// Server-side compaction support (the top-level `compaction` parameter) and the accepted `compaction.type` values.
    #[wire(required, lazy)]
    pub compaction: Option<BetaCompactionCapability>,
    /// Context management support and available strategies.
    #[wire(lazy)]
    pub context_management: BetaContextManagementCapability,
    /// Effort (reasoning_effort) support and available levels.
    #[wire(lazy)]
    pub effort: BetaEffortCapability,
    /// Whether the model accepts image content blocks.
    #[wire(lazy)]
    pub image_input: BetaCapabilitySupport,
    /// Whether the model accepts PDF content blocks.
    #[wire(lazy)]
    pub pdf_input: BetaCapabilitySupport,
    /// Whether this model supports the web search and code execution server tools. `supported` is true
    /// when the model supports at least one of the tools. A supported tool can still be rejected for
    /// your organization, for example when an admin has turned web search off.
    #[wire(lazy)]
    pub server_tools: Option<BetaServerToolsCapability>,
    /// Whether the model supports structured output / JSON mode / strict tool schemas.
    #[wire(lazy)]
    pub structured_outputs: BetaCapabilitySupport,
    /// Thinking capability and supported type configurations.
    #[wire(lazy)]
    pub thinking: BetaThinkingCapability,
    pub(crate) rest: Rest,
}

/// Returned by [`Models::retrieve`].
///
/// Also the item type of pages returned by [`Models::list`].
///
/// On the wire: a JSON object with `"type": "model"`.
///
/// [`Models::retrieve`]: crate::resources::beta::models::Models::retrieve
/// [`Models::list`]: crate::resources::beta::models::Models::list
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "model")]
#[non_exhaustive]
pub struct BetaModelInfo {
    /// Unique model identifier.
    pub id: String,
    /// Model IDs this model accepts as `fallbacks[i].model` on the Messages API. An empty list means
    /// the `fallbacks` parameter is not supported for this model as primary.
    #[wire(required)]
    pub allowed_fallback_models: Option<Vec<String>>,
    /// Object mapping capability names to their support details. Keys are always present for all known capabilities.
    #[wire(required, lazy)]
    pub capabilities: Option<BetaModelCapabilities>,
    /// RFC 3339 datetime string representing the time at which the model was released. May be set to
    /// an epoch value if the release date is unknown.
    pub created_at: Timestamp,
    /// RFC 3339 datetime string representing the time of the model's most recent deprecation. Populated
    /// for `deprecated` and `retired` models; `null` while the model is `active`.
    #[wire(required)]
    pub deprecated_at: Option<Timestamp>,
    /// A human-readable name for the model.
    pub display_name: String,
    /// The model's current lifecycle stage.
    ///
    /// - `active`: The model is available for use, open to new adopters, and not scheduled for retirement.
    /// - `deprecated`: The model remains callable for organizations with existing access, but is headed for retirement and closed to new adopters.
    /// - `retired`: The model is no longer available for use; inference requests naming it fail. It remains in the catalogue as the historical record of its retirement.
    #[wire(default = "\"active\"")]
    pub lifecycle: BetaModelInfoLifecycle,
    /// The model line this model belongs to, such as `opus` for both Claude Opus 4.5 and Claude Opus
    /// 4.6. More lines may be added. `null` when the model belongs to no line; do not infer a line from
    /// the `id`.
    #[wire(required)]
    pub line: Option<BetaModelLine>,
    /// Maximum input context window size in tokens for this model.
    #[wire(required)]
    pub max_input_tokens: Option<i64>,
    /// Maximum value for the `max_tokens` parameter when using this model.
    #[wire(required)]
    pub max_tokens: Option<i64>,
    /// RFC 3339 datetime string representing the model's currently scheduled retirement date. The schedule
    /// can be revised until retirement occurs; `null` while the model is `active` or while no retirement
    /// is scheduled. A past date on a `deprecated` model means retirement is overdue, not that it has
    /// occurred: `lifecycle` is the retirement signal.
    #[wire(required)]
    pub retires_at: Option<Timestamp>,
    pub(crate) rest: Rest,
}

impl BetaModelInfo {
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

/// The model's current lifecycle stage.
///
/// - `active`: The model is available for use, open to new adopters, and not scheduled for retirement.
/// - `deprecated`: The model remains callable for organizations with existing access, but is headed for retirement and closed to new adopters.
/// - `retired`: The model is no longer available for use; inference requests naming it fail. It remains in the catalogue as the historical record of its retirement.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaModelInfoLifecycle {
    /// The model is available for use, open to new adopters, and not scheduled for retirement.
    ///
    /// Wire value: `active`.
    Active,
    /// The model remains callable for organizations with existing access, but is headed for retirement
    /// and closed to new adopters.
    ///
    /// Wire value: `deprecated`.
    Deprecated,
    /// The model is no longer available for use; inference requests naming it fail. It remains in the
    /// catalogue as the historical record of its retirement.
    ///
    /// Wire value: `retired`.
    Retired,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaModelInfoLifecycle {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Active => "active",
            Self::Deprecated => "deprecated",
            Self::Retired => "retired",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["active", "deprecated", "retired"]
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
            "active" => Some(Self::Active),
            "deprecated" => Some(Self::Deprecated),
            "retired" => Some(Self::Retired),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaModelInfoLifecycle {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaModelInfoLifecycle {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaModelInfoLifecycle {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaModelInfoLifecycle {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaModelInfoLifecycle {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaModelInfoLifecycle {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// A Claude model line, such as `opus` or `sonnet`. More lines may be added as new values.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaModelLine {
    /// Wire value: `haiku`.
    Haiku,
    /// Wire value: `sonnet`.
    Sonnet,
    /// Wire value: `opus`.
    Opus,
    /// Wire value: `fable`.
    Fable,
    /// Wire value: `mythos`.
    Mythos,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaModelLine {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Haiku => "haiku",
            Self::Sonnet => "sonnet",
            Self::Opus => "opus",
            Self::Fable => "fable",
            Self::Mythos => "mythos",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["haiku", "sonnet", "opus", "fable", "mythos"]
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
            "haiku" => Some(Self::Haiku),
            "sonnet" => Some(Self::Sonnet),
            "opus" => Some(Self::Opus),
            "fable" => Some(Self::Fable),
            "mythos" => Some(Self::Mythos),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaModelLine {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaModelLine {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaModelLine {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaModelLine {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaModelLine {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaModelLine {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Web search and code execution tool support, with one entry per tool.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaServerToolsCapability {
    /// Whether the model supports the code execution tool: true when the model supports at least one
    /// version of the tool, not necessarily every version.
    #[wire(lazy)]
    pub code_execution: BetaCapabilitySupport,
    /// Whether this capability is supported by the model.
    pub supported: bool,
    /// Whether the model supports the web search tool: true when the model supports at least one version
    /// of the tool, not necessarily every version.
    #[wire(lazy)]
    pub web_search: BetaCapabilitySupport,
    pub(crate) rest: Rest,
}

/// Thinking capability details.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaThinkingCapability {
    /// Whether this capability is supported by the model.
    pub supported: bool,
    /// Supported thinking type configurations.
    #[wire(lazy)]
    pub types: BetaThinkingTypes,
    pub(crate) rest: Rest,
}

/// Which `thinking.type` values the model accepts on requests. Read each key on its own: for example,
/// `enabled` can be false while `disabled` is true.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaThinkingTypes {
    /// Whether the model accepts thinking with type 'adaptive' (the model decides whether and how much
    /// to think).
    #[wire(lazy)]
    pub adaptive: BetaCapabilitySupport,
    /// Whether the model accepts thinking with type 'between_tools' (thinking turned off, and any short
    /// progress updates the model writes between tool calls come back as thinking blocks). False exactly
    /// when a request that sends it gets a 400 from this model. A request that sends 'between_tools'
    /// can still be rejected for another reason, such as an effort level the model does not allow with
    /// thinking off.
    #[wire(lazy)]
    pub between_tools: Option<BetaCapabilitySupport>,
    /// Whether the model accepts thinking with type 'disabled' (thinking turned off). False exactly when
    /// a request that sends it gets a 400 from this model. True on a model that does not support thinking.
    /// A request that sends 'disabled' can still be rejected for another reason, such as an effort level
    /// the model does not allow with thinking off.
    #[wire(lazy)]
    pub disabled: Option<BetaCapabilitySupport>,
    /// Whether the model accepts thinking with type 'enabled' (extended thinking with a caller-set `budget_tokens`).
    #[wire(lazy)]
    pub enabled: BetaCapabilitySupport,
    pub(crate) rest: Rest,
}

/// Parameters for [`Models::retrieve`](crate::resources::beta::models::Models::retrieve).
///
/// `model_id` is the only required value, so the method also accepts it alone: `retrieve("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ModelRetrieveParams {
    /// Model identifier or alias.
    pub model_id: String,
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

impl ModelRetrieveParams {
    /// Creates the params from the required `model_id`.
    #[must_use]
    pub fn new(model_id: impl Into<String>) -> Self {
        Self {
            model_id: model_id.into(),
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

impl IntoParams<ModelRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<ModelRetrieveParams> {
        ModelRetrieveParams::new(self)
    }
}

impl IntoParams<ModelRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<ModelRetrieveParams> {
        ModelRetrieveParams::new(self)
    }
}

impl IntoParams<ModelRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<ModelRetrieveParams> {
        ModelRetrieveParams::new(self)
    }
}

/// The element type of the `lifecycle` parameter of [`ModelListParams`].
///
/// [`ModelListParams`]: crate::types::beta::models::ModelListParams
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum ModelListLifecycleItem {
    /// Wire value: `active`.
    Active,
    /// Wire value: `deprecated`.
    Deprecated,
    /// Wire value: `retired`.
    Retired,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl ModelListLifecycleItem {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Active => "active",
            Self::Deprecated => "deprecated",
            Self::Retired => "retired",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["active", "deprecated", "retired"]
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
            "active" => Some(Self::Active),
            "deprecated" => Some(Self::Deprecated),
            "retired" => Some(Self::Retired),
            _ => None,
        }
    }
}

impl TryFrom<&str> for ModelListLifecycleItem {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for ModelListLifecycleItem {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for ModelListLifecycleItem {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for ModelListLifecycleItem {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for ModelListLifecycleItem {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for ModelListLifecycleItem {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Parameters for [`Models::list`](crate::resources::beta::models::Models::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct ModelListParams {
    /// ID of the object to use as a cursor for pagination. When provided, returns the page of results
    /// immediately after this object.
    ///
    /// Sent as the `after_id` query parameter.
    pub after_id: Option<String>,
    /// ID of the object to use as a cursor for pagination. When provided, returns the page of results
    /// immediately before this object.
    ///
    /// Sent as the `before_id` query parameter.
    pub before_id: Option<String>,
    /// Filter the list to models in any of the given lifecycle stages (`active`, `deprecated`, or `retired`).
    /// Up to 3 values. When omitted, the list contains the `active` and `deprecated` models; `retired`
    /// models appear only when `retired` is requested explicitly.
    ///
    /// Sent as the `lifecycle[]` query parameter, once for each item.
    pub lifecycle: Option<Vec<ModelListLifecycleItem>>,
    /// Number of items to return per page.
    ///
    /// Defaults to `20`. Ranges from `1` to `1000`.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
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

impl ModelListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// ID of the object to use as a cursor for pagination. When provided, returns the page of results
    /// immediately after this object.
    #[must_use]
    pub fn after_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.after_id = value.into_option();
        self
    }

    /// ID of the object to use as a cursor for pagination. When provided, returns the page of results
    /// immediately before this object.
    #[must_use]
    pub fn before_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.before_id = value.into_option();
        self
    }

    /// Filter the list to models in any of the given lifecycle stages (`active`, `deprecated`, or `retired`).
    /// Up to 3 values. When omitted, the list contains the `active` and `deprecated` models; `retired`
    /// models appear only when `retired` is requested explicitly.
    #[must_use]
    pub fn lifecycle(mut self, value: impl crate::IntoOption<Vec<ModelListLifecycleItem>>) -> Self {
        self.lifecycle = value.into_option();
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

    /// Appends to [`lifecycle`](field@Self::lifecycle).
    #[must_use]
    pub fn add_lifecycle(mut self, value: impl Into<ModelListLifecycleItem>) -> Self {
        self.lifecycle.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl ModelRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/models/{}",
            crate::dispatch::path_segment("model_id", &self.model_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.models.retrieve",
                    "/v1/models/{model_id}",
                )
                .path_ids(&["anthropic.model.id"])
            },
            http::Method::GET,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl ModelListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new("anthropic.models.list", "/v1/models").query(&[
                    "after_id",
                    "before_id",
                    "lifecycle",
                    "limit",
                ])
            },
            http::Method::GET,
            "/v1/models",
        )
        .query("after_id", &self.after_id)
        .query("before_id", &self.before_id)
        .query("lifecycle", &self.lifecycle)
        .query("limit", &self.limit)
        .header("anthropic-beta", &self.betas)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
    }
}

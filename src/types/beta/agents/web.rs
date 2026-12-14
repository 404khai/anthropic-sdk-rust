// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Configuration for the web_fetch tool.
///
/// On the wire: a JSON object with `"type": "web_fetch"` and `"name": "web_fetch"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "web_fetch", constant("name" = "web_fetch"))]
#[non_exhaustive]
pub struct BetaManagedAgentsWebFetchToolConfig {
    /// The `enabled` field.
    pub enabled: bool,
    /// Permission policy for tool execution.
    #[wire(lazy)]
    pub permission_policy: BetaManagedAgentsPermissionPolicy,
    /// Which sources contribute URLs the tool may fetch, always in the object form. Null when not set,
    /// which allows every source.
    #[wire(required, lazy)]
    pub url_sources: Option<BetaManagedAgentsWebFetchUrlSources>,
    /// The `allowed_domains` field.
    pub allowed_domains: Option<Vec<String>>,
    /// The `blocked_domains` field.
    pub blocked_domains: Option<Vec<String>>,
    /// The `max_content_tokens` field.
    pub max_content_tokens: Option<i32>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsWebFetchToolConfig {
    /// Returns the `name` field. It is normally `web_fetch`, but a newer version of the API may send
    /// another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }
}

/// Configuration override for the web_fetch tool.
///
/// On the wire: a JSON object with `"type": "web_fetch"` and `"name": "web_fetch"`.
#[derive(Clone, Object)]
#[wire(request, optional_tag = "web_fetch", constant("name" = "web_fetch"))]
#[non_exhaustive]
pub struct BetaManagedAgentsWebFetchToolConfigParams {
    /// Only fetch URLs whose host is one of these domains or a subdomain of one. Each entry is a plain
    /// hostname like "docs.example.com" (no scheme, port, or path). At most 64 entries; an empty list
    /// is rejected (omit the field instead). Cannot be combined with blocked_domains.
    pub allowed_domains: Option<Vec<String>>,
    /// Never fetch URLs whose host is one of these domains or a subdomain of one. Each entry is a plain
    /// hostname like "ads.example.com" (no scheme, port, or path). At most 64 entries; an empty list
    /// is rejected (omit the field instead). Cannot be combined with allowed_domains.
    pub blocked_domains: Option<Vec<String>>,
    /// Whether this tool is enabled and available to Claude. Overrides the default_config setting.
    pub enabled: Nullable<bool>,
    /// Maximum number of tokens of fetched text content to include in context per call. Does not apply
    /// to binary content such as PDFs.
    pub max_content_tokens: Nullable<i32>,
    /// Permission policy for this tool. Controls whether tool calls are auto-approved or require confirmation.
    pub permission_policy: Nullable<BetaManagedAgentsPermissionPolicy>,
    /// Which sources contribute URLs the tool may fetch. Omit to allow every source.
    pub url_sources: Nullable<BetaManagedAgentsWebFetchUrlSourcesParams>,
    pub(crate) rest: Rest,
}

impl Default for BetaManagedAgentsWebFetchToolConfigParams {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl BetaManagedAgentsWebFetchToolConfigParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self {
            allowed_domains: None,
            blocked_domains: None,
            enabled: Nullable::Unset,
            max_content_tokens: Nullable::Unset,
            permission_policy: Nullable::Unset,
            url_sources: Nullable::Unset,
            rest: Rest::with_constant(Self::SHAPE, "type"),
        }
    }

    /// Only fetch URLs whose host is one of these domains or a subdomain of one. Each entry is a plain
    /// hostname like "docs.example.com" (no scheme, port, or path). At most 64 entries; an empty list
    /// is rejected (omit the field instead). Cannot be combined with blocked_domains.
    #[must_use]
    pub fn allowed_domains(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.allowed_domains = value.into_option();
        self
    }

    /// Never fetch URLs whose host is one of these domains or a subdomain of one. Each entry is a plain
    /// hostname like "ads.example.com" (no scheme, port, or path). At most 64 entries; an empty list
    /// is rejected (omit the field instead). Cannot be combined with allowed_domains.
    #[must_use]
    pub fn blocked_domains(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.blocked_domains = value.into_option();
        self
    }

    /// Whether this tool is enabled and available to Claude. Overrides the default_config setting.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn enabled(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.enabled = value.into();
        self
    }

    /// Maximum number of tokens of fetched text content to include in context per call. Does not apply
    /// to binary content such as PDFs.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn max_content_tokens(mut self, value: impl crate::IntoNullable<i32>) -> Self {
        self.max_content_tokens = value.into();
        self
    }

    /// Permission policy for this tool. Controls whether tool calls are auto-approved or require confirmation.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn permission_policy(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsPermissionPolicy>,
    ) -> Self {
        self.permission_policy = value.into();
        self
    }

    /// Which sources contribute URLs the tool may fetch. Omit to allow every source.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn url_sources(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsWebFetchUrlSourcesParams>,
    ) -> Self {
        self.url_sources = value.into();
        self
    }
}

/// Every URL from this source may be fetched. This is the default.
///
/// On the wire: a JSON object with `"type": "all"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "all")]
#[non_exhaustive]
pub struct BetaManagedAgentsWebFetchUrlSourceAll {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsWebFetchUrlSourceAll {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Every tool's results contribute URLs that may be fetched, except the named tools' results.
///
/// On the wire: a JSON object with `"type": "except"`.
#[derive(Clone, Object)]
#[wire(both, tag = "except")]
#[non_exhaustive]
pub struct BetaManagedAgentsWebFetchUrlSourceExcept {
    /// The tools whose results do not contribute. Between 1 and 128 entries, each with a different name.
    /// An empty list is rejected; use "all" to leave out no tool's results.
    #[wire(lazy)]
    pub tools: Vec<BetaManagedAgentsWebFetchUrlSourceToolReference>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsWebFetchUrlSourceExcept {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        tools: impl IntoIterator<Item = BetaManagedAgentsWebFetchUrlSourceToolReference>,
    ) -> Self {
        Self {
            tools: tools.into_iter().collect(),
            rest: Rest::NONE,
        }
    }

    /// Appends to [`tools`](field@Self::tools).
    #[must_use]
    pub fn add_tool(
        mut self,
        value: impl Into<BetaManagedAgentsWebFetchUrlSourceToolReference>,
    ) -> Self {
        self.tools.push(value.into());
        self
    }
}

/// This source contributes no URLs that may be fetched.
///
/// On the wire: a JSON object with `"type": "none"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "none")]
#[non_exhaustive]
pub struct BetaManagedAgentsWebFetchUrlSourceNone {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsWebFetchUrlSourceNone {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Only the named tools' results contribute URLs that may be fetched.
///
/// On the wire: a JSON object with `"type": "only"`.
#[derive(Clone, Object)]
#[wire(both, tag = "only")]
#[non_exhaustive]
pub struct BetaManagedAgentsWebFetchUrlSourceOnly {
    /// The tools whose results contribute. Between 1 and 128 entries, each with a different name. An
    /// empty list is rejected; use "none" to allow no tool's results.
    #[wire(lazy)]
    pub tools: Vec<BetaManagedAgentsWebFetchUrlSourceToolReference>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsWebFetchUrlSourceOnly {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        tools: impl IntoIterator<Item = BetaManagedAgentsWebFetchUrlSourceToolReference>,
    ) -> Self {
        Self {
            tools: tools.into_iter().collect(),
            rest: Rest::NONE,
        }
    }

    /// Appends to [`tools`](field@Self::tools).
    #[must_use]
    pub fn add_tool(
        mut self,
        value: impl Into<BetaManagedAgentsWebFetchUrlSourceToolReference>,
    ) -> Self {
        self.tools.push(value.into());
        self
    }
}

/// String form of a url_sources value that has no field other than its type: "all" means {"type": "all"}
/// and "none" means {"type": "none"}.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaManagedAgentsWebFetchUrlSourceShorthand {
    /// Wire value: `all`.
    All,
    /// Wire value: `none`.
    None,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaManagedAgentsWebFetchUrlSourceShorthand {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::All => "all",
            Self::None => "none",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["all", "none"]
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
            "all" => Some(Self::All),
            "none" => Some(Self::None),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaManagedAgentsWebFetchUrlSourceShorthand {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaManagedAgentsWebFetchUrlSourceShorthand {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaManagedAgentsWebFetchUrlSourceShorthand {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaManagedAgentsWebFetchUrlSourceShorthand {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaManagedAgentsWebFetchUrlSourceShorthand {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaManagedAgentsWebFetchUrlSourceShorthand {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Which tools' results contribute URLs that may be fetched.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(both, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsWebFetchUrlSourceToolFilter {
    /// Every URL from this source may be fetched. This is the default.
    ///
    /// `"type": "all"`
    #[wire("all")]
    All(BetaManagedAgentsWebFetchUrlSourceAll),
    /// This source contributes no URLs that may be fetched.
    ///
    /// `"type": "none"`
    #[wire("none")]
    None(BetaManagedAgentsWebFetchUrlSourceNone),
    /// Only the named tools' results contribute URLs that may be fetched.
    ///
    /// `"type": "only"`
    #[wire("only")]
    Only(BetaManagedAgentsWebFetchUrlSourceOnly),
    /// Every tool's results contribute URLs that may be fetched, except the named tools' results.
    ///
    /// `"type": "except"`
    #[wire("except")]
    Except(BetaManagedAgentsWebFetchUrlSourceExcept),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsWebFetchUrlSourceToolFilter {
    /// Creates a value whose `type` field is `all`.
    ///
    /// Every URL from this source may be fetched. This is the default.
    #[must_use]
    #[inline]
    pub fn all() -> Self {
        Self::All(BetaManagedAgentsWebFetchUrlSourceAll::new())
    }

    /// Creates a value whose `type` field is `none`.
    ///
    /// This source contributes no URLs that may be fetched.
    #[must_use]
    #[inline]
    pub fn none() -> Self {
        Self::None(BetaManagedAgentsWebFetchUrlSourceNone::new())
    }

    /// Creates a value whose `type` field is `only`.
    ///
    /// Only the named tools' results contribute URLs that may be fetched.
    #[must_use]
    pub fn only(
        tools: impl IntoIterator<Item = BetaManagedAgentsWebFetchUrlSourceToolReference>,
    ) -> Self {
        Self::Only(BetaManagedAgentsWebFetchUrlSourceOnly::new(tools))
    }

    /// Creates a value whose `type` field is `except`.
    ///
    /// Every tool's results contribute URLs that may be fetched, except the named tools' results.
    #[must_use]
    pub fn except(
        tools: impl IntoIterator<Item = BetaManagedAgentsWebFetchUrlSourceToolReference>,
    ) -> Self {
        Self::Except(BetaManagedAgentsWebFetchUrlSourceExcept::new(tools))
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::All(_) => "all",
            Self::None(_) => "none",
            Self::Only(_) => "only",
            Self::Except(_) => "except",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `tools` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// [`field`](method@Self::field) still has the JSON.
    #[must_use]
    #[inline]
    pub fn tools(&self) -> Option<Cow<'_, [BetaManagedAgentsWebFetchUrlSourceToolReference]>> {
        match self {
            Self::Only(value) => Some(Cow::Borrowed(&value.tools)),
            Self::Except(value) => Some(Cow::Borrowed(&value.tools)),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["tools"]).map(Cow::Owned)
            }
            _ => None,
        }
    }
}

impl From<BetaManagedAgentsWebFetchUrlSourceAll> for BetaManagedAgentsWebFetchUrlSourceToolFilter {
    #[inline]
    fn from(value: BetaManagedAgentsWebFetchUrlSourceAll) -> Self {
        Self::All(value)
    }
}

impl From<BetaManagedAgentsWebFetchUrlSourceNone> for BetaManagedAgentsWebFetchUrlSourceToolFilter {
    #[inline]
    fn from(value: BetaManagedAgentsWebFetchUrlSourceNone) -> Self {
        Self::None(value)
    }
}

impl From<BetaManagedAgentsWebFetchUrlSourceOnly> for BetaManagedAgentsWebFetchUrlSourceToolFilter {
    #[inline]
    fn from(value: BetaManagedAgentsWebFetchUrlSourceOnly) -> Self {
        Self::Only(value)
    }
}

impl From<BetaManagedAgentsWebFetchUrlSourceExcept>
    for BetaManagedAgentsWebFetchUrlSourceToolFilter
{
    #[inline]
    fn from(value: BetaManagedAgentsWebFetchUrlSourceExcept) -> Self {
        Self::Except(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsWebFetchUrlSourceToolFilter {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: serde_json::Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

/// Which tools' results contribute URLs that may be fetched. Accepts the string "all" or "none", or
/// an object whose type is "all", "none", "only" or "except". Responses use the object form.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum BetaManagedAgentsWebFetchUrlSourceToolFilterParams {
    /// String form of a url_sources value that has no field other than its type: "all" means {"type":
    /// "all"} and "none" means {"type": "none"}.
    Shorthand(BetaManagedAgentsWebFetchUrlSourceShorthand),
    /// Which tools' results contribute URLs that may be fetched.
    Filter(BetaManagedAgentsWebFetchUrlSourceToolFilter),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsWebFetchUrlSourceToolFilterParams {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }
}

impl From<BetaManagedAgentsWebFetchUrlSourceShorthand>
    for BetaManagedAgentsWebFetchUrlSourceToolFilterParams
{
    #[inline]
    fn from(value: BetaManagedAgentsWebFetchUrlSourceShorthand) -> Self {
        Self::Shorthand(value)
    }
}

impl From<BetaManagedAgentsWebFetchUrlSourceToolFilter>
    for BetaManagedAgentsWebFetchUrlSourceToolFilterParams
{
    #[inline]
    fn from(value: BetaManagedAgentsWebFetchUrlSourceToolFilter) -> Self {
        Self::Filter(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsWebFetchUrlSourceToolFilterParams {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: serde_json::Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

impl<T: Into<BetaManagedAgentsWebFetchUrlSourceToolFilterParams>> From<T>
    for Nullable<BetaManagedAgentsWebFetchUrlSourceToolFilterParams>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Names one tool in an only or except list.
///
/// On the wire: a JSON object with `"type": "tool_reference"`.
#[derive(Clone, Object)]
#[wire(both, tag = "tool_reference")]
#[non_exhaustive]
pub struct BetaManagedAgentsWebFetchUrlSourceToolReference {
    /// Name of the tool. Compared exactly, so upper and lower case letters are different.
    pub name: String,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsWebFetchUrlSourceToolReference {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            rest: Rest::NONE,
        }
    }
}

/// Whether URLs in the text of user messages may be fetched.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(both, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsWebFetchUrlSourceUserInput {
    /// Every URL from this source may be fetched. This is the default.
    ///
    /// `"type": "all"`
    #[wire("all")]
    All(BetaManagedAgentsWebFetchUrlSourceAll),
    /// This source contributes no URLs that may be fetched.
    ///
    /// `"type": "none"`
    #[wire("none")]
    None(BetaManagedAgentsWebFetchUrlSourceNone),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsWebFetchUrlSourceUserInput {
    /// Creates a value whose `type` field is `all`.
    ///
    /// Every URL from this source may be fetched. This is the default.
    #[must_use]
    #[inline]
    pub fn all() -> Self {
        Self::All(BetaManagedAgentsWebFetchUrlSourceAll::new())
    }

    /// Creates a value whose `type` field is `none`.
    ///
    /// This source contributes no URLs that may be fetched.
    #[must_use]
    #[inline]
    pub fn none() -> Self {
        Self::None(BetaManagedAgentsWebFetchUrlSourceNone::new())
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::All(_) => "all",
            Self::None(_) => "none",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsWebFetchUrlSourceAll> for BetaManagedAgentsWebFetchUrlSourceUserInput {
    #[inline]
    fn from(value: BetaManagedAgentsWebFetchUrlSourceAll) -> Self {
        Self::All(value)
    }
}

impl From<BetaManagedAgentsWebFetchUrlSourceNone> for BetaManagedAgentsWebFetchUrlSourceUserInput {
    #[inline]
    fn from(value: BetaManagedAgentsWebFetchUrlSourceNone) -> Self {
        Self::None(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsWebFetchUrlSourceUserInput {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: serde_json::Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

/// Whether URLs in the text of user messages may be fetched. Accepts the string "all" or "none", or
/// the object {"type": "all"} or {"type": "none"}. Responses use the object form.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum BetaManagedAgentsWebFetchUrlSourceUserInputParams {
    /// String form of a url_sources value that has no field other than its type: "all" means {"type":
    /// "all"} and "none" means {"type": "none"}.
    Shorthand(BetaManagedAgentsWebFetchUrlSourceShorthand),
    /// Whether URLs in the text of user messages may be fetched.
    Input(BetaManagedAgentsWebFetchUrlSourceUserInput),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsWebFetchUrlSourceUserInputParams {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }
}

impl From<BetaManagedAgentsWebFetchUrlSourceShorthand>
    for BetaManagedAgentsWebFetchUrlSourceUserInputParams
{
    #[inline]
    fn from(value: BetaManagedAgentsWebFetchUrlSourceShorthand) -> Self {
        Self::Shorthand(value)
    }
}

impl From<BetaManagedAgentsWebFetchUrlSourceUserInput>
    for BetaManagedAgentsWebFetchUrlSourceUserInputParams
{
    #[inline]
    fn from(value: BetaManagedAgentsWebFetchUrlSourceUserInput) -> Self {
        Self::Input(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsWebFetchUrlSourceUserInputParams {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: serde_json::Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

impl<T: Into<BetaManagedAgentsWebFetchUrlSourceUserInputParams>> From<T>
    for Nullable<BetaManagedAgentsWebFetchUrlSourceUserInputParams>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Which sources contribute URLs the web_fetch tool may fetch. A key that is null was not set and allows
/// every URL from that source.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsWebFetchUrlSources {
    /// Which custom tools' results contribute URLs that may be fetched. Null when not set, which allows
    /// every custom tool's results.
    #[wire(required, lazy)]
    pub client_tool_results: Option<BetaManagedAgentsWebFetchUrlSourceToolFilter>,
    /// Which of the web_search and web_fetch tools' results contribute URLs that may be fetched. Null
    /// when not set, which allows both.
    #[wire(required, lazy)]
    pub server_tool_results: Option<BetaManagedAgentsWebFetchUrlSourceToolFilter>,
    /// Whether URLs in the text of user messages may be fetched. Null when not set, which allows them.
    #[wire(required, lazy)]
    pub user_input: Option<BetaManagedAgentsWebFetchUrlSourceUserInput>,
    pub(crate) rest: Rest,
}

/// Which sources contribute URLs the web_fetch tool may fetch. When web_fetch is limited to URLs the
/// conversation has already shown the model (in a user message, a custom tool's result, or an earlier
/// web_search or web_fetch result), each key narrows one of those sources and defaults to "all". Setting
/// all three keys to "none" is rejected.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaManagedAgentsWebFetchUrlSourcesParams {
    /// Which custom tools' results contribute URLs that may be fetched: "all" (the default), "none",
    /// or an only or except list. Each name in a list must be a custom tool in the same tools array.
    pub client_tool_results: Nullable<BetaManagedAgentsWebFetchUrlSourceToolFilterParams>,
    /// Which of the web_search and web_fetch tools' results contribute URLs that may be fetched: "all"
    /// (the default), "none", or an only or except list. Each name in a list must be "web_search" or "web_fetch".
    pub server_tool_results: Nullable<BetaManagedAgentsWebFetchUrlSourceToolFilterParams>,
    /// Whether URLs in the text of user messages may be fetched: "all" (the default) or "none".
    pub user_input: Nullable<BetaManagedAgentsWebFetchUrlSourceUserInputParams>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsWebFetchUrlSourcesParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Which custom tools' results contribute URLs that may be fetched: "all" (the default), "none",
    /// or an only or except list. Each name in a list must be a custom tool in the same tools array.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn client_tool_results(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsWebFetchUrlSourceToolFilterParams>,
    ) -> Self {
        self.client_tool_results = value.into();
        self
    }

    /// Which of the web_search and web_fetch tools' results contribute URLs that may be fetched: "all"
    /// (the default), "none", or an only or except list. Each name in a list must be "web_search" or "web_fetch".
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn server_tool_results(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsWebFetchUrlSourceToolFilterParams>,
    ) -> Self {
        self.server_tool_results = value.into();
        self
    }

    /// Whether URLs in the text of user messages may be fetched: "all" (the default) or "none".
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn user_input(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsWebFetchUrlSourceUserInputParams>,
    ) -> Self {
        self.user_input = value.into();
        self
    }
}

impl<T: Into<BetaManagedAgentsWebFetchUrlSourcesParams>> From<T>
    for Nullable<BetaManagedAgentsWebFetchUrlSourcesParams>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Configuration for the web_search tool.
///
/// On the wire: a JSON object with `"type": "web_search"` and `"name": "web_search"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "web_search", constant("name" = "web_search"))]
#[non_exhaustive]
pub struct BetaManagedAgentsWebSearchToolConfig {
    /// The `enabled` field.
    pub enabled: bool,
    /// Permission policy for tool execution.
    #[wire(lazy)]
    pub permission_policy: BetaManagedAgentsPermissionPolicy,
    /// The `allowed_domains` field.
    pub allowed_domains: Option<Vec<String>>,
    /// The `blocked_domains` field.
    pub blocked_domains: Option<Vec<String>>,
    /// Approximate user location for search result localization.
    #[wire(lazy)]
    pub user_location: Option<BetaManagedAgentsUserLocation>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsWebSearchToolConfig {
    /// Returns the `name` field. It is normally `web_search`, but a newer version of the API may send
    /// another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }
}

/// Configuration override for the web_search tool.
///
/// On the wire: a JSON object with `"type": "web_search"` and `"name": "web_search"`.
#[derive(Clone, Object)]
#[wire(request, optional_tag = "web_search", constant("name" = "web_search"))]
#[non_exhaustive]
pub struct BetaManagedAgentsWebSearchToolConfigParams {
    /// Only return search results whose host is one of these domains or a subdomain of one. Each entry
    /// is a plain hostname like "docs.example.com" (no scheme or port; an optional path suffix is accepted).
    /// At most 64 entries; an empty list is rejected (omit the field instead). Cannot be combined with blocked_domains.
    pub allowed_domains: Option<Vec<String>>,
    /// Never return search results whose host is one of these domains or a subdomain of one. Each entry
    /// is a plain hostname like "ads.example.com" (no scheme or port; an optional path suffix is accepted).
    /// At most 64 entries; an empty list is rejected (omit the field instead). Cannot be combined with allowed_domains.
    pub blocked_domains: Option<Vec<String>>,
    /// Whether this tool is enabled and available to Claude. Overrides the default_config setting.
    pub enabled: Nullable<bool>,
    /// Permission policy for this tool. Controls whether tool calls are auto-approved or require confirmation.
    pub permission_policy: Nullable<BetaManagedAgentsPermissionPolicy>,
    /// Approximate user location for search result localization.
    pub user_location: Nullable<BetaManagedAgentsUserLocation>,
    pub(crate) rest: Rest,
}

impl Default for BetaManagedAgentsWebSearchToolConfigParams {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl BetaManagedAgentsWebSearchToolConfigParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self {
            allowed_domains: None,
            blocked_domains: None,
            enabled: Nullable::Unset,
            permission_policy: Nullable::Unset,
            user_location: Nullable::Unset,
            rest: Rest::with_constant(Self::SHAPE, "type"),
        }
    }

    /// Only return search results whose host is one of these domains or a subdomain of one. Each entry
    /// is a plain hostname like "docs.example.com" (no scheme or port; an optional path suffix is accepted).
    /// At most 64 entries; an empty list is rejected (omit the field instead). Cannot be combined with blocked_domains.
    #[must_use]
    pub fn allowed_domains(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.allowed_domains = value.into_option();
        self
    }

    /// Never return search results whose host is one of these domains or a subdomain of one. Each entry
    /// is a plain hostname like "ads.example.com" (no scheme or port; an optional path suffix is accepted).
    /// At most 64 entries; an empty list is rejected (omit the field instead). Cannot be combined with allowed_domains.
    #[must_use]
    pub fn blocked_domains(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.blocked_domains = value.into_option();
        self
    }

    /// Whether this tool is enabled and available to Claude. Overrides the default_config setting.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn enabled(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.enabled = value.into();
        self
    }

    /// Permission policy for this tool. Controls whether tool calls are auto-approved or require confirmation.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn permission_policy(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsPermissionPolicy>,
    ) -> Self {
        self.permission_policy = value.into();
        self
    }

    /// Approximate user location for search result localization.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn user_location(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsUserLocation>,
    ) -> Self {
        self.user_location = value.into();
        self
    }
}

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// `read_console`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserReadConsoleConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserReadConsoleConfig {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn defer_loading(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.defer_loading = value.into();
        self
    }

    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn enabled(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.enabled = value.into();
        self
    }
}

impl<T: Into<BrowserReadConsoleConfig>> From<T> for Nullable<BrowserReadConsoleConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Return console output (log entries, errors, warnings) accumulated since the driver attached to the
/// tab and since the last read, one line per entry. An empty result does not mean no traffic for a tab
/// that predates attach.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserReadConsoleInput {
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::ReadConsole`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "read_console"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::ReadConsole`]: variant@crate::types::messages::BrowserToolUseBlock::ReadConsole
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "read_console"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserReadConsoleToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Return console output (log entries, errors, warnings) accumulated since the driver attached to
    /// the tab and since the last read, one line per entry. An empty result does not mean no traffic
    /// for a tab that predates attach.
    #[wire(lazy)]
    pub input: BrowserReadConsoleInput,
    pub(crate) rest: Rest,
}

impl BrowserReadConsoleToolUseBlock {
    /// Returns the `name` field. It is normally `read_console`, but a newer version of the API may send
    /// another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }

    /// Returns the `toolset_name` field. It is normally `browser`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn toolset_name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "toolset_name")
    }
}

/// `read_network`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserReadNetworkConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserReadNetworkConfig {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn defer_loading(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.defer_loading = value.into();
        self
    }

    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn enabled(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.enabled = value.into();
        self
    }
}

impl<T: Into<BrowserReadNetworkConfig>> From<T> for Nullable<BrowserReadNetworkConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Return the network requests (method, URL, status, MIME type, timing) recorded since the driver attached
/// to the tab and since the last read, one line per entry. An empty result does not mean no traffic for
/// a tab that predates attach.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserReadNetworkInput {
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::ReadNetwork`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "read_network"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::ReadNetwork`]: variant@crate::types::messages::BrowserToolUseBlock::ReadNetwork
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "read_network"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserReadNetworkToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Return the network requests (method, URL, status, MIME type, timing) recorded since the driver
    /// attached to the tab and since the last read, one line per entry. An empty result does not mean
    /// no traffic for a tab that predates attach.
    #[wire(lazy)]
    pub input: BrowserReadNetworkInput,
    pub(crate) rest: Rest,
}

impl BrowserReadNetworkToolUseBlock {
    /// Returns the `name` field. It is normally `read_network`, but a newer version of the API may send
    /// another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }

    /// Returns the `toolset_name` field. It is normally `browser`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn toolset_name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "toolset_name")
    }
}

/// `read_page`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserReadPageConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserReadPageConfig {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn defer_loading(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.defer_loading = value.into();
        self
    }

    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn enabled(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.enabled = value.into();
        self
    }
}

impl<T: Into<BrowserReadPageConfig>> From<T> for Nullable<BrowserReadPageConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// The type of the [`BrowserReadPageInput::filter`] field.
///
/// [`BrowserReadPageInput::filter`]: field@crate::types::messages::BrowserReadPageInput::filter
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BrowserReadPageFilter {
    /// Wire value: `all`.
    All,
    /// Wire value: `interactive`.
    Interactive,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BrowserReadPageFilter {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::All => "all",
            Self::Interactive => "interactive",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["all", "interactive"]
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
            "interactive" => Some(Self::Interactive),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BrowserReadPageFilter {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BrowserReadPageFilter {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BrowserReadPageFilter {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BrowserReadPageFilter {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BrowserReadPageFilter {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BrowserReadPageFilter {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Return a structured accessibility tree of the page (or the subtree rooted at `ref`), with element
/// references like \[ref_7\] that can be used as targets on later actions. Output is capped at 50,000
/// characters — narrow with `ref` or a smaller `depth` when exceeded.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserReadPageInput {
    /// Maximum tree depth. Default 15\.
    pub depth: Option<i64>,
    /// Which elements to include. Omitted: every visible element. "interactive": interactive elements
    /// only. "all": additionally includes off-viewport elements.
    pub filter: Option<BrowserReadPageFilter>,
    /// Element reference to read a subtree from. Omit to read from the page root.
    #[wire(rename = "ref")]
    pub element_ref: Option<String>,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::ReadPage`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "read_page"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::ReadPage`]: variant@crate::types::messages::BrowserToolUseBlock::ReadPage
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "read_page"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserReadPageToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Return a structured accessibility tree of the page (or the subtree rooted at `ref`), with element
    /// references like \[ref_7\] that can be used as targets on later actions. Output is capped at 50,000
    /// characters — narrow with `ref` or a smaller `depth` when exceeded.
    #[wire(lazy)]
    pub input: BrowserReadPageInput,
    pub(crate) rest: Rest,
}

impl BrowserReadPageToolUseBlock {
    /// Returns the `name` field. It is normally `read_page`, but a newer version of the API may send
    /// another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }

    /// Returns the `toolset_name` field. It is normally `browser`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn toolset_name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "toolset_name")
    }
}

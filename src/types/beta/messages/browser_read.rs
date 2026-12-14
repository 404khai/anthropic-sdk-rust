// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// `read_console`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserReadConsoleConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserReadConsoleConfig {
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

impl<T: Into<BetaBrowserReadConsoleConfig>> From<T> for Nullable<BetaBrowserReadConsoleConfig> {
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
pub struct BetaBrowserReadConsoleInput {
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::ReadConsole`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "read_console"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::ReadConsole`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::ReadConsole
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "read_console"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserReadConsoleToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Return console output (log entries, errors, warnings) accumulated since the driver attached to
    /// the tab and since the last read, one line per entry. An empty result does not mean no traffic
    /// for a tab that predates attach.
    #[wire(lazy)]
    pub input: BetaBrowserReadConsoleInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserReadConsoleToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserReadNetworkConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserReadNetworkConfig {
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

impl<T: Into<BetaBrowserReadNetworkConfig>> From<T> for Nullable<BetaBrowserReadNetworkConfig> {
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
pub struct BetaBrowserReadNetworkInput {
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::ReadNetwork`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "read_network"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::ReadNetwork`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::ReadNetwork
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "read_network"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserReadNetworkToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Return the network requests (method, URL, status, MIME type, timing) recorded since the driver
    /// attached to the tab and since the last read, one line per entry. An empty result does not mean
    /// no traffic for a tab that predates attach.
    #[wire(lazy)]
    pub input: BetaBrowserReadNetworkInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserReadNetworkToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserReadPageConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserReadPageConfig {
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

impl<T: Into<BetaBrowserReadPageConfig>> From<T> for Nullable<BetaBrowserReadPageConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// The type of the [`BetaBrowserReadPageInput::filter`] field.
///
/// [`BetaBrowserReadPageInput::filter`]: field@crate::types::beta::messages::BetaBrowserReadPageInput::filter
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaBrowserReadPageFilter {
    /// Wire value: `all`.
    All,
    /// Wire value: `interactive`.
    Interactive,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaBrowserReadPageFilter {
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

impl TryFrom<&str> for BetaBrowserReadPageFilter {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaBrowserReadPageFilter {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaBrowserReadPageFilter {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaBrowserReadPageFilter {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaBrowserReadPageFilter {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaBrowserReadPageFilter {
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
pub struct BetaBrowserReadPageInput {
    /// Maximum tree depth. Default 15\.
    pub depth: Option<i64>,
    /// Which elements to include. Omitted: every visible element. "interactive": interactive elements
    /// only. "all": additionally includes off-viewport elements.
    pub filter: Option<BetaBrowserReadPageFilter>,
    /// Element reference to read a subtree from. Omit to read from the page root.
    #[wire(rename = "ref")]
    pub element_ref: Option<String>,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::ReadPage`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "read_page"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::ReadPage`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::ReadPage
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "read_page"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserReadPageToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Return a structured accessibility tree of the page (or the subtree rooted at `ref`), with element
    /// references like \[ref_7\] that can be used as targets on later actions. Output is capped at 50,000
    /// characters — narrow with `ref` or a smaller `depth` when exceeded.
    #[wire(lazy)]
    pub input: BetaBrowserReadPageInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserReadPageToolUseBlock {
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

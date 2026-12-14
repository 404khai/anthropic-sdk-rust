// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// `scroll`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserScrollConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserScrollConfig {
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

impl<T: Into<BrowserScrollConfig>> From<T> for Nullable<BrowserScrollConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// The type of the [`BrowserScrollInput::scroll_direction`] field.
///
/// [`BrowserScrollInput::scroll_direction`]: field@crate::types::messages::BrowserScrollInput::scroll_direction
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BrowserScrollDirection {
    /// Wire value: `up`.
    Up,
    /// Wire value: `down`.
    Down,
    /// Wire value: `left`.
    Left,
    /// Wire value: `right`.
    Right,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BrowserScrollDirection {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Up => "up",
            Self::Down => "down",
            Self::Left => "left",
            Self::Right => "right",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["up", "down", "left", "right"]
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
            "up" => Some(Self::Up),
            "down" => Some(Self::Down),
            "left" => Some(Self::Left),
            "right" => Some(Self::Right),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BrowserScrollDirection {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BrowserScrollDirection {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BrowserScrollDirection {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BrowserScrollDirection {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BrowserScrollDirection {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BrowserScrollDirection {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Scroll at a viewport position. `target` must be a coordinate target.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserScrollInput {
    /// The `scroll_direction` field.
    pub scroll_direction: BrowserScrollDirection,
    /// A point in the browser viewport, in viewport pixels (the same frame as a full-viewport screenshot).
    #[wire(lazy)]
    pub target: BrowserCoordinateTarget,
    /// Scroll-wheel notches (1–10). Default 3\.
    pub scroll_amount: Option<i64>,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// `scroll_to`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserScrollToConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserScrollToConfig {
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

impl<T: Into<BrowserScrollToConfig>> From<T> for Nullable<BrowserScrollToConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Scroll an element into view.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserScrollToInput {
    /// An element on the page, identified by a reference from a prior `read_page` or `find` result.
    /// References are scoped to the tab that produced them and become stale after navigation or a major re-render.
    #[wire(lazy)]
    pub target: BrowserRefTarget,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::ScrollTo`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "scroll_to"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::ScrollTo`]: variant@crate::types::messages::BrowserToolUseBlock::ScrollTo
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "scroll_to"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserScrollToToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Scroll an element into view.
    #[wire(lazy)]
    pub input: BrowserScrollToInput,
    pub(crate) rest: Rest,
}

impl BrowserScrollToToolUseBlock {
    /// Returns the `name` field. It is normally `scroll_to`, but a newer version of the API may send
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

/// Carried by the [`BrowserToolUseBlock::Scroll`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "scroll"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::Scroll`]: variant@crate::types::messages::BrowserToolUseBlock::Scroll
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "scroll"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserScrollToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Scroll at a viewport position. `target` must be a coordinate target.
    #[wire(lazy)]
    pub input: BrowserScrollInput,
    pub(crate) rest: Rest,
}

impl BrowserScrollToolUseBlock {
    /// Returns the `name` field. It is normally `scroll`, but a newer version of the API may send another value.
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

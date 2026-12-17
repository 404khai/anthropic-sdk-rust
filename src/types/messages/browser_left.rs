// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// `left_click`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserLeftClickConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserLeftClickConfig {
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

impl<T: Into<BrowserLeftClickConfig>> From<T> for Nullable<BrowserLeftClickConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// `left_click_drag`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserLeftClickDragConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserLeftClickDragConfig {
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

impl<T: Into<BrowserLeftClickDragConfig>> From<T> for Nullable<BrowserLeftClickDragConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Press at `from`, drag to `target`, release. Both must be coordinate targets.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserLeftClickDragInput {
    /// A point in the browser viewport, in viewport pixels (the same frame as a full-viewport screenshot).
    #[wire(lazy, getter_name = "drag_from")]
    pub from: BrowserCoordinateTarget,
    /// A point in the browser viewport, in viewport pixels (the same frame as a full-viewport screenshot).
    #[wire(lazy)]
    pub target: BrowserCoordinateTarget,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::LeftClickDrag`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "left_click_drag"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::LeftClickDrag`]: variant@crate::types::messages::BrowserToolUseBlock::LeftClickDrag
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "left_click_drag"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserLeftClickDragToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Press at `from`, drag to `target`, release. Both must be coordinate targets.
    #[wire(lazy)]
    pub input: BrowserLeftClickDragInput,
    pub(crate) rest: Rest,
}

impl BrowserLeftClickDragToolUseBlock {
    /// Returns the `name` field. It is normally `left_click_drag`, but a newer version of the API may
    /// send another value.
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

/// Left-click at a viewport coordinate or on an element by reference.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserLeftClickInput {
    /// Where to act: either a viewport coordinate or an element reference.
    #[wire(lazy)]
    pub target: BrowserClickTarget,
    /// Optional modifier key chord to hold for the duration of this action (e.g. "shift", "ctrl+shift", "cmd+alt").
    pub modifiers: Option<String>,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::LeftClick`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "left_click"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::LeftClick`]: variant@crate::types::messages::BrowserToolUseBlock::LeftClick
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "left_click"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserLeftClickToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Left-click at a viewport coordinate or on an element by reference.
    #[wire(lazy)]
    pub input: BrowserLeftClickInput,
    pub(crate) rest: Rest,
}

impl BrowserLeftClickToolUseBlock {
    /// Returns the `name` field. It is normally `left_click`, but a newer version of the API may send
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

/// `left_mouse_down`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserLeftMouseDownConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserLeftMouseDownConfig {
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

impl<T: Into<BrowserLeftMouseDownConfig>> From<T> for Nullable<BrowserLeftMouseDownConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Press and hold the left mouse button at a viewport coordinate. Pair with left_mouse_up to perform
/// a custom drag.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserLeftMouseDownInput {
    /// A point in the browser viewport, in viewport pixels (the same frame as a full-viewport screenshot).
    #[wire(lazy)]
    pub target: BrowserCoordinateTarget,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::LeftMouseDown`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "left_mouse_down"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::LeftMouseDown`]: variant@crate::types::messages::BrowserToolUseBlock::LeftMouseDown
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "left_mouse_down"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserLeftMouseDownToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Press and hold the left mouse button at a viewport coordinate. Pair with left_mouse_up to perform
    /// a custom drag.
    #[wire(lazy)]
    pub input: BrowserLeftMouseDownInput,
    pub(crate) rest: Rest,
}

impl BrowserLeftMouseDownToolUseBlock {
    /// Returns the `name` field. It is normally `left_mouse_down`, but a newer version of the API may
    /// send another value.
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

/// `left_mouse_up`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserLeftMouseUpConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserLeftMouseUpConfig {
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

impl<T: Into<BrowserLeftMouseUpConfig>> From<T> for Nullable<BrowserLeftMouseUpConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Release the left mouse button at a viewport coordinate.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserLeftMouseUpInput {
    /// A point in the browser viewport, in viewport pixels (the same frame as a full-viewport screenshot).
    #[wire(lazy)]
    pub target: BrowserCoordinateTarget,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::LeftMouseUp`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "left_mouse_up"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::LeftMouseUp`]: variant@crate::types::messages::BrowserToolUseBlock::LeftMouseUp
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "left_mouse_up"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserLeftMouseUpToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Release the left mouse button at a viewport coordinate.
    #[wire(lazy)]
    pub input: BrowserLeftMouseUpInput,
    pub(crate) rest: Rest,
}

impl BrowserLeftMouseUpToolUseBlock {
    /// Returns the `name` field. It is normally `left_mouse_up`, but a newer version of the API may
    /// send another value.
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

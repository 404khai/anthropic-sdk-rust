// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// `left_click`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserLeftClickConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserLeftClickConfig {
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

impl<T: Into<BetaBrowserLeftClickConfig>> From<T> for Nullable<BetaBrowserLeftClickConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// `left_click_drag`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserLeftClickDragConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserLeftClickDragConfig {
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

impl<T: Into<BetaBrowserLeftClickDragConfig>> From<T> for Nullable<BetaBrowserLeftClickDragConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Press at `from`, drag to `target`, release. Both must be coordinate targets.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaBrowserLeftClickDragInput {
    /// A point in the browser viewport, in viewport pixels (the same frame as a full-viewport screenshot).
    #[wire(lazy, getter_name = "drag_from")]
    pub from: BetaBrowserCoordinateTarget,
    /// A point in the browser viewport, in viewport pixels (the same frame as a full-viewport screenshot).
    #[wire(lazy)]
    pub target: BetaBrowserCoordinateTarget,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::LeftClickDrag`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "left_click_drag"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::LeftClickDrag`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::LeftClickDrag
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "left_click_drag"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserLeftClickDragToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Press at `from`, drag to `target`, release. Both must be coordinate targets.
    #[wire(lazy)]
    pub input: BetaBrowserLeftClickDragInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserLeftClickDragToolUseBlock {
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
pub struct BetaBrowserLeftClickInput {
    /// Where to act: either a viewport coordinate or an element reference.
    #[wire(lazy)]
    pub target: BetaBrowserClickTarget,
    /// Optional modifier key chord to hold for the duration of this action (e.g. "shift", "ctrl+shift", "cmd+alt").
    pub modifiers: Option<String>,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::LeftClick`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "left_click"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::LeftClick`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::LeftClick
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "left_click"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserLeftClickToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Left-click at a viewport coordinate or on an element by reference.
    #[wire(lazy)]
    pub input: BetaBrowserLeftClickInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserLeftClickToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserLeftMouseDownConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserLeftMouseDownConfig {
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

impl<T: Into<BetaBrowserLeftMouseDownConfig>> From<T> for Nullable<BetaBrowserLeftMouseDownConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Press and hold the left mouse button at a viewport coordinate. Pair with left_mouse_up to perform
/// a custom drag.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaBrowserLeftMouseDownInput {
    /// A point in the browser viewport, in viewport pixels (the same frame as a full-viewport screenshot).
    #[wire(lazy)]
    pub target: BetaBrowserCoordinateTarget,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::LeftMouseDown`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "left_mouse_down"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::LeftMouseDown`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::LeftMouseDown
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "left_mouse_down"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserLeftMouseDownToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Press and hold the left mouse button at a viewport coordinate. Pair with left_mouse_up to perform
    /// a custom drag.
    #[wire(lazy)]
    pub input: BetaBrowserLeftMouseDownInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserLeftMouseDownToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserLeftMouseUpConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserLeftMouseUpConfig {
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

impl<T: Into<BetaBrowserLeftMouseUpConfig>> From<T> for Nullable<BetaBrowserLeftMouseUpConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Release the left mouse button at a viewport coordinate.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaBrowserLeftMouseUpInput {
    /// A point in the browser viewport, in viewport pixels (the same frame as a full-viewport screenshot).
    #[wire(lazy)]
    pub target: BetaBrowserCoordinateTarget,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::LeftMouseUp`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "left_mouse_up"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::LeftMouseUp`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::LeftMouseUp
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "left_mouse_up"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserLeftMouseUpToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Release the left mouse button at a viewport coordinate.
    #[wire(lazy)]
    pub input: BetaBrowserLeftMouseUpInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserLeftMouseUpToolUseBlock {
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

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// `cursor_position`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct ComputerCursorPositionConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl ComputerCursorPositionConfig {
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

impl<T: Into<ComputerCursorPositionConfig>> From<T> for Nullable<ComputerCursorPositionConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Get the current (x, y) pixel coordinate of the cursor.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct ComputerCursorPositionInput {
    pub(crate) rest: Rest,
}

/// Carried by the [`ComputerToolUseBlock::CursorPosition`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "cursor_position"`, and `"toolset_name": "computer"`.
///
/// [`ComputerToolUseBlock::CursorPosition`]: variant@crate::types::messages::ComputerToolUseBlock::CursorPosition
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "cursor_position"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct ComputerCursorPositionToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Get the current (x, y) pixel coordinate of the cursor.
    #[wire(lazy)]
    pub input: ComputerCursorPositionInput,
    pub(crate) rest: Rest,
}

impl ComputerCursorPositionToolUseBlock {
    /// Returns the `name` field. It is normally `cursor_position`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }

    /// Returns the `toolset_name` field. It is normally `computer`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn toolset_name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "toolset_name")
    }
}

/// `double_click`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct ComputerDoubleClickConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl ComputerDoubleClickConfig {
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

impl<T: Into<ComputerDoubleClickConfig>> From<T> for Nullable<ComputerDoubleClickConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Double-click the left mouse button at the specified (x, y) pixel coordinate, or the current cursor
/// position if `coordinate` is omitted.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct ComputerDoubleClickInput {
    /// (x, y): x pixels from the left edge, y pixels from the top edge.
    pub coordinate: Option<Vec<i64>>,
    /// Optional key combination to hold down during this action (e.g. "ctrl", "shift", "ctrl+shift").
    pub text: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`ComputerToolUseBlock::DoubleClick`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "double_click"`, and `"toolset_name": "computer"`.
///
/// [`ComputerToolUseBlock::DoubleClick`]: variant@crate::types::messages::ComputerToolUseBlock::DoubleClick
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "double_click"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct ComputerDoubleClickToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Double-click the left mouse button at the specified (x, y) pixel coordinate, or the current cursor
    /// position if `coordinate` is omitted.
    #[wire(lazy)]
    pub input: ComputerDoubleClickInput,
    pub(crate) rest: Rest,
}

impl ComputerDoubleClickToolUseBlock {
    /// Returns the `name` field. It is normally `double_click`, but a newer version of the API may send
    /// another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }

    /// Returns the `toolset_name` field. It is normally `computer`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn toolset_name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "toolset_name")
    }
}

/// `hold_key`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct ComputerHoldKeyConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl ComputerHoldKeyConfig {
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

impl<T: Into<ComputerHoldKeyConfig>> From<T> for Nullable<ComputerHoldKeyConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Hold down a key or key-combination for a specified duration. Uses the same key syntax as `key`.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct ComputerHoldKeyInput {
    /// Duration to hold the key, in seconds.
    pub duration: i64,
    /// The key or key-combination to hold.
    pub text: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`ComputerToolUseBlock::HoldKey`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "hold_key"`, and `"toolset_name": "computer"`.
///
/// [`ComputerToolUseBlock::HoldKey`]: variant@crate::types::messages::ComputerToolUseBlock::HoldKey
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "hold_key"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct ComputerHoldKeyToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Hold down a key or key-combination for a specified duration. Uses the same key syntax as `key`.
    #[wire(lazy)]
    pub input: ComputerHoldKeyInput,
    pub(crate) rest: Rest,
}

impl ComputerHoldKeyToolUseBlock {
    /// Returns the `name` field. It is normally `hold_key`, but a newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }

    /// Returns the `toolset_name` field. It is normally `computer`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn toolset_name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "toolset_name")
    }
}

/// `key`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct ComputerKeyConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl ComputerKeyConfig {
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

impl<T: Into<ComputerKeyConfig>> From<T> for Nullable<ComputerKeyConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Press a key or key-combination on the keyboard. Use "+" to combine modifiers with a key (e.g. "ctrl+s",
/// "alt+Tab", "ctrl+shift+Escape"). Key names are case-insensitive; common names like "Return", "Tab",
/// "Escape", "Up", "Down", "Left", "Right", "Home", "End", "Page_Up", "Page_Down", "Delete", "BackSpace"
/// are supported.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct ComputerKeyInput {
    /// The key or key-combination to press.
    pub text: String,
    /// Number of times to repeat the key press. Default is 1\.
    pub repeat: Option<i64>,
    pub(crate) rest: Rest,
}

/// Carried by the [`ComputerToolUseBlock::Key`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "key"`, and `"toolset_name": "computer"`.
///
/// [`ComputerToolUseBlock::Key`]: variant@crate::types::messages::ComputerToolUseBlock::Key
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "key"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct ComputerKeyToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Press a key or key-combination on the keyboard. Use "+" to combine modifiers with a key (e.g.
    /// "ctrl+s", "alt+Tab", "ctrl+shift+Escape"). Key names are case-insensitive; common names like "Return",
    /// "Tab", "Escape", "Up", "Down", "Left", "Right", "Home", "End", "Page_Up", "Page_Down", "Delete",
    /// "BackSpace" are supported.
    #[wire(lazy)]
    pub input: ComputerKeyInput,
    pub(crate) rest: Rest,
}

impl ComputerKeyToolUseBlock {
    /// Returns the `name` field. It is normally `key`, but a newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }

    /// Returns the `toolset_name` field. It is normally `computer`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn toolset_name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "toolset_name")
    }
}

/// `left_click`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct ComputerLeftClickConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl ComputerLeftClickConfig {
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

impl<T: Into<ComputerLeftClickConfig>> From<T> for Nullable<ComputerLeftClickConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// `left_click_drag`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct ComputerLeftClickDragConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl ComputerLeftClickDragConfig {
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

impl<T: Into<ComputerLeftClickDragConfig>> From<T> for Nullable<ComputerLeftClickDragConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Click and drag the cursor from `start_coordinate` to `coordinate`.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct ComputerLeftClickDragInput {
    /// (x, y): x pixels from the left edge, y pixels from the top edge.
    pub coordinate: Vec<i64>,
    /// (x, y): x pixels from the left edge, y pixels from the top edge.
    pub start_coordinate: Vec<i64>,
    /// Optional key combination to hold down during this action (e.g. "ctrl", "shift", "ctrl+shift").
    pub text: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`ComputerToolUseBlock::LeftClickDrag`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "left_click_drag"`, and `"toolset_name": "computer"`.
///
/// [`ComputerToolUseBlock::LeftClickDrag`]: variant@crate::types::messages::ComputerToolUseBlock::LeftClickDrag
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "left_click_drag"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct ComputerLeftClickDragToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Click and drag the cursor from `start_coordinate` to `coordinate`.
    #[wire(lazy)]
    pub input: ComputerLeftClickDragInput,
    pub(crate) rest: Rest,
}

impl ComputerLeftClickDragToolUseBlock {
    /// Returns the `name` field. It is normally `left_click_drag`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }

    /// Returns the `toolset_name` field. It is normally `computer`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn toolset_name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "toolset_name")
    }
}

/// Click the left mouse button at the specified (x, y) pixel coordinate, or the current cursor position
/// if `coordinate` is omitted.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct ComputerLeftClickInput {
    /// (x, y): x pixels from the left edge, y pixels from the top edge.
    pub coordinate: Option<Vec<i64>>,
    /// Optional key combination to hold down during this action (e.g. "ctrl", "shift", "ctrl+shift").
    pub text: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`ComputerToolUseBlock::LeftClick`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "left_click"`, and `"toolset_name": "computer"`.
///
/// [`ComputerToolUseBlock::LeftClick`]: variant@crate::types::messages::ComputerToolUseBlock::LeftClick
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "left_click"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct ComputerLeftClickToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Click the left mouse button at the specified (x, y) pixel coordinate, or the current cursor position
    /// if `coordinate` is omitted.
    #[wire(lazy)]
    pub input: ComputerLeftClickInput,
    pub(crate) rest: Rest,
}

impl ComputerLeftClickToolUseBlock {
    /// Returns the `name` field. It is normally `left_click`, but a newer version of the API may send
    /// another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }

    /// Returns the `toolset_name` field. It is normally `computer`, but a newer version of the API may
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
pub struct ComputerLeftMouseDownConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl ComputerLeftMouseDownConfig {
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

impl<T: Into<ComputerLeftMouseDownConfig>> From<T> for Nullable<ComputerLeftMouseDownConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Press and hold the left mouse button at the current cursor position.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct ComputerLeftMouseDownInput {
    pub(crate) rest: Rest,
}

/// Carried by the [`ComputerToolUseBlock::LeftMouseDown`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "left_mouse_down"`, and `"toolset_name": "computer"`.
///
/// [`ComputerToolUseBlock::LeftMouseDown`]: variant@crate::types::messages::ComputerToolUseBlock::LeftMouseDown
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "left_mouse_down"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct ComputerLeftMouseDownToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Press and hold the left mouse button at the current cursor position.
    #[wire(lazy)]
    pub input: ComputerLeftMouseDownInput,
    pub(crate) rest: Rest,
}

impl ComputerLeftMouseDownToolUseBlock {
    /// Returns the `name` field. It is normally `left_mouse_down`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }

    /// Returns the `toolset_name` field. It is normally `computer`, but a newer version of the API may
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
pub struct ComputerLeftMouseUpConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl ComputerLeftMouseUpConfig {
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

impl<T: Into<ComputerLeftMouseUpConfig>> From<T> for Nullable<ComputerLeftMouseUpConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Release the left mouse button.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct ComputerLeftMouseUpInput {
    pub(crate) rest: Rest,
}

/// Carried by the [`ComputerToolUseBlock::LeftMouseUp`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "left_mouse_up"`, and `"toolset_name": "computer"`.
///
/// [`ComputerToolUseBlock::LeftMouseUp`]: variant@crate::types::messages::ComputerToolUseBlock::LeftMouseUp
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "left_mouse_up"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct ComputerLeftMouseUpToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Release the left mouse button.
    #[wire(lazy)]
    pub input: ComputerLeftMouseUpInput,
    pub(crate) rest: Rest,
}

impl ComputerLeftMouseUpToolUseBlock {
    /// Returns the `name` field. It is normally `left_mouse_up`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }

    /// Returns the `toolset_name` field. It is normally `computer`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn toolset_name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "toolset_name")
    }
}

/// `middle_click`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct ComputerMiddleClickConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl ComputerMiddleClickConfig {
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

impl<T: Into<ComputerMiddleClickConfig>> From<T> for Nullable<ComputerMiddleClickConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Click the middle mouse button at the specified (x, y) pixel coordinate, or the current cursor position
/// if `coordinate` is omitted.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct ComputerMiddleClickInput {
    /// (x, y): x pixels from the left edge, y pixels from the top edge.
    pub coordinate: Option<Vec<i64>>,
    /// Optional key combination to hold down during this action (e.g. "ctrl", "shift", "ctrl+shift").
    pub text: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`ComputerToolUseBlock::MiddleClick`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "middle_click"`, and `"toolset_name": "computer"`.
///
/// [`ComputerToolUseBlock::MiddleClick`]: variant@crate::types::messages::ComputerToolUseBlock::MiddleClick
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "middle_click"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct ComputerMiddleClickToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Click the middle mouse button at the specified (x, y) pixel coordinate, or the current cursor
    /// position if `coordinate` is omitted.
    #[wire(lazy)]
    pub input: ComputerMiddleClickInput,
    pub(crate) rest: Rest,
}

impl ComputerMiddleClickToolUseBlock {
    /// Returns the `name` field. It is normally `middle_click`, but a newer version of the API may send
    /// another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }

    /// Returns the `toolset_name` field. It is normally `computer`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn toolset_name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "toolset_name")
    }
}

/// `mouse_move`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct ComputerMouseMoveConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl ComputerMouseMoveConfig {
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

impl<T: Into<ComputerMouseMoveConfig>> From<T> for Nullable<ComputerMouseMoveConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Move the cursor to a specified (x, y) pixel coordinate. Use this ONLY to hover without clicking; otherwise
/// use a click action directly.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct ComputerMouseMoveInput {
    /// (x, y): x pixels from the left edge, y pixels from the top edge.
    pub coordinate: Vec<i64>,
    pub(crate) rest: Rest,
}

/// Carried by the [`ComputerToolUseBlock::MouseMove`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "mouse_move"`, and `"toolset_name": "computer"`.
///
/// [`ComputerToolUseBlock::MouseMove`]: variant@crate::types::messages::ComputerToolUseBlock::MouseMove
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "mouse_move"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct ComputerMouseMoveToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Move the cursor to a specified (x, y) pixel coordinate. Use this ONLY to hover without clicking;
    /// otherwise use a click action directly.
    #[wire(lazy)]
    pub input: ComputerMouseMoveInput,
    pub(crate) rest: Rest,
}

impl ComputerMouseMoveToolUseBlock {
    /// Returns the `name` field. It is normally `mouse_move`, but a newer version of the API may send
    /// another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }

    /// Returns the `toolset_name` field. It is normally `computer`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn toolset_name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "toolset_name")
    }
}

/// `right_click`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct ComputerRightClickConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl ComputerRightClickConfig {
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

impl<T: Into<ComputerRightClickConfig>> From<T> for Nullable<ComputerRightClickConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Click the right mouse button at the specified (x, y) pixel coordinate, or the current cursor position
/// if `coordinate` is omitted.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct ComputerRightClickInput {
    /// (x, y): x pixels from the left edge, y pixels from the top edge.
    pub coordinate: Option<Vec<i64>>,
    /// Optional key combination to hold down during this action (e.g. "ctrl", "shift", "ctrl+shift").
    pub text: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`ComputerToolUseBlock::RightClick`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "right_click"`, and `"toolset_name": "computer"`.
///
/// [`ComputerToolUseBlock::RightClick`]: variant@crate::types::messages::ComputerToolUseBlock::RightClick
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "right_click"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct ComputerRightClickToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Click the right mouse button at the specified (x, y) pixel coordinate, or the current cursor
    /// position if `coordinate` is omitted.
    #[wire(lazy)]
    pub input: ComputerRightClickInput,
    pub(crate) rest: Rest,
}

impl ComputerRightClickToolUseBlock {
    /// Returns the `name` field. It is normally `right_click`, but a newer version of the API may send
    /// another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }

    /// Returns the `toolset_name` field. It is normally `computer`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn toolset_name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "toolset_name")
    }
}

/// `screenshot`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct ComputerScreenshotConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl ComputerScreenshotConfig {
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

impl<T: Into<ComputerScreenshotConfig>> From<T> for Nullable<ComputerScreenshotConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Take a screenshot of the screen.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct ComputerScreenshotInput {
    pub(crate) rest: Rest,
}

/// Carried by the [`ComputerToolUseBlock::Screenshot`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "screenshot"`, and `"toolset_name": "computer"`.
///
/// [`ComputerToolUseBlock::Screenshot`]: variant@crate::types::messages::ComputerToolUseBlock::Screenshot
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "screenshot"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct ComputerScreenshotToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Take a screenshot of the screen.
    #[wire(lazy)]
    pub input: ComputerScreenshotInput,
    pub(crate) rest: Rest,
}

impl ComputerScreenshotToolUseBlock {
    /// Returns the `name` field. It is normally `screenshot`, but a newer version of the API may send
    /// another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }

    /// Returns the `toolset_name` field. It is normally `computer`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn toolset_name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "toolset_name")
    }
}

/// `scroll`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct ComputerScrollConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl ComputerScrollConfig {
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

impl<T: Into<ComputerScrollConfig>> From<T> for Nullable<ComputerScrollConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// The type of the [`ComputerScrollInput::scroll_direction`] field.
///
/// [`ComputerScrollInput::scroll_direction`]: field@crate::types::messages::ComputerScrollInput::scroll_direction
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum ComputerScrollDirection {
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

impl ComputerScrollDirection {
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

impl TryFrom<&str> for ComputerScrollDirection {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for ComputerScrollDirection {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for ComputerScrollDirection {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for ComputerScrollDirection {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for ComputerScrollDirection {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for ComputerScrollDirection {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Scroll the screen at the specified (x, y) pixel coordinate, or the current cursor position if `coordinate`
/// is omitted. Do NOT use PageUp/PageDown to scroll.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct ComputerScrollInput {
    /// Number of 'clicks' of the scroll wheel.
    pub scroll_amount: i64,
    /// The `scroll_direction` field.
    pub scroll_direction: ComputerScrollDirection,
    /// (x, y): x pixels from the left edge, y pixels from the top edge.
    pub coordinate: Option<Vec<i64>>,
    /// Optional key combination to hold down during this action (e.g. "ctrl", "shift", "ctrl+shift").
    pub text: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`ComputerToolUseBlock::Scroll`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "scroll"`, and `"toolset_name": "computer"`.
///
/// [`ComputerToolUseBlock::Scroll`]: variant@crate::types::messages::ComputerToolUseBlock::Scroll
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "scroll"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct ComputerScrollToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Scroll the screen at the specified (x, y) pixel coordinate, or the current cursor position if
    /// `coordinate` is omitted. Do NOT use PageUp/PageDown to scroll.
    #[wire(lazy)]
    pub input: ComputerScrollInput,
    pub(crate) rest: Rest,
}

impl ComputerScrollToolUseBlock {
    /// Returns the `name` field. It is normally `scroll`, but a newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }

    /// Returns the `toolset_name` field. It is normally `computer`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn toolset_name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "toolset_name")
    }
}

/// Carried by the [`ToolsetToolUseBlock::ComputerToolUse`] variant.
///
/// [`ToolsetToolUseBlock::ComputerToolUse`]: variant@crate::types::messages::ToolsetToolUseBlock::ComputerToolUse
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "name")]
#[non_exhaustive]
pub enum ComputerToolUseBlock {
    /// `"name": "key"`
    #[wire("key")]
    Key(ComputerKeyToolUseBlock),
    /// `"name": "hold_key"`
    #[wire("hold_key")]
    HoldKey(ComputerHoldKeyToolUseBlock),
    /// `"name": "type"`
    #[wire("type")]
    Type(ComputerTypeToolUseBlock),
    /// `"name": "cursor_position"`
    #[wire("cursor_position")]
    CursorPosition(ComputerCursorPositionToolUseBlock),
    /// `"name": "mouse_move"`
    #[wire("mouse_move")]
    MouseMove(ComputerMouseMoveToolUseBlock),
    /// `"name": "left_mouse_down"`
    #[wire("left_mouse_down")]
    LeftMouseDown(ComputerLeftMouseDownToolUseBlock),
    /// `"name": "left_mouse_up"`
    #[wire("left_mouse_up")]
    LeftMouseUp(ComputerLeftMouseUpToolUseBlock),
    /// `"name": "left_click"`
    #[wire("left_click")]
    LeftClick(ComputerLeftClickToolUseBlock),
    /// `"name": "left_click_drag"`
    #[wire("left_click_drag")]
    LeftClickDrag(ComputerLeftClickDragToolUseBlock),
    /// `"name": "right_click"`
    #[wire("right_click")]
    RightClick(ComputerRightClickToolUseBlock),
    /// `"name": "middle_click"`
    #[wire("middle_click")]
    MiddleClick(ComputerMiddleClickToolUseBlock),
    /// `"name": "double_click"`
    #[wire("double_click")]
    DoubleClick(ComputerDoubleClickToolUseBlock),
    /// `"name": "triple_click"`
    #[wire("triple_click")]
    TripleClick(ComputerTripleClickToolUseBlock),
    /// `"name": "scroll"`
    #[wire("scroll")]
    Scroll(ComputerScrollToolUseBlock),
    /// `"name": "wait"`
    #[wire("wait")]
    Wait(ComputerWaitToolUseBlock),
    /// `"name": "screenshot"`
    #[wire("screenshot")]
    Screenshot(ComputerScreenshotToolUseBlock),
    /// `"name": "zoom"`
    #[wire("zoom")]
    Zoom(ComputerZoomToolUseBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl ComputerToolUseBlock {
    /// Returns the `name` of the variant. For `Unknown`, returns the `name` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Key(_) => "key",
            Self::HoldKey(_) => "hold_key",
            Self::Type(_) => "type",
            Self::CursorPosition(_) => "cursor_position",
            Self::MouseMove(_) => "mouse_move",
            Self::LeftMouseDown(_) => "left_mouse_down",
            Self::LeftMouseUp(_) => "left_mouse_up",
            Self::LeftClick(_) => "left_click",
            Self::LeftClickDrag(_) => "left_click_drag",
            Self::RightClick(_) => "right_click",
            Self::MiddleClick(_) => "middle_click",
            Self::DoubleClick(_) => "double_click",
            Self::TripleClick(_) => "triple_click",
            Self::Scroll(_) => "scroll",
            Self::Wait(_) => "wait",
            Self::Screenshot(_) => "screenshot",
            Self::Zoom(_) => "zoom",
            Self::Unknown(value) => value.as_json()["name"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn id(&self) -> Option<&str> {
        match self {
            Self::Key(value) => Some(value.id.as_str()),
            Self::HoldKey(value) => Some(value.id.as_str()),
            Self::Type(value) => Some(value.id.as_str()),
            Self::CursorPosition(value) => Some(value.id.as_str()),
            Self::MouseMove(value) => Some(value.id.as_str()),
            Self::LeftMouseDown(value) => Some(value.id.as_str()),
            Self::LeftMouseUp(value) => Some(value.id.as_str()),
            Self::LeftClick(value) => Some(value.id.as_str()),
            Self::LeftClickDrag(value) => Some(value.id.as_str()),
            Self::RightClick(value) => Some(value.id.as_str()),
            Self::MiddleClick(value) => Some(value.id.as_str()),
            Self::DoubleClick(value) => Some(value.id.as_str()),
            Self::TripleClick(value) => Some(value.id.as_str()),
            Self::Scroll(value) => Some(value.id.as_str()),
            Self::Wait(value) => Some(value.id.as_str()),
            Self::Screenshot(value) => Some(value.id.as_str()),
            Self::Zoom(value) => Some(value.id.as_str()),
            Self::Unknown(value) => value.as_json()["id"].as_str(),
        }
    }

    /// Returns the variant's `caller` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn caller(&self) -> Option<Cow<'_, ToolUseCaller>> {
        match self {
            Self::Key(value) => Some(Cow::Borrowed(&value.caller)),
            Self::HoldKey(value) => Some(Cow::Borrowed(&value.caller)),
            Self::Type(value) => Some(Cow::Borrowed(&value.caller)),
            Self::CursorPosition(value) => Some(Cow::Borrowed(&value.caller)),
            Self::MouseMove(value) => Some(Cow::Borrowed(&value.caller)),
            Self::LeftMouseDown(value) => Some(Cow::Borrowed(&value.caller)),
            Self::LeftMouseUp(value) => Some(Cow::Borrowed(&value.caller)),
            Self::LeftClick(value) => Some(Cow::Borrowed(&value.caller)),
            Self::LeftClickDrag(value) => Some(Cow::Borrowed(&value.caller)),
            Self::RightClick(value) => Some(Cow::Borrowed(&value.caller)),
            Self::MiddleClick(value) => Some(Cow::Borrowed(&value.caller)),
            Self::DoubleClick(value) => Some(Cow::Borrowed(&value.caller)),
            Self::TripleClick(value) => Some(Cow::Borrowed(&value.caller)),
            Self::Scroll(value) => Some(Cow::Borrowed(&value.caller)),
            Self::Wait(value) => Some(Cow::Borrowed(&value.caller)),
            Self::Screenshot(value) => Some(Cow::Borrowed(&value.caller)),
            Self::Zoom(value) => Some(Cow::Borrowed(&value.caller)),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["caller"]).map(Cow::Owned)
            }
        }
    }
}

impl From<ComputerKeyToolUseBlock> for ComputerToolUseBlock {
    #[inline]
    fn from(value: ComputerKeyToolUseBlock) -> Self {
        Self::Key(value)
    }
}

impl From<ComputerHoldKeyToolUseBlock> for ComputerToolUseBlock {
    #[inline]
    fn from(value: ComputerHoldKeyToolUseBlock) -> Self {
        Self::HoldKey(value)
    }
}

impl From<ComputerTypeToolUseBlock> for ComputerToolUseBlock {
    #[inline]
    fn from(value: ComputerTypeToolUseBlock) -> Self {
        Self::Type(value)
    }
}

impl From<ComputerCursorPositionToolUseBlock> for ComputerToolUseBlock {
    #[inline]
    fn from(value: ComputerCursorPositionToolUseBlock) -> Self {
        Self::CursorPosition(value)
    }
}

impl From<ComputerMouseMoveToolUseBlock> for ComputerToolUseBlock {
    #[inline]
    fn from(value: ComputerMouseMoveToolUseBlock) -> Self {
        Self::MouseMove(value)
    }
}

impl From<ComputerLeftMouseDownToolUseBlock> for ComputerToolUseBlock {
    #[inline]
    fn from(value: ComputerLeftMouseDownToolUseBlock) -> Self {
        Self::LeftMouseDown(value)
    }
}

impl From<ComputerLeftMouseUpToolUseBlock> for ComputerToolUseBlock {
    #[inline]
    fn from(value: ComputerLeftMouseUpToolUseBlock) -> Self {
        Self::LeftMouseUp(value)
    }
}

impl From<ComputerLeftClickToolUseBlock> for ComputerToolUseBlock {
    #[inline]
    fn from(value: ComputerLeftClickToolUseBlock) -> Self {
        Self::LeftClick(value)
    }
}

impl From<ComputerLeftClickDragToolUseBlock> for ComputerToolUseBlock {
    #[inline]
    fn from(value: ComputerLeftClickDragToolUseBlock) -> Self {
        Self::LeftClickDrag(value)
    }
}

impl From<ComputerRightClickToolUseBlock> for ComputerToolUseBlock {
    #[inline]
    fn from(value: ComputerRightClickToolUseBlock) -> Self {
        Self::RightClick(value)
    }
}

impl From<ComputerMiddleClickToolUseBlock> for ComputerToolUseBlock {
    #[inline]
    fn from(value: ComputerMiddleClickToolUseBlock) -> Self {
        Self::MiddleClick(value)
    }
}

impl From<ComputerDoubleClickToolUseBlock> for ComputerToolUseBlock {
    #[inline]
    fn from(value: ComputerDoubleClickToolUseBlock) -> Self {
        Self::DoubleClick(value)
    }
}

impl From<ComputerTripleClickToolUseBlock> for ComputerToolUseBlock {
    #[inline]
    fn from(value: ComputerTripleClickToolUseBlock) -> Self {
        Self::TripleClick(value)
    }
}

impl From<ComputerScrollToolUseBlock> for ComputerToolUseBlock {
    #[inline]
    fn from(value: ComputerScrollToolUseBlock) -> Self {
        Self::Scroll(value)
    }
}

impl From<ComputerWaitToolUseBlock> for ComputerToolUseBlock {
    #[inline]
    fn from(value: ComputerWaitToolUseBlock) -> Self {
        Self::Wait(value)
    }
}

impl From<ComputerScreenshotToolUseBlock> for ComputerToolUseBlock {
    #[inline]
    fn from(value: ComputerScreenshotToolUseBlock) -> Self {
        Self::Screenshot(value)
    }
}

impl From<ComputerZoomToolUseBlock> for ComputerToolUseBlock {
    #[inline]
    fn from(value: ComputerZoomToolUseBlock) -> Self {
        Self::Zoom(value)
    }
}

/// The computer toolset: a single `tools[]` entry (carrying no `name`) that declares the computer tool
/// family. The model is served the family's tool with any members disabled via `configs` removed from
/// its schema. Every member is enabled by default, zoom included. The single-tool options `display_number`
/// and `enable_zoom` are not fields of a toolset entry — it carries only `type`, `configs`, and `cache_control`;
/// zoom is controlled via `configs.zoom.enabled`.
///
/// On the wire: a JSON object with `"type": "computer_toolset_20260801"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "computer_toolset_20260801")]
#[non_exhaustive]
pub struct ComputerToolset20260801 {
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<CacheControl>,
    /// Sparse per-member overrides, keyed by member name. Absent, null, and {} are equivalent; a member's
    /// defaults apply wherever its key is absent.
    pub configs: Nullable<ComputerToolsetConfigs>,
    pub(crate) rest: Rest,
}

impl ComputerToolset20260801 {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<CacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }

    /// Sparse per-member overrides, keyed by member name. Absent, null, and {} are equivalent; a member's
    /// defaults apply wherever its key is absent.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn configs(mut self, value: impl crate::IntoNullable<ComputerToolsetConfigs>) -> Self {
        self.configs = value.into();
        self
    }
}

/// Per-member configuration for `computer_toolset_20260801`: one optional field per member tool, keyed
/// by the member name — the same name the member's `tool_use` blocks carry. Every member is an accepted
/// key, and a member's defaults apply wherever its key is absent. Unknown keys are rejected: the field
/// set is this toolset version's complete member set.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct ComputerToolsetConfigs {
    /// `cursor_position`'s config overrides.
    pub cursor_position: Nullable<ComputerCursorPositionConfig>,
    /// `double_click`'s config overrides.
    pub double_click: Nullable<ComputerDoubleClickConfig>,
    /// `hold_key`'s config overrides.
    pub hold_key: Nullable<ComputerHoldKeyConfig>,
    /// `key`'s config overrides.
    pub key: Nullable<ComputerKeyConfig>,
    /// `left_click`'s config overrides.
    pub left_click: Nullable<ComputerLeftClickConfig>,
    /// `left_click_drag`'s config overrides.
    pub left_click_drag: Nullable<ComputerLeftClickDragConfig>,
    /// `left_mouse_down`'s config overrides.
    pub left_mouse_down: Nullable<ComputerLeftMouseDownConfig>,
    /// `left_mouse_up`'s config overrides.
    pub left_mouse_up: Nullable<ComputerLeftMouseUpConfig>,
    /// `middle_click`'s config overrides.
    pub middle_click: Nullable<ComputerMiddleClickConfig>,
    /// `mouse_move`'s config overrides.
    pub mouse_move: Nullable<ComputerMouseMoveConfig>,
    /// `right_click`'s config overrides.
    pub right_click: Nullable<ComputerRightClickConfig>,
    /// `screenshot`'s config overrides.
    pub screenshot: Nullable<ComputerScreenshotConfig>,
    /// `scroll`'s config overrides.
    pub scroll: Nullable<ComputerScrollConfig>,
    /// `triple_click`'s config overrides.
    pub triple_click: Nullable<ComputerTripleClickConfig>,
    /// `type`'s config overrides.
    #[wire(rename = "type")]
    pub type_tool: Nullable<ComputerTypeConfig>,
    /// `wait`'s config overrides.
    pub wait: Nullable<ComputerWaitConfig>,
    /// `zoom`'s config overrides.
    pub zoom: Nullable<ComputerZoomConfig>,
    pub(crate) rest: Rest,
}

impl ComputerToolsetConfigs {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// `cursor_position`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cursor_position(
        mut self,
        value: impl crate::IntoNullable<ComputerCursorPositionConfig>,
    ) -> Self {
        self.cursor_position = value.into();
        self
    }

    /// `double_click`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn double_click(
        mut self,
        value: impl crate::IntoNullable<ComputerDoubleClickConfig>,
    ) -> Self {
        self.double_click = value.into();
        self
    }

    /// `hold_key`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn hold_key(mut self, value: impl crate::IntoNullable<ComputerHoldKeyConfig>) -> Self {
        self.hold_key = value.into();
        self
    }

    /// `key`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn key(mut self, value: impl crate::IntoNullable<ComputerKeyConfig>) -> Self {
        self.key = value.into();
        self
    }

    /// `left_click`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn left_click(mut self, value: impl crate::IntoNullable<ComputerLeftClickConfig>) -> Self {
        self.left_click = value.into();
        self
    }

    /// `left_click_drag`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn left_click_drag(
        mut self,
        value: impl crate::IntoNullable<ComputerLeftClickDragConfig>,
    ) -> Self {
        self.left_click_drag = value.into();
        self
    }

    /// `left_mouse_down`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn left_mouse_down(
        mut self,
        value: impl crate::IntoNullable<ComputerLeftMouseDownConfig>,
    ) -> Self {
        self.left_mouse_down = value.into();
        self
    }

    /// `left_mouse_up`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn left_mouse_up(
        mut self,
        value: impl crate::IntoNullable<ComputerLeftMouseUpConfig>,
    ) -> Self {
        self.left_mouse_up = value.into();
        self
    }

    /// `middle_click`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn middle_click(
        mut self,
        value: impl crate::IntoNullable<ComputerMiddleClickConfig>,
    ) -> Self {
        self.middle_click = value.into();
        self
    }

    /// `mouse_move`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn mouse_move(mut self, value: impl crate::IntoNullable<ComputerMouseMoveConfig>) -> Self {
        self.mouse_move = value.into();
        self
    }

    /// `right_click`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn right_click(
        mut self,
        value: impl crate::IntoNullable<ComputerRightClickConfig>,
    ) -> Self {
        self.right_click = value.into();
        self
    }

    /// `screenshot`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn screenshot(mut self, value: impl crate::IntoNullable<ComputerScreenshotConfig>) -> Self {
        self.screenshot = value.into();
        self
    }

    /// `scroll`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn scroll(mut self, value: impl crate::IntoNullable<ComputerScrollConfig>) -> Self {
        self.scroll = value.into();
        self
    }

    /// `triple_click`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn triple_click(
        mut self,
        value: impl crate::IntoNullable<ComputerTripleClickConfig>,
    ) -> Self {
        self.triple_click = value.into();
        self
    }

    /// `type`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn type_tool(mut self, value: impl crate::IntoNullable<ComputerTypeConfig>) -> Self {
        self.type_tool = value.into();
        self
    }

    /// `wait`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn wait(mut self, value: impl crate::IntoNullable<ComputerWaitConfig>) -> Self {
        self.wait = value.into();
        self
    }

    /// `zoom`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn zoom(mut self, value: impl crate::IntoNullable<ComputerZoomConfig>) -> Self {
        self.zoom = value.into();
        self
    }
}

impl<T: Into<ComputerToolsetConfigs>> From<T> for Nullable<ComputerToolsetConfigs> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// `triple_click`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct ComputerTripleClickConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl ComputerTripleClickConfig {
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

impl<T: Into<ComputerTripleClickConfig>> From<T> for Nullable<ComputerTripleClickConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Triple-click the left mouse button at the specified (x, y) pixel coordinate, or the current cursor
/// position if `coordinate` is omitted.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct ComputerTripleClickInput {
    /// (x, y): x pixels from the left edge, y pixels from the top edge.
    pub coordinate: Option<Vec<i64>>,
    /// Optional key combination to hold down during this action (e.g. "ctrl", "shift", "ctrl+shift").
    pub text: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`ComputerToolUseBlock::TripleClick`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "triple_click"`, and `"toolset_name": "computer"`.
///
/// [`ComputerToolUseBlock::TripleClick`]: variant@crate::types::messages::ComputerToolUseBlock::TripleClick
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "triple_click"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct ComputerTripleClickToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Triple-click the left mouse button at the specified (x, y) pixel coordinate, or the current cursor
    /// position if `coordinate` is omitted.
    #[wire(lazy)]
    pub input: ComputerTripleClickInput,
    pub(crate) rest: Rest,
}

impl ComputerTripleClickToolUseBlock {
    /// Returns the `name` field. It is normally `triple_click`, but a newer version of the API may send
    /// another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }

    /// Returns the `toolset_name` field. It is normally `computer`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn toolset_name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "toolset_name")
    }
}

/// `type`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct ComputerTypeConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl ComputerTypeConfig {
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

impl<T: Into<ComputerTypeConfig>> From<T> for Nullable<ComputerTypeConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Type a string of text on the keyboard.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct ComputerTypeInput {
    /// The text to type.
    pub text: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`ComputerToolUseBlock::Type`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "type"`, and `"toolset_name": "computer"`.
///
/// [`ComputerToolUseBlock::Type`]: variant@crate::types::messages::ComputerToolUseBlock::Type
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "type"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct ComputerTypeToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Type a string of text on the keyboard.
    #[wire(lazy)]
    pub input: ComputerTypeInput,
    pub(crate) rest: Rest,
}

impl ComputerTypeToolUseBlock {
    /// Returns the `name` field. It is normally `type`, but a newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }

    /// Returns the `toolset_name` field. It is normally `computer`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn toolset_name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "toolset_name")
    }
}

/// `wait`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct ComputerWaitConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl ComputerWaitConfig {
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

impl<T: Into<ComputerWaitConfig>> From<T> for Nullable<ComputerWaitConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Wait for a specified duration.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct ComputerWaitInput {
    /// Duration to wait, in seconds.
    pub duration: i64,
    pub(crate) rest: Rest,
}

/// Carried by the [`ComputerToolUseBlock::Wait`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "wait"`, and `"toolset_name": "computer"`.
///
/// [`ComputerToolUseBlock::Wait`]: variant@crate::types::messages::ComputerToolUseBlock::Wait
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "wait"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct ComputerWaitToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Wait for a specified duration.
    #[wire(lazy)]
    pub input: ComputerWaitInput,
    pub(crate) rest: Rest,
}

impl ComputerWaitToolUseBlock {
    /// Returns the `name` field. It is normally `wait`, but a newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }

    /// Returns the `toolset_name` field. It is normally `computer`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn toolset_name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "toolset_name")
    }
}

/// `zoom`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct ComputerZoomConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl ComputerZoomConfig {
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

impl<T: Into<ComputerZoomConfig>> From<T> for Nullable<ComputerZoomConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Take a screenshot of a rectangular region. Region coordinates are in the full-screenshot space (not
/// physical display pixels). The crop is scaled up to fill the image budget so fine details become legible.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct ComputerZoomInput {
    /// (x0, y0, x1, y1): The region to capture.
    pub region: Vec<i64>,
    pub(crate) rest: Rest,
}

/// Carried by the [`ComputerToolUseBlock::Zoom`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "zoom"`, and `"toolset_name": "computer"`.
///
/// [`ComputerToolUseBlock::Zoom`]: variant@crate::types::messages::ComputerToolUseBlock::Zoom
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "zoom"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct ComputerZoomToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Take a screenshot of a rectangular region. Region coordinates are in the full-screenshot space
    /// (not physical display pixels). The crop is scaled up to fill the image budget so fine details
    /// become legible.
    #[wire(lazy)]
    pub input: ComputerZoomInput,
    pub(crate) rest: Rest,
}

impl ComputerZoomToolUseBlock {
    /// Returns the `name` field. It is normally `zoom`, but a newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }

    /// Returns the `toolset_name` field. It is normally `computer`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn toolset_name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "toolset_name")
    }
}

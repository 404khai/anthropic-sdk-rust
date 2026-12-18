// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// `cursor_position`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(both)]
#[non_exhaustive]
pub struct BetaComputerCursorPositionConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaComputerCursorPositionConfig {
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

impl<T: Into<BetaComputerCursorPositionConfig>> From<T>
    for Nullable<BetaComputerCursorPositionConfig>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Get the current (x, y) pixel coordinate of the cursor.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaComputerCursorPositionInput {
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaComputerToolUseBlock::CursorPosition`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "cursor_position"`, and `"toolset_name": "computer"`.
///
/// [`BetaComputerToolUseBlock::CursorPosition`]: variant@crate::types::beta::messages::BetaComputerToolUseBlock::CursorPosition
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "cursor_position"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct BetaComputerCursorPositionToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Get the current (x, y) pixel coordinate of the cursor.
    #[wire(lazy)]
    pub input: BetaComputerCursorPositionInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaComputerCursorPositionToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaComputerDoubleClickConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaComputerDoubleClickConfig {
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

impl<T: Into<BetaComputerDoubleClickConfig>> From<T> for Nullable<BetaComputerDoubleClickConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Double-click the left mouse button at the specified (x, y) pixel coordinate, or the current cursor
/// position if `coordinate` is omitted.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaComputerDoubleClickInput {
    /// (x, y): x pixels from the left edge, y pixels from the top edge.
    pub coordinate: Option<Vec<i64>>,
    /// Optional key combination to hold down during this action (e.g. "ctrl", "shift", "ctrl+shift").
    pub text: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaComputerToolUseBlock::DoubleClick`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "double_click"`, and `"toolset_name": "computer"`.
///
/// [`BetaComputerToolUseBlock::DoubleClick`]: variant@crate::types::beta::messages::BetaComputerToolUseBlock::DoubleClick
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "double_click"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct BetaComputerDoubleClickToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Double-click the left mouse button at the specified (x, y) pixel coordinate, or the current cursor
    /// position if `coordinate` is omitted.
    #[wire(lazy)]
    pub input: BetaComputerDoubleClickInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaComputerDoubleClickToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaComputerHoldKeyConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaComputerHoldKeyConfig {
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

impl<T: Into<BetaComputerHoldKeyConfig>> From<T> for Nullable<BetaComputerHoldKeyConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Hold down a key or key-combination for a specified duration. Uses the same key syntax as `key`.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaComputerHoldKeyInput {
    /// Duration to hold the key, in seconds.
    pub duration: i64,
    /// The key or key-combination to hold.
    pub text: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaComputerToolUseBlock::HoldKey`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "hold_key"`, and `"toolset_name": "computer"`.
///
/// [`BetaComputerToolUseBlock::HoldKey`]: variant@crate::types::beta::messages::BetaComputerToolUseBlock::HoldKey
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "hold_key"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct BetaComputerHoldKeyToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Hold down a key or key-combination for a specified duration. Uses the same key syntax as `key`.
    #[wire(lazy)]
    pub input: BetaComputerHoldKeyInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaComputerHoldKeyToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaComputerKeyConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaComputerKeyConfig {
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

impl<T: Into<BetaComputerKeyConfig>> From<T> for Nullable<BetaComputerKeyConfig> {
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
pub struct BetaComputerKeyInput {
    /// The key or key-combination to press.
    pub text: String,
    /// Number of times to repeat the key press. Default is 1\.
    pub repeat: Option<i64>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaComputerToolUseBlock::Key`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "key"`, and `"toolset_name": "computer"`.
///
/// [`BetaComputerToolUseBlock::Key`]: variant@crate::types::beta::messages::BetaComputerToolUseBlock::Key
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "key"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct BetaComputerKeyToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Press a key or key-combination on the keyboard. Use "+" to combine modifiers with a key (e.g.
    /// "ctrl+s", "alt+Tab", "ctrl+shift+Escape"). Key names are case-insensitive; common names like "Return",
    /// "Tab", "Escape", "Up", "Down", "Left", "Right", "Home", "End", "Page_Up", "Page_Down", "Delete",
    /// "BackSpace" are supported.
    #[wire(lazy)]
    pub input: BetaComputerKeyInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaComputerKeyToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaComputerLeftClickConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaComputerLeftClickConfig {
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

impl<T: Into<BetaComputerLeftClickConfig>> From<T> for Nullable<BetaComputerLeftClickConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// `left_click_drag`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(both)]
#[non_exhaustive]
pub struct BetaComputerLeftClickDragConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaComputerLeftClickDragConfig {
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

impl<T: Into<BetaComputerLeftClickDragConfig>> From<T>
    for Nullable<BetaComputerLeftClickDragConfig>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Click and drag the cursor from `start_coordinate` to `coordinate`.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaComputerLeftClickDragInput {
    /// (x, y): x pixels from the left edge, y pixels from the top edge.
    pub coordinate: Vec<i64>,
    /// (x, y): x pixels from the left edge, y pixels from the top edge.
    pub start_coordinate: Vec<i64>,
    /// Optional key combination to hold down during this action (e.g. "ctrl", "shift", "ctrl+shift").
    pub text: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaComputerToolUseBlock::LeftClickDrag`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "left_click_drag"`, and `"toolset_name": "computer"`.
///
/// [`BetaComputerToolUseBlock::LeftClickDrag`]: variant@crate::types::beta::messages::BetaComputerToolUseBlock::LeftClickDrag
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "left_click_drag"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct BetaComputerLeftClickDragToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Click and drag the cursor from `start_coordinate` to `coordinate`.
    #[wire(lazy)]
    pub input: BetaComputerLeftClickDragInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaComputerLeftClickDragToolUseBlock {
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
pub struct BetaComputerLeftClickInput {
    /// (x, y): x pixels from the left edge, y pixels from the top edge.
    pub coordinate: Option<Vec<i64>>,
    /// Optional key combination to hold down during this action (e.g. "ctrl", "shift", "ctrl+shift").
    pub text: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaComputerToolUseBlock::LeftClick`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "left_click"`, and `"toolset_name": "computer"`.
///
/// [`BetaComputerToolUseBlock::LeftClick`]: variant@crate::types::beta::messages::BetaComputerToolUseBlock::LeftClick
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "left_click"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct BetaComputerLeftClickToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Click the left mouse button at the specified (x, y) pixel coordinate, or the current cursor position
    /// if `coordinate` is omitted.
    #[wire(lazy)]
    pub input: BetaComputerLeftClickInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaComputerLeftClickToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaComputerLeftMouseDownConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaComputerLeftMouseDownConfig {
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

impl<T: Into<BetaComputerLeftMouseDownConfig>> From<T>
    for Nullable<BetaComputerLeftMouseDownConfig>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Press and hold the left mouse button at the current cursor position.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaComputerLeftMouseDownInput {
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaComputerToolUseBlock::LeftMouseDown`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "left_mouse_down"`, and `"toolset_name": "computer"`.
///
/// [`BetaComputerToolUseBlock::LeftMouseDown`]: variant@crate::types::beta::messages::BetaComputerToolUseBlock::LeftMouseDown
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "left_mouse_down"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct BetaComputerLeftMouseDownToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Press and hold the left mouse button at the current cursor position.
    #[wire(lazy)]
    pub input: BetaComputerLeftMouseDownInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaComputerLeftMouseDownToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaComputerLeftMouseUpConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaComputerLeftMouseUpConfig {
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

impl<T: Into<BetaComputerLeftMouseUpConfig>> From<T> for Nullable<BetaComputerLeftMouseUpConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Release the left mouse button.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaComputerLeftMouseUpInput {
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaComputerToolUseBlock::LeftMouseUp`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "left_mouse_up"`, and `"toolset_name": "computer"`.
///
/// [`BetaComputerToolUseBlock::LeftMouseUp`]: variant@crate::types::beta::messages::BetaComputerToolUseBlock::LeftMouseUp
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "left_mouse_up"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct BetaComputerLeftMouseUpToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Release the left mouse button.
    #[wire(lazy)]
    pub input: BetaComputerLeftMouseUpInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaComputerLeftMouseUpToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaComputerMiddleClickConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaComputerMiddleClickConfig {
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

impl<T: Into<BetaComputerMiddleClickConfig>> From<T> for Nullable<BetaComputerMiddleClickConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Click the middle mouse button at the specified (x, y) pixel coordinate, or the current cursor position
/// if `coordinate` is omitted.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaComputerMiddleClickInput {
    /// (x, y): x pixels from the left edge, y pixels from the top edge.
    pub coordinate: Option<Vec<i64>>,
    /// Optional key combination to hold down during this action (e.g. "ctrl", "shift", "ctrl+shift").
    pub text: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaComputerToolUseBlock::MiddleClick`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "middle_click"`, and `"toolset_name": "computer"`.
///
/// [`BetaComputerToolUseBlock::MiddleClick`]: variant@crate::types::beta::messages::BetaComputerToolUseBlock::MiddleClick
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "middle_click"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct BetaComputerMiddleClickToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Click the middle mouse button at the specified (x, y) pixel coordinate, or the current cursor
    /// position if `coordinate` is omitted.
    #[wire(lazy)]
    pub input: BetaComputerMiddleClickInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaComputerMiddleClickToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaComputerMouseMoveConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaComputerMouseMoveConfig {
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

impl<T: Into<BetaComputerMouseMoveConfig>> From<T> for Nullable<BetaComputerMouseMoveConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Move the cursor to a specified (x, y) pixel coordinate. Use this ONLY to hover without clicking; otherwise
/// use a click action directly.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaComputerMouseMoveInput {
    /// (x, y): x pixels from the left edge, y pixels from the top edge.
    pub coordinate: Vec<i64>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaComputerToolUseBlock::MouseMove`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "mouse_move"`, and `"toolset_name": "computer"`.
///
/// [`BetaComputerToolUseBlock::MouseMove`]: variant@crate::types::beta::messages::BetaComputerToolUseBlock::MouseMove
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "mouse_move"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct BetaComputerMouseMoveToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Move the cursor to a specified (x, y) pixel coordinate. Use this ONLY to hover without clicking;
    /// otherwise use a click action directly.
    #[wire(lazy)]
    pub input: BetaComputerMouseMoveInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaComputerMouseMoveToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaComputerRightClickConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaComputerRightClickConfig {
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

impl<T: Into<BetaComputerRightClickConfig>> From<T> for Nullable<BetaComputerRightClickConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Click the right mouse button at the specified (x, y) pixel coordinate, or the current cursor position
/// if `coordinate` is omitted.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaComputerRightClickInput {
    /// (x, y): x pixels from the left edge, y pixels from the top edge.
    pub coordinate: Option<Vec<i64>>,
    /// Optional key combination to hold down during this action (e.g. "ctrl", "shift", "ctrl+shift").
    pub text: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaComputerToolUseBlock::RightClick`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "right_click"`, and `"toolset_name": "computer"`.
///
/// [`BetaComputerToolUseBlock::RightClick`]: variant@crate::types::beta::messages::BetaComputerToolUseBlock::RightClick
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "right_click"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct BetaComputerRightClickToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Click the right mouse button at the specified (x, y) pixel coordinate, or the current cursor
    /// position if `coordinate` is omitted.
    #[wire(lazy)]
    pub input: BetaComputerRightClickInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaComputerRightClickToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaComputerScreenshotConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaComputerScreenshotConfig {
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

impl<T: Into<BetaComputerScreenshotConfig>> From<T> for Nullable<BetaComputerScreenshotConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Take a screenshot of the screen.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaComputerScreenshotInput {
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaComputerToolUseBlock::Screenshot`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "screenshot"`, and `"toolset_name": "computer"`.
///
/// [`BetaComputerToolUseBlock::Screenshot`]: variant@crate::types::beta::messages::BetaComputerToolUseBlock::Screenshot
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "screenshot"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct BetaComputerScreenshotToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Take a screenshot of the screen.
    #[wire(lazy)]
    pub input: BetaComputerScreenshotInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaComputerScreenshotToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaComputerScrollConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaComputerScrollConfig {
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

impl<T: Into<BetaComputerScrollConfig>> From<T> for Nullable<BetaComputerScrollConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// The type of the [`BetaComputerScrollInput::scroll_direction`] field.
///
/// [`BetaComputerScrollInput::scroll_direction`]: field@crate::types::beta::messages::BetaComputerScrollInput::scroll_direction
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaComputerScrollDirection {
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

impl BetaComputerScrollDirection {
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

impl TryFrom<&str> for BetaComputerScrollDirection {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaComputerScrollDirection {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaComputerScrollDirection {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaComputerScrollDirection {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaComputerScrollDirection {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaComputerScrollDirection {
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
pub struct BetaComputerScrollInput {
    /// Number of 'clicks' of the scroll wheel.
    pub scroll_amount: i64,
    /// The `scroll_direction` field.
    pub scroll_direction: BetaComputerScrollDirection,
    /// (x, y): x pixels from the left edge, y pixels from the top edge.
    pub coordinate: Option<Vec<i64>>,
    /// Optional key combination to hold down during this action (e.g. "ctrl", "shift", "ctrl+shift").
    pub text: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaComputerToolUseBlock::Scroll`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "scroll"`, and `"toolset_name": "computer"`.
///
/// [`BetaComputerToolUseBlock::Scroll`]: variant@crate::types::beta::messages::BetaComputerToolUseBlock::Scroll
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "scroll"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct BetaComputerScrollToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Scroll the screen at the specified (x, y) pixel coordinate, or the current cursor position if
    /// `coordinate` is omitted. Do NOT use PageUp/PageDown to scroll.
    #[wire(lazy)]
    pub input: BetaComputerScrollInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaComputerScrollToolUseBlock {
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

/// Carried by the [`BetaToolsetToolUseBlock::ComputerToolUse`] variant.
///
/// [`BetaToolsetToolUseBlock::ComputerToolUse`]: variant@crate::types::beta::messages::BetaToolsetToolUseBlock::ComputerToolUse
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "name")]
#[non_exhaustive]
pub enum BetaComputerToolUseBlock {
    /// `"name": "key"`
    #[wire("key")]
    Key(BetaComputerKeyToolUseBlock),
    /// `"name": "hold_key"`
    #[wire("hold_key")]
    HoldKey(BetaComputerHoldKeyToolUseBlock),
    /// `"name": "type"`
    #[wire("type")]
    Type(BetaComputerTypeToolUseBlock),
    /// `"name": "cursor_position"`
    #[wire("cursor_position")]
    CursorPosition(BetaComputerCursorPositionToolUseBlock),
    /// `"name": "mouse_move"`
    #[wire("mouse_move")]
    MouseMove(BetaComputerMouseMoveToolUseBlock),
    /// `"name": "left_mouse_down"`
    #[wire("left_mouse_down")]
    LeftMouseDown(BetaComputerLeftMouseDownToolUseBlock),
    /// `"name": "left_mouse_up"`
    #[wire("left_mouse_up")]
    LeftMouseUp(BetaComputerLeftMouseUpToolUseBlock),
    /// `"name": "left_click"`
    #[wire("left_click")]
    LeftClick(BetaComputerLeftClickToolUseBlock),
    /// `"name": "left_click_drag"`
    #[wire("left_click_drag")]
    LeftClickDrag(BetaComputerLeftClickDragToolUseBlock),
    /// `"name": "right_click"`
    #[wire("right_click")]
    RightClick(BetaComputerRightClickToolUseBlock),
    /// `"name": "middle_click"`
    #[wire("middle_click")]
    MiddleClick(BetaComputerMiddleClickToolUseBlock),
    /// `"name": "double_click"`
    #[wire("double_click")]
    DoubleClick(BetaComputerDoubleClickToolUseBlock),
    /// `"name": "triple_click"`
    #[wire("triple_click")]
    TripleClick(BetaComputerTripleClickToolUseBlock),
    /// `"name": "scroll"`
    #[wire("scroll")]
    Scroll(BetaComputerScrollToolUseBlock),
    /// `"name": "wait"`
    #[wire("wait")]
    Wait(BetaComputerWaitToolUseBlock),
    /// `"name": "screenshot"`
    #[wire("screenshot")]
    Screenshot(BetaComputerScreenshotToolUseBlock),
    /// `"name": "zoom"`
    #[wire("zoom")]
    Zoom(BetaComputerZoomToolUseBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaComputerToolUseBlock {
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
    pub fn caller(&self) -> Option<Cow<'_, BetaToolUseCaller>> {
        match self {
            Self::Key(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::HoldKey(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::Type(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::CursorPosition(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::MouseMove(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::LeftMouseDown(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::LeftMouseUp(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::LeftClick(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::LeftClickDrag(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::RightClick(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::MiddleClick(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::DoubleClick(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::TripleClick(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::Scroll(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::Wait(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::Screenshot(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::Zoom(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["caller"]).map(Cow::Owned)
            }
        }
    }
}

impl From<BetaComputerKeyToolUseBlock> for BetaComputerToolUseBlock {
    #[inline]
    fn from(value: BetaComputerKeyToolUseBlock) -> Self {
        Self::Key(value)
    }
}

impl From<BetaComputerHoldKeyToolUseBlock> for BetaComputerToolUseBlock {
    #[inline]
    fn from(value: BetaComputerHoldKeyToolUseBlock) -> Self {
        Self::HoldKey(value)
    }
}

impl From<BetaComputerTypeToolUseBlock> for BetaComputerToolUseBlock {
    #[inline]
    fn from(value: BetaComputerTypeToolUseBlock) -> Self {
        Self::Type(value)
    }
}

impl From<BetaComputerCursorPositionToolUseBlock> for BetaComputerToolUseBlock {
    #[inline]
    fn from(value: BetaComputerCursorPositionToolUseBlock) -> Self {
        Self::CursorPosition(value)
    }
}

impl From<BetaComputerMouseMoveToolUseBlock> for BetaComputerToolUseBlock {
    #[inline]
    fn from(value: BetaComputerMouseMoveToolUseBlock) -> Self {
        Self::MouseMove(value)
    }
}

impl From<BetaComputerLeftMouseDownToolUseBlock> for BetaComputerToolUseBlock {
    #[inline]
    fn from(value: BetaComputerLeftMouseDownToolUseBlock) -> Self {
        Self::LeftMouseDown(value)
    }
}

impl From<BetaComputerLeftMouseUpToolUseBlock> for BetaComputerToolUseBlock {
    #[inline]
    fn from(value: BetaComputerLeftMouseUpToolUseBlock) -> Self {
        Self::LeftMouseUp(value)
    }
}

impl From<BetaComputerLeftClickToolUseBlock> for BetaComputerToolUseBlock {
    #[inline]
    fn from(value: BetaComputerLeftClickToolUseBlock) -> Self {
        Self::LeftClick(value)
    }
}

impl From<BetaComputerLeftClickDragToolUseBlock> for BetaComputerToolUseBlock {
    #[inline]
    fn from(value: BetaComputerLeftClickDragToolUseBlock) -> Self {
        Self::LeftClickDrag(value)
    }
}

impl From<BetaComputerRightClickToolUseBlock> for BetaComputerToolUseBlock {
    #[inline]
    fn from(value: BetaComputerRightClickToolUseBlock) -> Self {
        Self::RightClick(value)
    }
}

impl From<BetaComputerMiddleClickToolUseBlock> for BetaComputerToolUseBlock {
    #[inline]
    fn from(value: BetaComputerMiddleClickToolUseBlock) -> Self {
        Self::MiddleClick(value)
    }
}

impl From<BetaComputerDoubleClickToolUseBlock> for BetaComputerToolUseBlock {
    #[inline]
    fn from(value: BetaComputerDoubleClickToolUseBlock) -> Self {
        Self::DoubleClick(value)
    }
}

impl From<BetaComputerTripleClickToolUseBlock> for BetaComputerToolUseBlock {
    #[inline]
    fn from(value: BetaComputerTripleClickToolUseBlock) -> Self {
        Self::TripleClick(value)
    }
}

impl From<BetaComputerScrollToolUseBlock> for BetaComputerToolUseBlock {
    #[inline]
    fn from(value: BetaComputerScrollToolUseBlock) -> Self {
        Self::Scroll(value)
    }
}

impl From<BetaComputerWaitToolUseBlock> for BetaComputerToolUseBlock {
    #[inline]
    fn from(value: BetaComputerWaitToolUseBlock) -> Self {
        Self::Wait(value)
    }
}

impl From<BetaComputerScreenshotToolUseBlock> for BetaComputerToolUseBlock {
    #[inline]
    fn from(value: BetaComputerScreenshotToolUseBlock) -> Self {
        Self::Screenshot(value)
    }
}

impl From<BetaComputerZoomToolUseBlock> for BetaComputerToolUseBlock {
    #[inline]
    fn from(value: BetaComputerZoomToolUseBlock) -> Self {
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
#[wire(both, tag = "computer_toolset_20260801")]
#[non_exhaustive]
pub struct BetaComputerToolset20260801 {
    /// Create a cache control breakpoint at this content block.
    #[wire(lazy)]
    pub cache_control: Nullable<BetaCacheControl>,
    /// Sparse per-member overrides, keyed by member name. Absent, null, and {} are equivalent; a member's
    /// defaults apply wherever its key is absent.
    #[wire(lazy)]
    pub configs: Nullable<BetaComputerToolsetConfigs>,
    pub(crate) rest: Rest,
}

impl BetaComputerToolset20260801 {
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
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }

    /// Sparse per-member overrides, keyed by member name. Absent, null, and {} are equivalent; a member's
    /// defaults apply wherever its key is absent.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn configs(mut self, value: impl crate::IntoNullable<BetaComputerToolsetConfigs>) -> Self {
        self.configs = value.into();
        self
    }
}

/// Per-member configuration for `computer_toolset_20260801`: one optional field per member tool, keyed
/// by the member name — the same name the member's `tool_use` blocks carry. Every member is an accepted
/// key, and a member's defaults apply wherever its key is absent. Unknown keys are rejected: the field
/// set is this toolset version's complete member set.
#[derive(Clone, Default, Object)]
#[wire(both)]
#[non_exhaustive]
pub struct BetaComputerToolsetConfigs {
    /// `cursor_position`'s config overrides.
    #[wire(lazy)]
    pub cursor_position: Nullable<BetaComputerCursorPositionConfig>,
    /// `double_click`'s config overrides.
    #[wire(lazy)]
    pub double_click: Nullable<BetaComputerDoubleClickConfig>,
    /// `hold_key`'s config overrides.
    #[wire(lazy)]
    pub hold_key: Nullable<BetaComputerHoldKeyConfig>,
    /// `key`'s config overrides.
    #[wire(lazy)]
    pub key: Nullable<BetaComputerKeyConfig>,
    /// `left_click`'s config overrides.
    #[wire(lazy)]
    pub left_click: Nullable<BetaComputerLeftClickConfig>,
    /// `left_click_drag`'s config overrides.
    #[wire(lazy)]
    pub left_click_drag: Nullable<BetaComputerLeftClickDragConfig>,
    /// `left_mouse_down`'s config overrides.
    #[wire(lazy)]
    pub left_mouse_down: Nullable<BetaComputerLeftMouseDownConfig>,
    /// `left_mouse_up`'s config overrides.
    #[wire(lazy)]
    pub left_mouse_up: Nullable<BetaComputerLeftMouseUpConfig>,
    /// `middle_click`'s config overrides.
    #[wire(lazy)]
    pub middle_click: Nullable<BetaComputerMiddleClickConfig>,
    /// `mouse_move`'s config overrides.
    #[wire(lazy)]
    pub mouse_move: Nullable<BetaComputerMouseMoveConfig>,
    /// `right_click`'s config overrides.
    #[wire(lazy)]
    pub right_click: Nullable<BetaComputerRightClickConfig>,
    /// `screenshot`'s config overrides.
    #[wire(lazy)]
    pub screenshot: Nullable<BetaComputerScreenshotConfig>,
    /// `scroll`'s config overrides.
    #[wire(lazy)]
    pub scroll: Nullable<BetaComputerScrollConfig>,
    /// `triple_click`'s config overrides.
    #[wire(lazy)]
    pub triple_click: Nullable<BetaComputerTripleClickConfig>,
    /// `type`'s config overrides.
    #[wire(rename = "type", lazy)]
    pub type_tool: Nullable<BetaComputerTypeConfig>,
    /// `wait`'s config overrides.
    #[wire(lazy)]
    pub wait: Nullable<BetaComputerWaitConfig>,
    /// `zoom`'s config overrides.
    #[wire(lazy)]
    pub zoom: Nullable<BetaComputerZoomConfig>,
    pub(crate) rest: Rest,
}

impl BetaComputerToolsetConfigs {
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
        value: impl crate::IntoNullable<BetaComputerCursorPositionConfig>,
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
        value: impl crate::IntoNullable<BetaComputerDoubleClickConfig>,
    ) -> Self {
        self.double_click = value.into();
        self
    }

    /// `hold_key`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn hold_key(mut self, value: impl crate::IntoNullable<BetaComputerHoldKeyConfig>) -> Self {
        self.hold_key = value.into();
        self
    }

    /// `key`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn key(mut self, value: impl crate::IntoNullable<BetaComputerKeyConfig>) -> Self {
        self.key = value.into();
        self
    }

    /// `left_click`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn left_click(
        mut self,
        value: impl crate::IntoNullable<BetaComputerLeftClickConfig>,
    ) -> Self {
        self.left_click = value.into();
        self
    }

    /// `left_click_drag`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn left_click_drag(
        mut self,
        value: impl crate::IntoNullable<BetaComputerLeftClickDragConfig>,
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
        value: impl crate::IntoNullable<BetaComputerLeftMouseDownConfig>,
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
        value: impl crate::IntoNullable<BetaComputerLeftMouseUpConfig>,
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
        value: impl crate::IntoNullable<BetaComputerMiddleClickConfig>,
    ) -> Self {
        self.middle_click = value.into();
        self
    }

    /// `mouse_move`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn mouse_move(
        mut self,
        value: impl crate::IntoNullable<BetaComputerMouseMoveConfig>,
    ) -> Self {
        self.mouse_move = value.into();
        self
    }

    /// `right_click`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn right_click(
        mut self,
        value: impl crate::IntoNullable<BetaComputerRightClickConfig>,
    ) -> Self {
        self.right_click = value.into();
        self
    }

    /// `screenshot`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn screenshot(
        mut self,
        value: impl crate::IntoNullable<BetaComputerScreenshotConfig>,
    ) -> Self {
        self.screenshot = value.into();
        self
    }

    /// `scroll`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn scroll(mut self, value: impl crate::IntoNullable<BetaComputerScrollConfig>) -> Self {
        self.scroll = value.into();
        self
    }

    /// `triple_click`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn triple_click(
        mut self,
        value: impl crate::IntoNullable<BetaComputerTripleClickConfig>,
    ) -> Self {
        self.triple_click = value.into();
        self
    }

    /// `type`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn type_tool(mut self, value: impl crate::IntoNullable<BetaComputerTypeConfig>) -> Self {
        self.type_tool = value.into();
        self
    }

    /// `wait`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn wait(mut self, value: impl crate::IntoNullable<BetaComputerWaitConfig>) -> Self {
        self.wait = value.into();
        self
    }

    /// `zoom`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn zoom(mut self, value: impl crate::IntoNullable<BetaComputerZoomConfig>) -> Self {
        self.zoom = value.into();
        self
    }
}

impl<T: Into<BetaComputerToolsetConfigs>> From<T> for Nullable<BetaComputerToolsetConfigs> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// `triple_click`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(both)]
#[non_exhaustive]
pub struct BetaComputerTripleClickConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaComputerTripleClickConfig {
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

impl<T: Into<BetaComputerTripleClickConfig>> From<T> for Nullable<BetaComputerTripleClickConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Triple-click the left mouse button at the specified (x, y) pixel coordinate, or the current cursor
/// position if `coordinate` is omitted.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaComputerTripleClickInput {
    /// (x, y): x pixels from the left edge, y pixels from the top edge.
    pub coordinate: Option<Vec<i64>>,
    /// Optional key combination to hold down during this action (e.g. "ctrl", "shift", "ctrl+shift").
    pub text: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaComputerToolUseBlock::TripleClick`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "triple_click"`, and `"toolset_name": "computer"`.
///
/// [`BetaComputerToolUseBlock::TripleClick`]: variant@crate::types::beta::messages::BetaComputerToolUseBlock::TripleClick
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "triple_click"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct BetaComputerTripleClickToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Triple-click the left mouse button at the specified (x, y) pixel coordinate, or the current cursor
    /// position if `coordinate` is omitted.
    #[wire(lazy)]
    pub input: BetaComputerTripleClickInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaComputerTripleClickToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaComputerTypeConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaComputerTypeConfig {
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

impl<T: Into<BetaComputerTypeConfig>> From<T> for Nullable<BetaComputerTypeConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Type a string of text on the keyboard.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaComputerTypeInput {
    /// The text to type.
    pub text: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaComputerToolUseBlock::Type`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "type"`, and `"toolset_name": "computer"`.
///
/// [`BetaComputerToolUseBlock::Type`]: variant@crate::types::beta::messages::BetaComputerToolUseBlock::Type
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "type"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct BetaComputerTypeToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Type a string of text on the keyboard.
    #[wire(lazy)]
    pub input: BetaComputerTypeInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaComputerTypeToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaComputerWaitConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaComputerWaitConfig {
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

impl<T: Into<BetaComputerWaitConfig>> From<T> for Nullable<BetaComputerWaitConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Wait for a specified duration.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaComputerWaitInput {
    /// Duration to wait, in seconds.
    pub duration: i64,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaComputerToolUseBlock::Wait`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "wait"`, and `"toolset_name": "computer"`.
///
/// [`BetaComputerToolUseBlock::Wait`]: variant@crate::types::beta::messages::BetaComputerToolUseBlock::Wait
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "wait"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct BetaComputerWaitToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Wait for a specified duration.
    #[wire(lazy)]
    pub input: BetaComputerWaitInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaComputerWaitToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaComputerZoomConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaComputerZoomConfig {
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

impl<T: Into<BetaComputerZoomConfig>> From<T> for Nullable<BetaComputerZoomConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Take a screenshot of a rectangular region. Region coordinates are in the full-screenshot space (not
/// physical display pixels). The crop is scaled up to fill the image budget so fine details become legible.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaComputerZoomInput {
    /// (x0, y0, x1, y1): The region to capture.
    pub region: Vec<i64>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaComputerToolUseBlock::Zoom`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "zoom"`, and `"toolset_name": "computer"`.
///
/// [`BetaComputerToolUseBlock::Zoom`]: variant@crate::types::beta::messages::BetaComputerToolUseBlock::Zoom
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "zoom"), constant("toolset_name" = "computer"))]
#[non_exhaustive]
pub struct BetaComputerZoomToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Take a screenshot of a rectangular region. Region coordinates are in the full-screenshot space
    /// (not physical display pixels). The crop is scaled up to fill the image budget so fine details
    /// become legible.
    #[wire(lazy)]
    pub input: BetaComputerZoomInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaComputerZoomToolUseBlock {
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

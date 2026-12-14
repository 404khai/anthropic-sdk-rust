// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Where to act: either a viewport coordinate or an element reference.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BrowserClickTarget {
    /// A point in the browser viewport, in viewport pixels (the same frame as a full-viewport screenshot).
    ///
    /// `"type": "coordinate"`
    #[wire("coordinate")]
    Coordinate(BrowserCoordinateTarget),
    /// An element on the page, identified by a reference from a prior `read_page` or `find` result.
    /// References are scoped to the tab that produced them and become stale after navigation or a major re-render.
    ///
    /// `"type": "ref"`
    #[wire("ref", no_getter)]
    Ref(BrowserRefTarget),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BrowserClickTarget {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Coordinate(_) => "coordinate",
            Self::Ref(_) => "ref",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BrowserCoordinateTarget> for BrowserClickTarget {
    #[inline]
    fn from(value: BrowserCoordinateTarget) -> Self {
        Self::Coordinate(value)
    }
}

impl From<BrowserRefTarget> for BrowserClickTarget {
    #[inline]
    fn from(value: BrowserRefTarget) -> Self {
        Self::Ref(value)
    }
}

/// `close_tab`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserCloseTabConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserCloseTabConfig {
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

impl<T: Into<BrowserCloseTabConfig>> From<T> for Nullable<BrowserCloseTabConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Close the tab with the given tab_id.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserCloseTabInput {
    /// The tab to close.
    pub tab_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::CloseTab`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "close_tab"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::CloseTab`]: variant@crate::types::messages::BrowserToolUseBlock::CloseTab
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "close_tab"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserCloseTabToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Close the tab with the given tab_id.
    #[wire(lazy)]
    pub input: BrowserCloseTabInput,
    pub(crate) rest: Rest,
}

impl BrowserCloseTabToolUseBlock {
    /// Returns the `name` field. It is normally `close_tab`, but a newer version of the API may send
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

/// A point in the browser viewport, in viewport pixels (the same frame as a full-viewport screenshot).
///
/// On the wire: a JSON object with `"type": "coordinate"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "coordinate")]
#[non_exhaustive]
pub struct BrowserCoordinateTarget {
    /// Pixels from the left edge of the viewport.
    pub x: i64,
    /// Pixels from the top edge of the viewport.
    pub y: i64,
    pub(crate) rest: Rest,
}

/// `double_click`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserDoubleClickConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserDoubleClickConfig {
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

impl<T: Into<BrowserDoubleClickConfig>> From<T> for Nullable<BrowserDoubleClickConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Double left-click at a viewport coordinate or on an element by reference.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserDoubleClickInput {
    /// Where to act: either a viewport coordinate or an element reference.
    #[wire(lazy)]
    pub target: BrowserClickTarget,
    /// Optional modifier key chord to hold for the duration of this action (e.g. "shift", "ctrl+shift", "cmd+alt").
    pub modifiers: Option<String>,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::DoubleClick`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "double_click"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::DoubleClick`]: variant@crate::types::messages::BrowserToolUseBlock::DoubleClick
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "double_click"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserDoubleClickToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Double left-click at a viewport coordinate or on an element by reference.
    #[wire(lazy)]
    pub input: BrowserDoubleClickInput,
    pub(crate) rest: Rest,
}

impl BrowserDoubleClickToolUseBlock {
    /// Returns the `name` field. It is normally `double_click`, but a newer version of the API may send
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

/// `file_upload`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserFileUploadConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserFileUploadConfig {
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

impl<T: Into<BrowserFileUploadConfig>> From<T> for Nullable<BrowserFileUploadConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Set the value of a file-input element to one or more files. The target must be an element reference;
/// at least one of paths or document_ids is required.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserFileUploadInput {
    /// An element on the page, identified by a reference from a prior `read_page` or `find` result.
    /// References are scoped to the tab that produced them and become stale after navigation or a major re-render.
    #[wire(lazy)]
    pub target: BrowserRefTarget,
    /// References to files the harness has staged, for deployments where the browser executor cannot
    /// read the caller's filesystem.
    pub document_ids: Option<Vec<String>>,
    /// File paths on the browser executor's filesystem.
    pub paths: Option<Vec<String>>,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::FileUpload`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "file_upload"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::FileUpload`]: variant@crate::types::messages::BrowserToolUseBlock::FileUpload
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "file_upload"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserFileUploadToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Set the value of a file-input element to one or more files. The target must be an element reference;
    /// at least one of paths or document_ids is required.
    #[wire(lazy)]
    pub input: BrowserFileUploadInput,
    pub(crate) rest: Rest,
}

impl BrowserFileUploadToolUseBlock {
    /// Returns the `name` field. It is normally `file_upload`, but a newer version of the API may send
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

/// `find`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserFindConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserFindConfig {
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

impl<T: Into<BrowserFindConfig>> From<T> for Nullable<BrowserFindConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Find elements matching a natural-language description (e.g. "search bar", "add to cart button") and
/// return up to 20 matches with element references.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserFindInput {
    /// Natural-language description of the element(s) to find.
    pub query: String,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::Find`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "find"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::Find`]: variant@crate::types::messages::BrowserToolUseBlock::Find
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "find"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserFindToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Find elements matching a natural-language description (e.g. "search bar", "add to cart button")
    /// and return up to 20 matches with element references.
    #[wire(lazy)]
    pub input: BrowserFindInput,
    pub(crate) rest: Rest,
}

impl BrowserFindToolUseBlock {
    /// Returns the `name` field. It is normally `find`, but a newer version of the API may send another value.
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

/// `get_page_text`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserGetPageTextConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserGetPageTextConfig {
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

impl<T: Into<BrowserGetPageTextConfig>> From<T> for Nullable<BrowserGetPageTextConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Return the page's visible text content as plain text, prioritizing article content. Suited to articles,
/// documentation, and other text-heavy pages.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserGetPageTextInput {
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::GetPageText`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "get_page_text"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::GetPageText`]: variant@crate::types::messages::BrowserToolUseBlock::GetPageText
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "get_page_text"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserGetPageTextToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Return the page's visible text content as plain text, prioritizing article content. Suited to
    /// articles, documentation, and other text-heavy pages.
    #[wire(lazy)]
    pub input: BrowserGetPageTextInput,
    pub(crate) rest: Rest,
}

impl BrowserGetPageTextToolUseBlock {
    /// Returns the `name` field. It is normally `get_page_text`, but a newer version of the API may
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

/// `hold_key`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserHoldKeyConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserHoldKeyConfig {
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

impl<T: Into<BrowserHoldKeyConfig>> From<T> for Nullable<BrowserHoldKeyConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Hold a key or key chord down for a duration, then release it. Uses the same key names and "+" chord
/// syntax as the key action.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserHoldKeyInput {
    /// Seconds to hold the key down (maximum 30).
    pub duration: f64,
    /// The key or chord to hold.
    pub text: String,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::HoldKey`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "hold_key"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::HoldKey`]: variant@crate::types::messages::BrowserToolUseBlock::HoldKey
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "hold_key"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserHoldKeyToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Hold a key or key chord down for a duration, then release it. Uses the same key names and "+"
    /// chord syntax as the key action.
    #[wire(lazy)]
    pub input: BrowserHoldKeyInput,
    pub(crate) rest: Rest,
}

impl BrowserHoldKeyToolUseBlock {
    /// Returns the `name` field. It is normally `hold_key`, but a newer version of the API may send another value.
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

/// `hover`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserHoverConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserHoverConfig {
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

impl<T: Into<BrowserHoverConfig>> From<T> for Nullable<BrowserHoverConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Move the cursor to a coordinate or element without clicking.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserHoverInput {
    /// Where to act: either a viewport coordinate or an element reference.
    #[wire(lazy)]
    pub target: BrowserClickTarget,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::Hover`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "hover"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::Hover`]: variant@crate::types::messages::BrowserToolUseBlock::Hover
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "hover"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserHoverToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Move the cursor to a coordinate or element without clicking.
    #[wire(lazy)]
    pub input: BrowserHoverInput,
    pub(crate) rest: Rest,
}

impl BrowserHoverToolUseBlock {
    /// Returns the `name` field. It is normally `hover`, but a newer version of the API may send another value.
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

/// `javascript_exec`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserJavaScriptExecConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserJavaScriptExecConfig {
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

impl<T: Into<BrowserJavaScriptExecConfig>> From<T> for Nullable<BrowserJavaScriptExecConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Execute JavaScript in the page context and return the value of the last expression. The code runs
/// with access to the DOM, `window`, and page variables. Write the expression you want evaluated — do
/// NOT use `return`.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserJavaScriptExecInput {
    /// JavaScript to execute in the page context.
    pub text: String,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::JavaScriptExec`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "javascript_exec"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::JavaScriptExec`]: variant@crate::types::messages::BrowserToolUseBlock::JavaScriptExec
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "javascript_exec"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserJavaScriptExecToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Execute JavaScript in the page context and return the value of the last expression. The code
    /// runs with access to the DOM, `window`, and page variables. Write the expression you want evaluated
    /// — do NOT use `return`.
    #[wire(lazy)]
    pub input: BrowserJavaScriptExecInput,
    pub(crate) rest: Rest,
}

impl BrowserJavaScriptExecToolUseBlock {
    /// Returns the `name` field. It is normally `javascript_exec`, but a newer version of the API may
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

/// `key`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserKeyConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserKeyConfig {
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

impl<T: Into<BrowserKeyConfig>> From<T> for Nullable<BrowserKeyConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Press a key or key chord. Use "+" to combine modifiers with a key (e.g. "ctrl+a", "cmd+shift+p") and
/// space to sequence presses (e.g. "Backspace Backspace Delete"). Common names like "Return", "Tab",
/// "Escape", "BackSpace" are supported.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserKeyInput {
    /// The key, chord, or space-separated sequence to press.
    pub text: String,
    /// Number of times to repeat. Default 1\.
    pub repeat: Option<i64>,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::Key`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "key"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::Key`]: variant@crate::types::messages::BrowserToolUseBlock::Key
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "key"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserKeyToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Press a key or key chord. Use "+" to combine modifiers with a key (e.g. "ctrl+a", "cmd+shift+p")
    /// and space to sequence presses (e.g. "Backspace Backspace Delete"). Common names like "Return",
    /// "Tab", "Escape", "BackSpace" are supported.
    #[wire(lazy)]
    pub input: BrowserKeyInput,
    pub(crate) rest: Rest,
}

impl BrowserKeyToolUseBlock {
    /// Returns the `name` field. It is normally `key`, but a newer version of the API may send another value.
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

/// `list_tabs`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserListTabsConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserListTabsConfig {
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

impl<T: Into<BrowserListTabsConfig>> From<T> for Nullable<BrowserListTabsConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// List all open tabs with each tab's tab_id, title, and URL.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserListTabsInput {
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::ListTabs`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "list_tabs"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::ListTabs`]: variant@crate::types::messages::BrowserToolUseBlock::ListTabs
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "list_tabs"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserListTabsToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// List all open tabs with each tab's tab_id, title, and URL.
    #[wire(lazy)]
    pub input: BrowserListTabsInput,
    pub(crate) rest: Rest,
}

impl BrowserListTabsToolUseBlock {
    /// Returns the `name` field. It is normally `list_tabs`, but a newer version of the API may send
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

/// `middle_click`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserMiddleClickConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserMiddleClickConfig {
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

impl<T: Into<BrowserMiddleClickConfig>> From<T> for Nullable<BrowserMiddleClickConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Middle-click at a viewport coordinate or on an element by reference.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserMiddleClickInput {
    /// Where to act: either a viewport coordinate or an element reference.
    #[wire(lazy)]
    pub target: BrowserClickTarget,
    /// Optional modifier key chord to hold for the duration of this action (e.g. "shift", "ctrl+shift", "cmd+alt").
    pub modifiers: Option<String>,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::MiddleClick`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "middle_click"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::MiddleClick`]: variant@crate::types::messages::BrowserToolUseBlock::MiddleClick
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "middle_click"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserMiddleClickToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Middle-click at a viewport coordinate or on an element by reference.
    #[wire(lazy)]
    pub input: BrowserMiddleClickInput,
    pub(crate) rest: Rest,
}

impl BrowserMiddleClickToolUseBlock {
    /// Returns the `name` field. It is normally `middle_click`, but a newer version of the API may send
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

/// `mouse_move`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserMouseMoveConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserMouseMoveConfig {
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

impl<T: Into<BrowserMouseMoveConfig>> From<T> for Nullable<BrowserMouseMoveConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Move the pointer to a viewport coordinate without clicking.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserMouseMoveInput {
    /// A point in the browser viewport, in viewport pixels (the same frame as a full-viewport screenshot).
    #[wire(lazy)]
    pub target: BrowserCoordinateTarget,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::MouseMove`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "mouse_move"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::MouseMove`]: variant@crate::types::messages::BrowserToolUseBlock::MouseMove
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "mouse_move"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserMouseMoveToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Move the pointer to a viewport coordinate without clicking.
    #[wire(lazy)]
    pub input: BrowserMouseMoveInput,
    pub(crate) rest: Rest,
}

impl BrowserMouseMoveToolUseBlock {
    /// Returns the `name` field. It is normally `mouse_move`, but a newer version of the API may send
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

/// `navigate`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserNavigateConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserNavigateConfig {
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

impl<T: Into<BrowserNavigateConfig>> From<T> for Nullable<BrowserNavigateConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Navigate to a URL, or go back/forward/reload in history. The protocol may be omitted (defaults to https://).
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserNavigateInput {
    /// The URL to navigate to, or "back" / "forward" / "reload" for history navigation.
    pub url: String,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::Navigate`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "navigate"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::Navigate`]: variant@crate::types::messages::BrowserToolUseBlock::Navigate
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "navigate"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserNavigateToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Navigate to a URL, or go back/forward/reload in history. The protocol may be omitted (defaults
    /// to https://).
    #[wire(lazy)]
    pub input: BrowserNavigateInput,
    pub(crate) rest: Rest,
}

impl BrowserNavigateToolUseBlock {
    /// Returns the `name` field. It is normally `navigate`, but a newer version of the API may send another value.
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

/// `new_tab`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserNewTabConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserNewTabConfig {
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

impl<T: Into<BrowserNewTabConfig>> From<T> for Nullable<BrowserNewTabConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Open a new empty tab and return its tab_id.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserNewTabInput {
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::NewTab`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "new_tab"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::NewTab`]: variant@crate::types::messages::BrowserToolUseBlock::NewTab
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "new_tab"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserNewTabToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Open a new empty tab and return its tab_id.
    #[wire(lazy)]
    pub input: BrowserNewTabInput,
    pub(crate) rest: Rest,
}

impl BrowserNewTabToolUseBlock {
    /// Returns the `name` field. It is normally `new_tab`, but a newer version of the API may send another value.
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

/// An element on the page, identified by a reference from a prior `read_page` or `find` result. References
/// are scoped to the tab that produced them and become stale after navigation or a major re-render.
///
/// On the wire: a JSON object with `"type": "ref"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "ref")]
#[non_exhaustive]
pub struct BrowserRefTarget {
    /// An element reference (e.g. "ref_7") returned by a prior `read_page` or `find` result.
    #[wire(rename = "ref")]
    pub element_ref: String,
    pub(crate) rest: Rest,
}

/// `right_click`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserRightClickConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserRightClickConfig {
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

impl<T: Into<BrowserRightClickConfig>> From<T> for Nullable<BrowserRightClickConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Right-click at a viewport coordinate or on an element by reference.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserRightClickInput {
    /// Where to act: either a viewport coordinate or an element reference.
    #[wire(lazy)]
    pub target: BrowserClickTarget,
    /// Optional modifier key chord to hold for the duration of this action (e.g. "shift", "ctrl+shift", "cmd+alt").
    pub modifiers: Option<String>,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::RightClick`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "right_click"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::RightClick`]: variant@crate::types::messages::BrowserToolUseBlock::RightClick
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "right_click"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserRightClickToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Right-click at a viewport coordinate or on an element by reference.
    #[wire(lazy)]
    pub input: BrowserRightClickInput,
    pub(crate) rest: Rest,
}

impl BrowserRightClickToolUseBlock {
    /// Returns the `name` field. It is normally `right_click`, but a newer version of the API may send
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

/// `screenshot`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserScreenshotConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserScreenshotConfig {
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

impl<T: Into<BrowserScreenshotConfig>> From<T> for Nullable<BrowserScreenshotConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Capture the current browser viewport.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserScreenshotInput {
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::Screenshot`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "screenshot"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::Screenshot`]: variant@crate::types::messages::BrowserToolUseBlock::Screenshot
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "screenshot"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserScreenshotToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Capture the current browser viewport.
    #[wire(lazy)]
    pub input: BrowserScreenshotInput,
    pub(crate) rest: Rest,
}

impl BrowserScreenshotToolUseBlock {
    /// Returns the `name` field. It is normally `screenshot`, but a newer version of the API may send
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

/// `switch_tab`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserSwitchTabConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserSwitchTabConfig {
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

impl<T: Into<BrowserSwitchTabConfig>> From<T> for Nullable<BrowserSwitchTabConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Make the tab with the given tab_id the active tab — the tab that actions without a tab_id apply to.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserSwitchTabInput {
    /// The tab to switch to.
    pub tab_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::SwitchTab`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "switch_tab"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::SwitchTab`]: variant@crate::types::messages::BrowserToolUseBlock::SwitchTab
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "switch_tab"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserSwitchTabToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Make the tab with the given tab_id the active tab — the tab that actions without a tab_id apply to.
    #[wire(lazy)]
    pub input: BrowserSwitchTabInput,
    pub(crate) rest: Rest,
}

impl BrowserSwitchTabToolUseBlock {
    /// Returns the `name` field. It is normally `switch_tab`, but a newer version of the API may send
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

/// The browser toolset: a single `tools[]` entry (carrying no `name`) that declares the browser tool
/// family. The model is served the family's tool with any members disabled via `configs` removed from
/// its schema.
///
/// On the wire: a JSON object with `"type": "browser_toolset_20260801"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "browser_toolset_20260801")]
#[non_exhaustive]
pub struct BrowserToolset20260801 {
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<CacheControl>,
    /// Sparse per-member overrides, keyed by member name. Absent, null, and {} are equivalent; a member's
    /// defaults apply wherever its key is absent.
    pub configs: Nullable<BrowserToolsetConfigs>,
    pub(crate) rest: Rest,
}

impl BrowserToolset20260801 {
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
    pub fn configs(mut self, value: impl crate::IntoNullable<BrowserToolsetConfigs>) -> Self {
        self.configs = value.into();
        self
    }
}

/// `triple_click`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserTripleClickConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserTripleClickConfig {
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

impl<T: Into<BrowserTripleClickConfig>> From<T> for Nullable<BrowserTripleClickConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Triple left-click at a viewport coordinate or on an element by reference (typically selects a line
/// or paragraph).
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserTripleClickInput {
    /// Where to act: either a viewport coordinate or an element reference.
    #[wire(lazy)]
    pub target: BrowserClickTarget,
    /// Optional modifier key chord to hold for the duration of this action (e.g. "shift", "ctrl+shift", "cmd+alt").
    pub modifiers: Option<String>,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::TripleClick`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "triple_click"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::TripleClick`]: variant@crate::types::messages::BrowserToolUseBlock::TripleClick
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "triple_click"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserTripleClickToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Triple left-click at a viewport coordinate or on an element by reference (typically selects a
    /// line or paragraph).
    #[wire(lazy)]
    pub input: BrowserTripleClickInput,
    pub(crate) rest: Rest,
}

impl BrowserTripleClickToolUseBlock {
    /// Returns the `name` field. It is normally `triple_click`, but a newer version of the API may send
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

/// `type`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserTypeConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserTypeConfig {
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

impl<T: Into<BrowserTypeConfig>> From<T> for Nullable<BrowserTypeConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Type a literal string at the current focus.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserTypeInput {
    /// The text to type.
    pub text: String,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::Type`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "type"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::Type`]: variant@crate::types::messages::BrowserToolUseBlock::Type
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "type"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserTypeToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Type a literal string at the current focus.
    #[wire(lazy)]
    pub input: BrowserTypeInput,
    pub(crate) rest: Rest,
}

impl BrowserTypeToolUseBlock {
    /// Returns the `name` field. It is normally `type`, but a newer version of the API may send another value.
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

/// `wait`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserWaitConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserWaitConfig {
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

impl<T: Into<BrowserWaitConfig>> From<T> for Nullable<BrowserWaitConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Pause for the given duration.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserWaitInput {
    /// Seconds to wait (maximum 30).
    pub duration: f64,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::Wait`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "wait"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::Wait`]: variant@crate::types::messages::BrowserToolUseBlock::Wait
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "wait"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserWaitToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Pause for the given duration.
    #[wire(lazy)]
    pub input: BrowserWaitInput,
    pub(crate) rest: Rest,
}

impl BrowserWaitToolUseBlock {
    /// Returns the `name` field. It is normally `wait`, but a newer version of the API may send another value.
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

/// `zoom`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserZoomConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserZoomConfig {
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

impl<T: Into<BrowserZoomConfig>> From<T> for Nullable<BrowserZoomConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Return a cropped screenshot of the given viewport region, scaled up for closer inspection — useful
/// for small icons, buttons, or text. Coordinates are in the same viewport-pixel space as a full screenshot.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserZoomInput {
    /// \[x0, y0, x1, y1\] in viewport pixels.
    pub region: Vec<i64>,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::Zoom`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "zoom"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::Zoom`]: variant@crate::types::messages::BrowserToolUseBlock::Zoom
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "zoom"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserZoomToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Return a cropped screenshot of the given viewport region, scaled up for closer inspection — useful
    /// for small icons, buttons, or text. Coordinates are in the same viewport-pixel space as a full screenshot.
    #[wire(lazy)]
    pub input: BrowserZoomInput,
    pub(crate) rest: Rest,
}

impl BrowserZoomToolUseBlock {
    /// Returns the `name` field. It is normally `zoom`, but a newer version of the API may send another value.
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

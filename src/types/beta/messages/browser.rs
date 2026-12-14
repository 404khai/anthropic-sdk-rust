// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Where to act: either a viewport coordinate or an element reference.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaBrowserClickTarget {
    /// A point in the browser viewport, in viewport pixels (the same frame as a full-viewport screenshot).
    ///
    /// `"type": "coordinate"`
    #[wire("coordinate")]
    Coordinate(BetaBrowserCoordinateTarget),
    /// An element on the page, identified by a reference from a prior `read_page` or `find` result.
    /// References are scoped to the tab that produced them and become stale after navigation or a major re-render.
    ///
    /// `"type": "ref"`
    #[wire("ref", no_getter)]
    Ref(BetaBrowserRefTarget),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaBrowserClickTarget {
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

impl From<BetaBrowserCoordinateTarget> for BetaBrowserClickTarget {
    #[inline]
    fn from(value: BetaBrowserCoordinateTarget) -> Self {
        Self::Coordinate(value)
    }
}

impl From<BetaBrowserRefTarget> for BetaBrowserClickTarget {
    #[inline]
    fn from(value: BetaBrowserRefTarget) -> Self {
        Self::Ref(value)
    }
}

/// `close_tab`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserCloseTabConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserCloseTabConfig {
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

impl<T: Into<BetaBrowserCloseTabConfig>> From<T> for Nullable<BetaBrowserCloseTabConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Close the tab with the given tab_id.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaBrowserCloseTabInput {
    /// The tab to close.
    pub tab_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::CloseTab`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "close_tab"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::CloseTab`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::CloseTab
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "close_tab"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserCloseTabToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Close the tab with the given tab_id.
    #[wire(lazy)]
    pub input: BetaBrowserCloseTabInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserCloseTabToolUseBlock {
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
pub struct BetaBrowserCoordinateTarget {
    /// Pixels from the left edge of the viewport.
    pub x: i64,
    /// Pixels from the top edge of the viewport.
    pub y: i64,
    pub(crate) rest: Rest,
}

/// `double_click`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserDoubleClickConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserDoubleClickConfig {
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

impl<T: Into<BetaBrowserDoubleClickConfig>> From<T> for Nullable<BetaBrowserDoubleClickConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Double left-click at a viewport coordinate or on an element by reference.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaBrowserDoubleClickInput {
    /// Where to act: either a viewport coordinate or an element reference.
    #[wire(lazy)]
    pub target: BetaBrowserClickTarget,
    /// Optional modifier key chord to hold for the duration of this action (e.g. "shift", "ctrl+shift", "cmd+alt").
    pub modifiers: Option<String>,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::DoubleClick`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "double_click"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::DoubleClick`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::DoubleClick
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "double_click"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserDoubleClickToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Double left-click at a viewport coordinate or on an element by reference.
    #[wire(lazy)]
    pub input: BetaBrowserDoubleClickInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserDoubleClickToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserFileUploadConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserFileUploadConfig {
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

impl<T: Into<BetaBrowserFileUploadConfig>> From<T> for Nullable<BetaBrowserFileUploadConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Set the value of a file-input element to one or more files. The target must be an element reference;
/// at least one of paths or document_ids is required.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaBrowserFileUploadInput {
    /// An element on the page, identified by a reference from a prior `read_page` or `find` result.
    /// References are scoped to the tab that produced them and become stale after navigation or a major re-render.
    #[wire(lazy)]
    pub target: BetaBrowserRefTarget,
    /// References to files the harness has staged, for deployments where the browser executor cannot
    /// read the caller's filesystem.
    pub document_ids: Option<Vec<String>>,
    /// File paths on the browser executor's filesystem.
    pub paths: Option<Vec<String>>,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::FileUpload`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "file_upload"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::FileUpload`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::FileUpload
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "file_upload"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserFileUploadToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Set the value of a file-input element to one or more files. The target must be an element reference;
    /// at least one of paths or document_ids is required.
    #[wire(lazy)]
    pub input: BetaBrowserFileUploadInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserFileUploadToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserFindConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserFindConfig {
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

impl<T: Into<BetaBrowserFindConfig>> From<T> for Nullable<BetaBrowserFindConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Find elements matching a natural-language description (e.g. "search bar", "add to cart button") and
/// return up to 20 matches with element references.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaBrowserFindInput {
    /// Natural-language description of the element(s) to find.
    pub query: String,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::Find`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "find"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::Find`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::Find
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "find"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserFindToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Find elements matching a natural-language description (e.g. "search bar", "add to cart button")
    /// and return up to 20 matches with element references.
    #[wire(lazy)]
    pub input: BetaBrowserFindInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserFindToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserGetPageTextConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserGetPageTextConfig {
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

impl<T: Into<BetaBrowserGetPageTextConfig>> From<T> for Nullable<BetaBrowserGetPageTextConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Return the page's visible text content as plain text, prioritizing article content. Suited to articles,
/// documentation, and other text-heavy pages.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaBrowserGetPageTextInput {
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::GetPageText`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "get_page_text"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::GetPageText`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::GetPageText
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "get_page_text"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserGetPageTextToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Return the page's visible text content as plain text, prioritizing article content. Suited to
    /// articles, documentation, and other text-heavy pages.
    #[wire(lazy)]
    pub input: BetaBrowserGetPageTextInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserGetPageTextToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserHoldKeyConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserHoldKeyConfig {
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

impl<T: Into<BetaBrowserHoldKeyConfig>> From<T> for Nullable<BetaBrowserHoldKeyConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Hold a key or key chord down for a duration, then release it. Uses the same key names and "+" chord
/// syntax as the key action.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaBrowserHoldKeyInput {
    /// Seconds to hold the key down (maximum 30).
    pub duration: f64,
    /// The key or chord to hold.
    pub text: String,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::HoldKey`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "hold_key"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::HoldKey`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::HoldKey
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "hold_key"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserHoldKeyToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Hold a key or key chord down for a duration, then release it. Uses the same key names and "+"
    /// chord syntax as the key action.
    #[wire(lazy)]
    pub input: BetaBrowserHoldKeyInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserHoldKeyToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserHoverConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserHoverConfig {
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

impl<T: Into<BetaBrowserHoverConfig>> From<T> for Nullable<BetaBrowserHoverConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Move the cursor to a coordinate or element without clicking.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaBrowserHoverInput {
    /// Where to act: either a viewport coordinate or an element reference.
    #[wire(lazy)]
    pub target: BetaBrowserClickTarget,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::Hover`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "hover"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::Hover`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::Hover
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "hover"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserHoverToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Move the cursor to a coordinate or element without clicking.
    #[wire(lazy)]
    pub input: BetaBrowserHoverInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserHoverToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserJavaScriptExecConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserJavaScriptExecConfig {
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

impl<T: Into<BetaBrowserJavaScriptExecConfig>> From<T>
    for Nullable<BetaBrowserJavaScriptExecConfig>
{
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
pub struct BetaBrowserJavaScriptExecInput {
    /// JavaScript to execute in the page context.
    pub text: String,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::JavaScriptExec`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "javascript_exec"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::JavaScriptExec`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::JavaScriptExec
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "javascript_exec"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserJavaScriptExecToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Execute JavaScript in the page context and return the value of the last expression. The code
    /// runs with access to the DOM, `window`, and page variables. Write the expression you want evaluated
    /// — do NOT use `return`.
    #[wire(lazy)]
    pub input: BetaBrowserJavaScriptExecInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserJavaScriptExecToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserKeyConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserKeyConfig {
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

impl<T: Into<BetaBrowserKeyConfig>> From<T> for Nullable<BetaBrowserKeyConfig> {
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
pub struct BetaBrowserKeyInput {
    /// The key, chord, or space-separated sequence to press.
    pub text: String,
    /// Number of times to repeat. Default 1\.
    pub repeat: Option<i64>,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::Key`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "key"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::Key`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::Key
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "key"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserKeyToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Press a key or key chord. Use "+" to combine modifiers with a key (e.g. "ctrl+a", "cmd+shift+p")
    /// and space to sequence presses (e.g. "Backspace Backspace Delete"). Common names like "Return",
    /// "Tab", "Escape", "BackSpace" are supported.
    #[wire(lazy)]
    pub input: BetaBrowserKeyInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserKeyToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserListTabsConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserListTabsConfig {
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

impl<T: Into<BetaBrowserListTabsConfig>> From<T> for Nullable<BetaBrowserListTabsConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// List all open tabs with each tab's tab_id, title, and URL.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaBrowserListTabsInput {
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::ListTabs`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "list_tabs"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::ListTabs`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::ListTabs
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "list_tabs"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserListTabsToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// List all open tabs with each tab's tab_id, title, and URL.
    #[wire(lazy)]
    pub input: BetaBrowserListTabsInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserListTabsToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserMiddleClickConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserMiddleClickConfig {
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

impl<T: Into<BetaBrowserMiddleClickConfig>> From<T> for Nullable<BetaBrowserMiddleClickConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Middle-click at a viewport coordinate or on an element by reference.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaBrowserMiddleClickInput {
    /// Where to act: either a viewport coordinate or an element reference.
    #[wire(lazy)]
    pub target: BetaBrowserClickTarget,
    /// Optional modifier key chord to hold for the duration of this action (e.g. "shift", "ctrl+shift", "cmd+alt").
    pub modifiers: Option<String>,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::MiddleClick`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "middle_click"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::MiddleClick`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::MiddleClick
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "middle_click"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserMiddleClickToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Middle-click at a viewport coordinate or on an element by reference.
    #[wire(lazy)]
    pub input: BetaBrowserMiddleClickInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserMiddleClickToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserMouseMoveConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserMouseMoveConfig {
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

impl<T: Into<BetaBrowserMouseMoveConfig>> From<T> for Nullable<BetaBrowserMouseMoveConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Move the pointer to a viewport coordinate without clicking.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaBrowserMouseMoveInput {
    /// A point in the browser viewport, in viewport pixels (the same frame as a full-viewport screenshot).
    #[wire(lazy)]
    pub target: BetaBrowserCoordinateTarget,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::MouseMove`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "mouse_move"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::MouseMove`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::MouseMove
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "mouse_move"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserMouseMoveToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Move the pointer to a viewport coordinate without clicking.
    #[wire(lazy)]
    pub input: BetaBrowserMouseMoveInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserMouseMoveToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserNavigateConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserNavigateConfig {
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

impl<T: Into<BetaBrowserNavigateConfig>> From<T> for Nullable<BetaBrowserNavigateConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Navigate to a URL, or go back/forward/reload in history. The protocol may be omitted (defaults to https://).
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaBrowserNavigateInput {
    /// The URL to navigate to, or "back" / "forward" / "reload" for history navigation.
    pub url: String,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::Navigate`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "navigate"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::Navigate`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::Navigate
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "navigate"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserNavigateToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Navigate to a URL, or go back/forward/reload in history. The protocol may be omitted (defaults
    /// to https://).
    #[wire(lazy)]
    pub input: BetaBrowserNavigateInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserNavigateToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserNewTabConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserNewTabConfig {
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

impl<T: Into<BetaBrowserNewTabConfig>> From<T> for Nullable<BetaBrowserNewTabConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Open a new empty tab and return its tab_id.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaBrowserNewTabInput {
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::NewTab`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "new_tab"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::NewTab`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::NewTab
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "new_tab"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserNewTabToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Open a new empty tab and return its tab_id.
    #[wire(lazy)]
    pub input: BetaBrowserNewTabInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserNewTabToolUseBlock {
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
pub struct BetaBrowserRefTarget {
    /// An element reference (e.g. "ref_7") returned by a prior `read_page` or `find` result.
    #[wire(rename = "ref")]
    pub element_ref: String,
    pub(crate) rest: Rest,
}

/// `right_click`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserRightClickConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserRightClickConfig {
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

impl<T: Into<BetaBrowserRightClickConfig>> From<T> for Nullable<BetaBrowserRightClickConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Right-click at a viewport coordinate or on an element by reference.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaBrowserRightClickInput {
    /// Where to act: either a viewport coordinate or an element reference.
    #[wire(lazy)]
    pub target: BetaBrowserClickTarget,
    /// Optional modifier key chord to hold for the duration of this action (e.g. "shift", "ctrl+shift", "cmd+alt").
    pub modifiers: Option<String>,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::RightClick`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "right_click"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::RightClick`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::RightClick
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "right_click"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserRightClickToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Right-click at a viewport coordinate or on an element by reference.
    #[wire(lazy)]
    pub input: BetaBrowserRightClickInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserRightClickToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserScreenshotConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserScreenshotConfig {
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

impl<T: Into<BetaBrowserScreenshotConfig>> From<T> for Nullable<BetaBrowserScreenshotConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Capture the current browser viewport.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaBrowserScreenshotInput {
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::Screenshot`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "screenshot"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::Screenshot`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::Screenshot
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "screenshot"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserScreenshotToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Capture the current browser viewport.
    #[wire(lazy)]
    pub input: BetaBrowserScreenshotInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserScreenshotToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserSwitchTabConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserSwitchTabConfig {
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

impl<T: Into<BetaBrowserSwitchTabConfig>> From<T> for Nullable<BetaBrowserSwitchTabConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Make the tab with the given tab_id the active tab — the tab that actions without a tab_id apply to.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaBrowserSwitchTabInput {
    /// The tab to switch to.
    pub tab_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::SwitchTab`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "switch_tab"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::SwitchTab`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::SwitchTab
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "switch_tab"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserSwitchTabToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Make the tab with the given tab_id the active tab — the tab that actions without a tab_id apply to.
    #[wire(lazy)]
    pub input: BetaBrowserSwitchTabInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserSwitchTabToolUseBlock {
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
#[wire(both, tag = "browser_toolset_20260801")]
#[non_exhaustive]
pub struct BetaBrowserToolset20260801 {
    /// Create a cache control breakpoint at this content block.
    #[wire(lazy)]
    pub cache_control: Nullable<BetaCacheControl>,
    /// Sparse per-member overrides, keyed by member name. Absent, null, and {} are equivalent; a member's
    /// defaults apply wherever its key is absent.
    #[wire(lazy)]
    pub configs: Nullable<BetaBrowserToolsetConfigs>,
    pub(crate) rest: Rest,
}

impl BetaBrowserToolset20260801 {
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
    pub fn configs(mut self, value: impl crate::IntoNullable<BetaBrowserToolsetConfigs>) -> Self {
        self.configs = value.into();
        self
    }
}

/// `triple_click`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserTripleClickConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserTripleClickConfig {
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

impl<T: Into<BetaBrowserTripleClickConfig>> From<T> for Nullable<BetaBrowserTripleClickConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Triple left-click at a viewport coordinate or on an element by reference (typically selects a line
/// or paragraph).
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaBrowserTripleClickInput {
    /// Where to act: either a viewport coordinate or an element reference.
    #[wire(lazy)]
    pub target: BetaBrowserClickTarget,
    /// Optional modifier key chord to hold for the duration of this action (e.g. "shift", "ctrl+shift", "cmd+alt").
    pub modifiers: Option<String>,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::TripleClick`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "triple_click"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::TripleClick`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::TripleClick
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "triple_click"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserTripleClickToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Triple left-click at a viewport coordinate or on an element by reference (typically selects a
    /// line or paragraph).
    #[wire(lazy)]
    pub input: BetaBrowserTripleClickInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserTripleClickToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserTypeConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserTypeConfig {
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

impl<T: Into<BetaBrowserTypeConfig>> From<T> for Nullable<BetaBrowserTypeConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Type a literal string at the current focus.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaBrowserTypeInput {
    /// The text to type.
    pub text: String,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::Type`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "type"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::Type`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::Type
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "type"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserTypeToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Type a literal string at the current focus.
    #[wire(lazy)]
    pub input: BetaBrowserTypeInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserTypeToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserWaitConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserWaitConfig {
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

impl<T: Into<BetaBrowserWaitConfig>> From<T> for Nullable<BetaBrowserWaitConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Pause for the given duration.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaBrowserWaitInput {
    /// Seconds to wait (maximum 30).
    pub duration: f64,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::Wait`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "wait"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::Wait`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::Wait
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "wait"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserWaitToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Pause for the given duration.
    #[wire(lazy)]
    pub input: BetaBrowserWaitInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserWaitToolUseBlock {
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
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserZoomConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserZoomConfig {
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

impl<T: Into<BetaBrowserZoomConfig>> From<T> for Nullable<BetaBrowserZoomConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Return a cropped screenshot of the given viewport region, scaled up for closer inspection — useful
/// for small icons, buttons, or text. Coordinates are in the same viewport-pixel space as a full screenshot.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaBrowserZoomInput {
    /// \[x0, y0, x1, y1\] in viewport pixels.
    pub region: Vec<i64>,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::Zoom`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "zoom"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::Zoom`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::Zoom
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "zoom"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserZoomToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Return a cropped screenshot of the given viewport region, scaled up for closer inspection — useful
    /// for small icons, buttons, or text. Coordinates are in the same viewport-pixel space as a full screenshot.
    #[wire(lazy)]
    pub input: BetaBrowserZoomInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserZoomToolUseBlock {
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

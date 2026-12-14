// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// `form_input`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserFormInputConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BrowserFormInputConfig {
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

impl<T: Into<BrowserFormInputConfig>> From<T> for Nullable<BrowserFormInputConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Set the value of a form element (input, textarea, select, checkbox). Use a boolean for checkboxes,
/// an option value or text for selects.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BrowserFormInputInput {
    /// An element on the page, identified by a reference from a prior `read_page` or `find` result.
    /// References are scoped to the tab that produced them and become stale after navigation or a major re-render.
    #[wire(lazy)]
    pub target: BrowserRefTarget,
    /// The value to set.
    #[wire(lazy)]
    pub value: BrowserFormInputValue,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BrowserToolUseBlock::FormInput`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "form_input"`, and `"toolset_name": "browser"`.
///
/// [`BrowserToolUseBlock::FormInput`]: variant@crate::types::messages::BrowserToolUseBlock::FormInput
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "form_input"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BrowserFormInputToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: ToolUseCaller,
    /// Set the value of a form element (input, textarea, select, checkbox). Use a boolean for checkboxes,
    /// an option value or text for selects.
    #[wire(lazy)]
    pub input: BrowserFormInputInput,
    pub(crate) rest: Rest,
}

impl BrowserFormInputToolUseBlock {
    /// Returns the `name` field. It is normally `form_input`, but a newer version of the API may send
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

/// The type of the [`BrowserFormInputInput::value`] field.
///
/// [`BrowserFormInputInput::value`]: field@crate::types::messages::BrowserFormInputInput::value
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply)]
#[non_exhaustive]
pub enum BrowserFormInputValue {
    /// A JSON string.
    String(String),
    /// A JSON number.
    Number(f64),
    /// A JSON boolean.
    Bool(bool),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl From<String> for BrowserFormInputValue {
    #[inline]
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<&str> for BrowserFormInputValue {
    #[inline]
    fn from(value: &str) -> Self {
        Self::String(value.into())
    }
}

impl From<&String> for BrowserFormInputValue {
    #[inline]
    fn from(value: &String) -> Self {
        Self::String(value.into())
    }
}

impl From<f64> for BrowserFormInputValue {
    #[inline]
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<bool> for BrowserFormInputValue {
    #[inline]
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

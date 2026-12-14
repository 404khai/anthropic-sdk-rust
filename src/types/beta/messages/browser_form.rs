// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// `form_input`'s config overrides.
#[derive(Clone, Default, Object)]
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserFormInputConfig {
    /// Defer loading for this member. Must resolve to the same value on every enabled member of the toolset.
    pub defer_loading: Nullable<bool>,
    /// Whether this member is offered to the model. Default is per member, per the toolset's documentation.
    /// A member whose enabled resolves false is withheld from the served schema.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserFormInputConfig {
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

impl<T: Into<BetaBrowserFormInputConfig>> From<T> for Nullable<BetaBrowserFormInputConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Set the value of a form element (input, textarea, select, checkbox). Use a boolean for checkboxes,
/// an option value or text for selects.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaBrowserFormInputInput {
    /// An element on the page, identified by a reference from a prior `read_page` or `find` result.
    /// References are scoped to the tab that produced them and become stale after navigation or a major re-render.
    #[wire(lazy)]
    pub target: BetaBrowserRefTarget,
    /// The value to set.
    #[wire(lazy)]
    pub value: BetaBrowserFormInputValue,
    /// Tab to act on. Defaults to the active tab when omitted.
    pub tab_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBrowserToolUseBlock::FormInput`] variant.
///
/// On the wire: a JSON object with `"type": "tool_use"`, `"name": "form_input"`, and `"toolset_name": "browser"`.
///
/// [`BetaBrowserToolUseBlock::FormInput`]: variant@crate::types::beta::messages::BetaBrowserToolUseBlock::FormInput
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use", constant("name" = "form_input"), constant("toolset_name" = "browser"))]
#[non_exhaustive]
pub struct BetaBrowserFormInputToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// Set the value of a form element (input, textarea, select, checkbox). Use a boolean for checkboxes,
    /// an option value or text for selects.
    #[wire(lazy)]
    pub input: BetaBrowserFormInputInput,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

impl BetaBrowserFormInputToolUseBlock {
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

/// The type of the [`BetaBrowserFormInputInput::value`] field.
///
/// [`BetaBrowserFormInputInput::value`]: field@crate::types::beta::messages::BetaBrowserFormInputInput::value
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply)]
#[non_exhaustive]
pub enum BetaBrowserFormInputValue {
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

impl From<String> for BetaBrowserFormInputValue {
    #[inline]
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<&str> for BetaBrowserFormInputValue {
    #[inline]
    fn from(value: &str) -> Self {
        Self::String(value.into())
    }
}

impl From<&String> for BetaBrowserFormInputValue {
    #[inline]
    fn from(value: &String) -> Self {
        Self::String(value.into())
    }
}

impl From<f64> for BetaBrowserFormInputValue {
    #[inline]
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<bool> for BetaBrowserFormInputValue {
    #[inline]
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

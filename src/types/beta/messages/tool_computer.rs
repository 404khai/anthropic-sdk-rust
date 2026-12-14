// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Carried by the [`BetaToolUnion::Computer20241022`], [`MessageCountTokensTool::Computer20241022`],
/// and [`BetaResponseToolUnion::Computer20241022`] variants.
///
/// On the wire: a JSON object with `"type": "computer_20241022"` and `"name": "computer"`.
///
/// [`BetaToolUnion::Computer20241022`]: variant@crate::types::beta::messages::BetaToolUnion::Computer20241022
/// [`BetaResponseToolUnion::Computer20241022`]: variant@crate::types::beta::messages::BetaResponseToolUnion::Computer20241022
/// [`MessageCountTokensTool::Computer20241022`]: variant@crate::types::beta::messages::MessageCountTokensTool::Computer20241022
#[derive(Clone, Object)]
#[wire(both, tag = "computer_20241022", constant("name" = "computer"))]
#[non_exhaustive]
pub struct BetaToolComputerUse20241022 {
    /// The height of the display in pixels.
    pub display_height_px: i64,
    /// The width of the display in pixels.
    pub display_width_px: i64,
    /// The `allowed_callers` field.
    pub allowed_callers: Option<Vec<BetaAllowedCaller>>,
    /// Create a cache control breakpoint at this content block.
    #[wire(lazy)]
    pub cache_control: Nullable<BetaCacheControl>,
    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    pub defer_loading: Option<bool>,
    /// The X11 display number (e.g. 0, 1\) for the display.
    pub display_number: Nullable<i64>,
    /// The `input_examples` field.
    pub input_examples: Option<Vec<Value>>,
    /// When true, guarantees schema validation on tool names and inputs
    pub strict: Option<bool>,
    pub(crate) rest: Rest,
}

impl BetaToolComputerUse20241022 {
    /// Sets [`allowed_callers`](field@Self::allowed_callers).
    #[must_use]
    pub fn allowed_callers(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAllowedCaller>>,
    ) -> Self {
        self.allowed_callers = value.into_option();
        self
    }

    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }

    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    #[must_use]
    pub fn defer_loading(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.defer_loading = value.into_option();
        self
    }

    /// The X11 display number (e.g. 0, 1\) for the display.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn display_number(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.display_number = value.into();
        self
    }

    /// Sets [`input_examples`](field@Self::input_examples).
    #[must_use]
    pub fn input_examples(mut self, value: impl crate::IntoOption<Vec<Value>>) -> Self {
        self.input_examples = value.into_option();
        self
    }

    /// When true, guarantees schema validation on tool names and inputs
    #[must_use]
    pub fn strict(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.strict = value.into_option();
        self
    }

    /// Returns the `name` field. It is normally `computer`, but a newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }
}

/// A builder for [`BetaToolComputerUse20241022`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `display_height_px`
/// - `display_width_px`
#[must_use]
pub struct BetaToolComputerUse20241022Builder<_S>(
    BetaToolComputerUse20241022,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum display_height_px {}

    #[derive(Debug)]
    pub enum display_width_px {}

    impl BetaToolComputerUse20241022 {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaToolComputerUse20241022Builder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BetaToolComputerUse20241022Builder<(Unset<display_height_px>, Unset<display_width_px>)>
        {
            let blank = Self {
                display_height_px: Wire::empty(),
                display_width_px: Wire::empty(),
                allowed_callers: Wire::empty(),
                cache_control: Wire::empty(),
                defer_loading: Wire::empty(),
                display_number: Wire::empty(),
                input_examples: Wire::empty(),
                strict: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaToolComputerUse20241022Builder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaToolComputerUse20241022Builder<(_S1, _S2)> {
    /// The height of the display in pixels.
    #[inline]
    pub fn display_height_px(
        mut self,
        value: i64,
    ) -> BetaToolComputerUse20241022Builder<(Set, _S2)> {
        self.0.display_height_px = value;
        BetaToolComputerUse20241022Builder(self.0, PhantomData)
    }

    /// The width of the display in pixels.
    #[inline]
    pub fn display_width_px(
        mut self,
        value: i64,
    ) -> BetaToolComputerUse20241022Builder<(_S1, Set)> {
        self.0.display_width_px = value;
        BetaToolComputerUse20241022Builder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaToolComputerUse20241022
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaToolComputerUse20241022Builder<_S> {
    /// Sets [`allowed_callers`](field@BetaToolComputerUse20241022::allowed_callers).
    #[inline]
    pub fn allowed_callers(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAllowedCaller>>,
    ) -> Self {
        self.0 = self.0.allowed_callers(value);
        self
    }

    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.0 = self.0.cache_control(value);
        self
    }

    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    #[inline]
    pub fn defer_loading(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.0 = self.0.defer_loading(value);
        self
    }

    /// The X11 display number (e.g. 0, 1\) for the display.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn display_number(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.0 = self.0.display_number(value);
        self
    }

    /// Sets [`input_examples`](field@BetaToolComputerUse20241022::input_examples).
    #[inline]
    pub fn input_examples(mut self, value: impl crate::IntoOption<Vec<Value>>) -> Self {
        self.0 = self.0.input_examples(value);
        self
    }

    /// When true, guarantees schema validation on tool names and inputs
    #[inline]
    pub fn strict(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.0 = self.0.strict(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaToolComputerUse20241022::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaToolComputerUse20241022Builder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaToolComputerUse20241022Builder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaToolComputerUse20241022Builder")
            .field(&self.0)
            .finish()
    }
}

/// Carried by the [`BetaToolUnion::Computer20250124`], [`MessageCountTokensTool::Computer20250124`],
/// and [`BetaResponseToolUnion::Computer20250124`] variants.
///
/// On the wire: a JSON object with `"type": "computer_20250124"` and `"name": "computer"`.
///
/// [`BetaToolUnion::Computer20250124`]: variant@crate::types::beta::messages::BetaToolUnion::Computer20250124
/// [`BetaResponseToolUnion::Computer20250124`]: variant@crate::types::beta::messages::BetaResponseToolUnion::Computer20250124
/// [`MessageCountTokensTool::Computer20250124`]: variant@crate::types::beta::messages::MessageCountTokensTool::Computer20250124
#[derive(Clone, Object)]
#[wire(both, tag = "computer_20250124", constant("name" = "computer"))]
#[non_exhaustive]
pub struct BetaToolComputerUse20250124 {
    /// The height of the display in pixels.
    pub display_height_px: i64,
    /// The width of the display in pixels.
    pub display_width_px: i64,
    /// The `allowed_callers` field.
    pub allowed_callers: Option<Vec<BetaAllowedCaller>>,
    /// Create a cache control breakpoint at this content block.
    #[wire(lazy)]
    pub cache_control: Nullable<BetaCacheControl>,
    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    pub defer_loading: Option<bool>,
    /// The X11 display number (e.g. 0, 1\) for the display.
    pub display_number: Nullable<i64>,
    /// The `input_examples` field.
    pub input_examples: Option<Vec<Value>>,
    /// When true, guarantees schema validation on tool names and inputs
    pub strict: Option<bool>,
    pub(crate) rest: Rest,
}

impl BetaToolComputerUse20250124 {
    /// Sets [`allowed_callers`](field@Self::allowed_callers).
    #[must_use]
    pub fn allowed_callers(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAllowedCaller>>,
    ) -> Self {
        self.allowed_callers = value.into_option();
        self
    }

    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }

    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    #[must_use]
    pub fn defer_loading(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.defer_loading = value.into_option();
        self
    }

    /// The X11 display number (e.g. 0, 1\) for the display.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn display_number(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.display_number = value.into();
        self
    }

    /// Sets [`input_examples`](field@Self::input_examples).
    #[must_use]
    pub fn input_examples(mut self, value: impl crate::IntoOption<Vec<Value>>) -> Self {
        self.input_examples = value.into_option();
        self
    }

    /// When true, guarantees schema validation on tool names and inputs
    #[must_use]
    pub fn strict(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.strict = value.into_option();
        self
    }

    /// Returns the `name` field. It is normally `computer`, but a newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }
}

/// A builder for [`BetaToolComputerUse20250124`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `display_height_px`
/// - `display_width_px`
#[must_use]
pub struct BetaToolComputerUse20250124Builder<_S>(
    BetaToolComputerUse20250124,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum display_height_px {}

    #[derive(Debug)]
    pub enum display_width_px {}

    impl BetaToolComputerUse20250124 {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaToolComputerUse20250124Builder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BetaToolComputerUse20250124Builder<(Unset<display_height_px>, Unset<display_width_px>)>
        {
            let blank = Self {
                display_height_px: Wire::empty(),
                display_width_px: Wire::empty(),
                allowed_callers: Wire::empty(),
                cache_control: Wire::empty(),
                defer_loading: Wire::empty(),
                display_number: Wire::empty(),
                input_examples: Wire::empty(),
                strict: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaToolComputerUse20250124Builder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaToolComputerUse20250124Builder<(_S1, _S2)> {
    /// The height of the display in pixels.
    #[inline]
    pub fn display_height_px(
        mut self,
        value: i64,
    ) -> BetaToolComputerUse20250124Builder<(Set, _S2)> {
        self.0.display_height_px = value;
        BetaToolComputerUse20250124Builder(self.0, PhantomData)
    }

    /// The width of the display in pixels.
    #[inline]
    pub fn display_width_px(
        mut self,
        value: i64,
    ) -> BetaToolComputerUse20250124Builder<(_S1, Set)> {
        self.0.display_width_px = value;
        BetaToolComputerUse20250124Builder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaToolComputerUse20250124
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaToolComputerUse20250124Builder<_S> {
    /// Sets [`allowed_callers`](field@BetaToolComputerUse20250124::allowed_callers).
    #[inline]
    pub fn allowed_callers(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAllowedCaller>>,
    ) -> Self {
        self.0 = self.0.allowed_callers(value);
        self
    }

    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.0 = self.0.cache_control(value);
        self
    }

    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    #[inline]
    pub fn defer_loading(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.0 = self.0.defer_loading(value);
        self
    }

    /// The X11 display number (e.g. 0, 1\) for the display.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn display_number(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.0 = self.0.display_number(value);
        self
    }

    /// Sets [`input_examples`](field@BetaToolComputerUse20250124::input_examples).
    #[inline]
    pub fn input_examples(mut self, value: impl crate::IntoOption<Vec<Value>>) -> Self {
        self.0 = self.0.input_examples(value);
        self
    }

    /// When true, guarantees schema validation on tool names and inputs
    #[inline]
    pub fn strict(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.0 = self.0.strict(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaToolComputerUse20250124::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaToolComputerUse20250124Builder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaToolComputerUse20250124Builder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaToolComputerUse20250124Builder")
            .field(&self.0)
            .finish()
    }
}

/// Carried by the [`BetaToolUnion::Computer20251124`], [`MessageCountTokensTool::Computer20251124`],
/// and [`BetaResponseToolUnion::Computer20251124`] variants.
///
/// On the wire: a JSON object with `"type": "computer_20251124"` and `"name": "computer"`.
///
/// [`BetaToolUnion::Computer20251124`]: variant@crate::types::beta::messages::BetaToolUnion::Computer20251124
/// [`BetaResponseToolUnion::Computer20251124`]: variant@crate::types::beta::messages::BetaResponseToolUnion::Computer20251124
/// [`MessageCountTokensTool::Computer20251124`]: variant@crate::types::beta::messages::MessageCountTokensTool::Computer20251124
#[derive(Clone, Object)]
#[wire(both, tag = "computer_20251124", constant("name" = "computer"))]
#[non_exhaustive]
pub struct BetaToolComputerUse20251124 {
    /// The height of the display in pixels.
    pub display_height_px: i64,
    /// The width of the display in pixels.
    pub display_width_px: i64,
    /// The `allowed_callers` field.
    pub allowed_callers: Option<Vec<BetaAllowedCaller>>,
    /// Create a cache control breakpoint at this content block.
    #[wire(lazy)]
    pub cache_control: Nullable<BetaCacheControl>,
    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    pub defer_loading: Option<bool>,
    /// The X11 display number (e.g. 0, 1\) for the display.
    pub display_number: Nullable<i64>,
    /// Whether to enable an action to take a zoomed-in screenshot of the screen.
    pub enable_zoom: Option<bool>,
    /// The `input_examples` field.
    pub input_examples: Option<Vec<Value>>,
    /// When true, guarantees schema validation on tool names and inputs
    pub strict: Option<bool>,
    pub(crate) rest: Rest,
}

impl BetaToolComputerUse20251124 {
    /// Sets [`allowed_callers`](field@Self::allowed_callers).
    #[must_use]
    pub fn allowed_callers(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAllowedCaller>>,
    ) -> Self {
        self.allowed_callers = value.into_option();
        self
    }

    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }

    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    #[must_use]
    pub fn defer_loading(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.defer_loading = value.into_option();
        self
    }

    /// The X11 display number (e.g. 0, 1\) for the display.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn display_number(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.display_number = value.into();
        self
    }

    /// Whether to enable an action to take a zoomed-in screenshot of the screen.
    #[must_use]
    pub fn enable_zoom(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.enable_zoom = value.into_option();
        self
    }

    /// Sets [`input_examples`](field@Self::input_examples).
    #[must_use]
    pub fn input_examples(mut self, value: impl crate::IntoOption<Vec<Value>>) -> Self {
        self.input_examples = value.into_option();
        self
    }

    /// When true, guarantees schema validation on tool names and inputs
    #[must_use]
    pub fn strict(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.strict = value.into_option();
        self
    }

    /// Returns the `name` field. It is normally `computer`, but a newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }
}

/// A builder for [`BetaToolComputerUse20251124`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `display_height_px`
/// - `display_width_px`
#[must_use]
pub struct BetaToolComputerUse20251124Builder<_S>(
    BetaToolComputerUse20251124,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum display_height_px {}

    #[derive(Debug)]
    pub enum display_width_px {}

    impl BetaToolComputerUse20251124 {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaToolComputerUse20251124Builder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BetaToolComputerUse20251124Builder<(Unset<display_height_px>, Unset<display_width_px>)>
        {
            let blank = Self {
                display_height_px: Wire::empty(),
                display_width_px: Wire::empty(),
                allowed_callers: Wire::empty(),
                cache_control: Wire::empty(),
                defer_loading: Wire::empty(),
                display_number: Wire::empty(),
                enable_zoom: Wire::empty(),
                input_examples: Wire::empty(),
                strict: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaToolComputerUse20251124Builder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaToolComputerUse20251124Builder<(_S1, _S2)> {
    /// The height of the display in pixels.
    #[inline]
    pub fn display_height_px(
        mut self,
        value: i64,
    ) -> BetaToolComputerUse20251124Builder<(Set, _S2)> {
        self.0.display_height_px = value;
        BetaToolComputerUse20251124Builder(self.0, PhantomData)
    }

    /// The width of the display in pixels.
    #[inline]
    pub fn display_width_px(
        mut self,
        value: i64,
    ) -> BetaToolComputerUse20251124Builder<(_S1, Set)> {
        self.0.display_width_px = value;
        BetaToolComputerUse20251124Builder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaToolComputerUse20251124
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaToolComputerUse20251124Builder<_S> {
    /// Sets [`allowed_callers`](field@BetaToolComputerUse20251124::allowed_callers).
    #[inline]
    pub fn allowed_callers(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAllowedCaller>>,
    ) -> Self {
        self.0 = self.0.allowed_callers(value);
        self
    }

    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.0 = self.0.cache_control(value);
        self
    }

    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    #[inline]
    pub fn defer_loading(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.0 = self.0.defer_loading(value);
        self
    }

    /// The X11 display number (e.g. 0, 1\) for the display.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn display_number(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.0 = self.0.display_number(value);
        self
    }

    /// Whether to enable an action to take a zoomed-in screenshot of the screen.
    #[inline]
    pub fn enable_zoom(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.0 = self.0.enable_zoom(value);
        self
    }

    /// Sets [`input_examples`](field@BetaToolComputerUse20251124::input_examples).
    #[inline]
    pub fn input_examples(mut self, value: impl crate::IntoOption<Vec<Value>>) -> Self {
        self.0 = self.0.input_examples(value);
        self
    }

    /// When true, guarantees schema validation on tool names and inputs
    #[inline]
    pub fn strict(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.0 = self.0.strict(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaToolComputerUse20251124::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaToolComputerUse20251124Builder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaToolComputerUse20251124Builder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaToolComputerUse20251124Builder")
            .field(&self.0)
            .finish()
    }
}

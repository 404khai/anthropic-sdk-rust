// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// How the model should use the provided tools. The model can use a specific tool, any available tool,
/// decide by itself, or not use tools at all.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaToolChoice {
    /// The model will automatically decide whether to use tools.
    ///
    /// `"type": "auto"`
    #[wire("auto")]
    Auto(BetaToolChoiceAuto),
    /// The model will use any available tools.
    ///
    /// `"type": "any"`
    #[wire("any")]
    Any(BetaToolChoiceAny),
    /// The model will use the specified tool with `tool_choice.name`.
    ///
    /// `"type": "tool"`
    #[wire("tool")]
    Tool(BetaToolChoiceTool),
    /// The model will not be allowed to use tools.
    ///
    /// `"type": "none"`
    #[wire("none")]
    None(BetaToolChoiceNone),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaToolChoice {
    /// Creates a value whose `type` field is `auto`.
    ///
    /// The model will automatically decide whether to use tools.
    #[must_use]
    #[inline]
    pub fn auto() -> Self {
        Self::Auto(BetaToolChoiceAuto::new())
    }

    /// Creates a value whose `type` field is `any`.
    ///
    /// The model will use any available tools.
    #[must_use]
    #[inline]
    pub fn any() -> Self {
        Self::Any(BetaToolChoiceAny::new())
    }

    /// Creates a value whose `type` field is `tool`.
    ///
    /// The model will use the specified tool with `tool_choice.name`.
    #[must_use]
    pub fn tool(name: impl Into<String>) -> Self {
        Self::Tool(BetaToolChoiceTool::new(name))
    }

    /// Creates a value whose `type` field is `none`.
    ///
    /// The model will not be allowed to use tools.
    #[must_use]
    #[inline]
    pub fn none() -> Self {
        Self::None(BetaToolChoiceNone::new())
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Auto(_) => "auto",
            Self::Any(_) => "any",
            Self::Tool(_) => "tool",
            Self::None(_) => "none",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `disable_parallel_tool_use` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn disable_parallel_tool_use(&self) -> Option<bool> {
        match self {
            Self::Auto(value) => value.disable_parallel_tool_use,
            Self::Any(value) => value.disable_parallel_tool_use,
            Self::Tool(value) => value.disable_parallel_tool_use,
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["disable_parallel_tool_use"])
            }
            _ => None,
        }
    }
}

impl From<BetaToolChoiceAuto> for BetaToolChoice {
    #[inline]
    fn from(value: BetaToolChoiceAuto) -> Self {
        Self::Auto(value)
    }
}

impl From<BetaToolChoiceAny> for BetaToolChoice {
    #[inline]
    fn from(value: BetaToolChoiceAny) -> Self {
        Self::Any(value)
    }
}

impl From<BetaToolChoiceTool> for BetaToolChoice {
    #[inline]
    fn from(value: BetaToolChoiceTool) -> Self {
        Self::Tool(value)
    }
}

impl From<BetaToolChoiceNone> for BetaToolChoice {
    #[inline]
    fn from(value: BetaToolChoiceNone) -> Self {
        Self::None(value)
    }
}

impl TryFrom<serde_json::Value> for BetaToolChoice {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: serde_json::Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

crate::optional::values!(BetaToolChoice);

/// The model will use any available tools.
///
/// On the wire: a JSON object with `"type": "any"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "any")]
#[non_exhaustive]
pub struct BetaToolChoiceAny {
    /// Whether to disable parallel tool use.
    ///
    /// Defaults to `false`. If set to `true`, the model will output exactly one tool use.
    pub disable_parallel_tool_use: Option<bool>,
    pub(crate) rest: Rest,
}

impl BetaToolChoiceAny {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether to disable parallel tool use.
    ///
    /// See the [`disable_parallel_tool_use`](field@Self::disable_parallel_tool_use) field for details.
    #[must_use]
    pub fn disable_parallel_tool_use(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.disable_parallel_tool_use = value.into_option();
        self
    }
}

/// The model will automatically decide whether to use tools.
///
/// On the wire: a JSON object with `"type": "auto"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "auto")]
#[non_exhaustive]
pub struct BetaToolChoiceAuto {
    /// Whether to disable parallel tool use.
    ///
    /// Defaults to `false`. If set to `true`, the model will output at most one tool use.
    pub disable_parallel_tool_use: Option<bool>,
    pub(crate) rest: Rest,
}

impl BetaToolChoiceAuto {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether to disable parallel tool use.
    ///
    /// See the [`disable_parallel_tool_use`](field@Self::disable_parallel_tool_use) field for details.
    #[must_use]
    pub fn disable_parallel_tool_use(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.disable_parallel_tool_use = value.into_option();
        self
    }
}

/// The model will not be allowed to use tools.
///
/// On the wire: a JSON object with `"type": "none"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "none")]
#[non_exhaustive]
pub struct BetaToolChoiceNone {
    pub(crate) rest: Rest,
}

impl BetaToolChoiceNone {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The model will use the specified tool with `tool_choice.name`.
///
/// On the wire: a JSON object with `"type": "tool"`.
#[derive(Clone, Object)]
#[wire(request, tag = "tool")]
#[non_exhaustive]
pub struct BetaToolChoiceTool {
    /// The name of the tool to use.
    pub name: String,
    /// Whether to disable parallel tool use.
    ///
    /// Defaults to `false`. If set to `true`, the model will output exactly one tool use.
    pub disable_parallel_tool_use: Option<bool>,
    pub(crate) rest: Rest,
}

impl BetaToolChoiceTool {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            disable_parallel_tool_use: None,
            rest: Rest::NONE,
        }
    }

    /// Whether to disable parallel tool use.
    ///
    /// See the [`disable_parallel_tool_use`](field@Self::disable_parallel_tool_use) field for details.
    #[must_use]
    pub fn disable_parallel_tool_use(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.disable_parallel_tool_use = value.into_option();
        self
    }
}

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Per-message output configuration on a role:"system" input message.
///
/// Fields here apply per-turn; `format` remains top-level only. An empty `{}` is accepted on a message
/// that carries content; a message with neither content nor output_config fields is rejected.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaSystemMessageOutputConfig {
    /// How much effort the model should put into its response. Higher effort levels may result in more
    /// thorough analysis but take longer.
    ///
    /// Valid values are `low`, `medium`, `high`, `xhigh`, or `max`.
    pub effort: Nullable<BetaEffortLevel>,
    pub(crate) rest: Rest,
}

impl BetaSystemMessageOutputConfig {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// How much effort the model should put into its response. Higher effort levels may result in more
    /// thorough analysis but take longer.
    ///
    /// See the [`effort`](field@Self::effort) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn effort(mut self, value: impl crate::IntoNullable<BetaEffortLevel>) -> Self {
        self.effort = value.into();
        self
    }
}

impl<T: Into<BetaSystemMessageOutputConfig>> From<T> for Nullable<BetaSystemMessageOutputConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Carried by the [`BetaMessageParam::System`] variant.
///
/// On the wire: a JSON object with `"role": "system"`.
///
/// [`BetaMessageParam::System`]: variant@crate::types::beta::messages::BetaMessageParam::System
#[derive(Clone, Object)]
#[wire(request, constant("role" = "system"))]
#[non_exhaustive]
pub struct BetaSystemMessageParam {
    /// How long this system message's text stays in front of the model. `"never"` (the default) renders
    /// it on every request that includes it. `"next_user_message"` renders it only for the user turn
    /// it follows: once a later `role: "user"` message exists in `messages` the message stays in the
    /// array (send it unchanged) but is no longer shown to the model. Only permitted on `role: "system"` messages.
    pub clear_at: Nullable<BetaSystemMessageParamClearAt>,
    /// The `content` field.
    pub content: Option<BetaSystemMessageParamContent>,
    /// Per-message output configuration on a role:"system" input message.
    ///
    /// Fields here apply per-turn; `format` remains top-level only. An empty `{}` is accepted on a message
    /// that carries content; a message with neither content nor output_config fields is rejected.
    pub output_config: Nullable<BetaSystemMessageOutputConfig>,
    pub(crate) rest: Rest,
}

impl BetaSystemMessageParam {
    /// Creates a value from the fields that are usually set.
    #[must_use]
    pub fn new(content: impl Into<BetaSystemMessageParamContent>) -> Self {
        Self {
            content: Some(content.into()),
            clear_at: Nullable::Unset,
            output_config: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Appends to [`content`](field@Self::content). If the field is a string, even an empty one, it
    /// becomes the first item.
    #[must_use]
    pub fn add_block(mut self, value: impl Into<BetaSystemMessageParamContentBlock>) -> Self {
        self.content
            .get_or_insert_with(|| BetaSystemMessageParamContent::Blocks(Vec::new()))
            .push(value);
        self
    }

    /// How long this system message's text stays in front of the model. `"never"` (the default) renders
    /// it on every request that includes it. `"next_user_message"` renders it only for the user turn
    /// it follows: once a later `role: "user"` message exists in `messages` the message stays in the
    /// array (send it unchanged) but is no longer shown to the model. Only permitted on `role: "system"` messages.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn clear_at(
        mut self,
        value: impl crate::IntoNullable<BetaSystemMessageParamClearAt>,
    ) -> Self {
        self.clear_at = value.into();
        self
    }

    /// Sets [`content`](field@Self::content).
    #[must_use]
    pub fn content(mut self, value: impl crate::IntoOption<BetaSystemMessageParamContent>) -> Self {
        self.content = value.into_option();
        self
    }

    /// Per-message output configuration on a role:"system" input message.
    ///
    /// See the [`output_config`](field@Self::output_config) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn output_config(
        mut self,
        value: impl crate::IntoNullable<BetaSystemMessageOutputConfig>,
    ) -> Self {
        self.output_config = value.into();
        self
    }
}

/// How long this system message's text stays in front of the model. `"never"` (the default) renders
/// it on every request that includes it. `"next_user_message"` renders it only for the user turn it
/// follows: once a later `role: "user"` message exists in `messages` the message stays in the array (send
/// it unchanged) but is no longer shown to the model. Only permitted on `role: "system"` messages.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaSystemMessageParamClearAt {
    /// Wire value: `next_user_message`.
    NextUserMessage,
    /// Wire value: `never`.
    Never,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaSystemMessageParamClearAt {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::NextUserMessage => "next_user_message",
            Self::Never => "never",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["next_user_message", "never"]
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
            "next_user_message" => Some(Self::NextUserMessage),
            "never" => Some(Self::Never),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaSystemMessageParamClearAt {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaSystemMessageParamClearAt {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaSystemMessageParamClearAt {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaSystemMessageParamClearAt {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaSystemMessageParamClearAt {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaSystemMessageParamClearAt {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

impl<T: Into<BetaSystemMessageParamClearAt>> From<T> for Nullable<BetaSystemMessageParamClearAt> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// The type of the [`BetaSystemMessageParam::content`] field.
///
/// [`BetaSystemMessageParam::content`]: field@crate::types::beta::messages::BetaSystemMessageParam::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum BetaSystemMessageParamContent {
    /// A JSON string.
    Text(String),
    /// A JSON array.
    Blocks(Vec<BetaSystemMessageParamContentBlock>),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaSystemMessageParamContent {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Appends an item. If `self` is a string, even an empty one, it becomes the first item.
    pub fn push(&mut self, value: impl Into<BetaSystemMessageParamContentBlock>) {
        let value = value.into();
        match self {
            Self::Blocks(list) => list.push(value),
            Self::Text(text) => {
                *self = Self::Blocks(vec![std::mem::take(text).into(), value]);
            }
            Self::Unknown(kind) => kind.push(&value),
        }
    }
}

impl From<String> for BetaSystemMessageParamContent {
    #[inline]
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<&str> for BetaSystemMessageParamContent {
    #[inline]
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}

impl From<&String> for BetaSystemMessageParamContent {
    #[inline]
    fn from(value: &String) -> Self {
        Self::Text(value.into())
    }
}

impl TryFrom<serde_json::Value> for BetaSystemMessageParamContent {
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

impl<T: Into<BetaSystemMessageParamContentBlock>, const N: usize> From<[T; N]>
    for BetaSystemMessageParamContent
{
    fn from(values: [T; N]) -> Self {
        Self::Blocks(values.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<BetaSystemMessageParamContentBlock>> From<Vec<T>> for BetaSystemMessageParamContent {
    #[inline]
    fn from(values: Vec<T>) -> Self {
        Self::Blocks(values.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<BetaSystemMessageParamContentBlock>> FromIterator<T>
    for BetaSystemMessageParamContent
{
    fn from_iter<I: IntoIterator<Item = T>>(values: I) -> Self {
        Self::Blocks(values.into_iter().map(Into::into).collect())
    }
}

crate::optional::values!(BetaSystemMessageParamContent);

/// The element type carried by the [`BetaSystemMessageParamContent::Blocks`] variant.
///
/// [`BetaSystemMessageParamContent::Blocks`]: variant@crate::types::beta::messages::BetaSystemMessageParamContent::Blocks
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaSystemMessageParamContentBlock {
    /// `"type": "text"`
    #[wire("text")]
    Text(BetaTextBlockParam),
    /// Mid-conversation directive to make a tool available.
    ///
    /// `"type": "tool_addition"`
    #[wire("tool_addition")]
    ToolAddition(BetaRequestToolAdditionBlock),
    /// Mid-conversation directive to withdraw a tool.
    ///
    /// `"type": "tool_removal"`
    #[wire("tool_removal")]
    ToolRemoval(BetaRequestToolRemovalBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaSystemMessageParamContentBlock {
    /// Creates a value whose `type` field is `text`.
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text(BetaTextBlockParam::new(text))
    }

    /// Creates a value whose `type` field is `tool_addition`.
    ///
    /// Mid-conversation directive to make a tool available.
    #[must_use]
    pub fn tool_addition(tool: impl Into<BetaRequestToolAdditionBlockTool>) -> Self {
        Self::ToolAddition(BetaRequestToolAdditionBlock::new(tool))
    }

    /// Creates a value whose `type` field is `tool_removal`.
    ///
    /// Mid-conversation directive to withdraw a tool.
    #[must_use]
    pub fn tool_removal(tool: impl Into<BetaRequestToolRemovalBlockTool>) -> Self {
        Self::ToolRemoval(BetaRequestToolRemovalBlock::new(tool))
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
            Self::Text(_) => "text",
            Self::ToolAddition(_) => "tool_addition",
            Self::ToolRemoval(_) => "tool_removal",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `cache_control` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// [`field`](method@Self::field) still has the JSON.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn cache_control(&self) -> Option<Cow<'_, BetaCacheControl>> {
        match self {
            Self::Text(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::ToolAddition(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::ToolRemoval(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["cache_control"]).map(Cow::Owned)
            }
        }
    }
}

impl From<String> for BetaSystemMessageParamContentBlock {
    #[inline]
    fn from(value: String) -> Self {
        Self::Text(value.into())
    }
}

impl From<&str> for BetaSystemMessageParamContentBlock {
    #[inline]
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}

impl From<&String> for BetaSystemMessageParamContentBlock {
    #[inline]
    fn from(value: &String) -> Self {
        Self::Text(value.into())
    }
}

impl From<BetaTextBlockParam> for BetaSystemMessageParamContentBlock {
    #[inline]
    fn from(value: BetaTextBlockParam) -> Self {
        Self::Text(value)
    }
}

impl From<BetaRequestToolAdditionBlock> for BetaSystemMessageParamContentBlock {
    #[inline]
    fn from(value: BetaRequestToolAdditionBlock) -> Self {
        Self::ToolAddition(value)
    }
}

impl From<BetaRequestToolRemovalBlock> for BetaSystemMessageParamContentBlock {
    #[inline]
    fn from(value: BetaRequestToolRemovalBlock) -> Self {
        Self::ToolRemoval(value)
    }
}

impl TryFrom<serde_json::Value> for BetaSystemMessageParamContentBlock {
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

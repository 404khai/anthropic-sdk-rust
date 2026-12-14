// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Carried by the [`MessageParam::System`] variant.
///
/// On the wire: a JSON object with `"role": "system"`.
///
/// [`MessageParam::System`]: variant@crate::types::messages::MessageParam::System
#[derive(Clone, Object)]
#[wire(request, constant("role" = "system"))]
#[non_exhaustive]
pub struct SystemMessageParam {
    /// The `content` field.
    pub content: SystemMessageParamContent,
    pub(crate) rest: Rest,
}

impl SystemMessageParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(content: impl Into<SystemMessageParamContent>) -> Self {
        Self {
            content: content.into(),
            rest: Rest::NONE,
        }
    }

    /// Appends to [`content`](field@Self::content). If the field is a string, even an empty one, it
    /// becomes the first item.
    #[must_use]
    pub fn add_block(mut self, value: impl Into<SystemMessageParamContentBlock>) -> Self {
        self.content.push(value);
        self
    }
}

/// The type of the [`SystemMessageParam::content`] field.
///
/// [`SystemMessageParam::content`]: field@crate::types::messages::SystemMessageParam::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum SystemMessageParamContent {
    /// A JSON string.
    Text(String),
    /// A JSON array.
    Blocks(Vec<SystemMessageParamContentBlock>),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl SystemMessageParamContent {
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
    pub fn push(&mut self, value: impl Into<SystemMessageParamContentBlock>) {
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

impl From<String> for SystemMessageParamContent {
    #[inline]
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<&str> for SystemMessageParamContent {
    #[inline]
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}

impl From<&String> for SystemMessageParamContent {
    #[inline]
    fn from(value: &String) -> Self {
        Self::Text(value.into())
    }
}

impl TryFrom<serde_json::Value> for SystemMessageParamContent {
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

impl<T: Into<SystemMessageParamContentBlock>, const N: usize> From<[T; N]>
    for SystemMessageParamContent
{
    fn from(values: [T; N]) -> Self {
        Self::Blocks(values.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<SystemMessageParamContentBlock>> From<Vec<T>> for SystemMessageParamContent {
    #[inline]
    fn from(values: Vec<T>) -> Self {
        Self::Blocks(values.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<SystemMessageParamContentBlock>> FromIterator<T> for SystemMessageParamContent {
    fn from_iter<I: IntoIterator<Item = T>>(values: I) -> Self {
        Self::Blocks(values.into_iter().map(Into::into).collect())
    }
}

/// The element type carried by the [`SystemMessageParamContent::Blocks`] variant.
///
/// [`SystemMessageParamContent::Blocks`]: variant@crate::types::messages::SystemMessageParamContent::Blocks
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum SystemMessageParamContentBlock {
    /// `"type": "text"`
    #[wire("text")]
    Text(TextBlockParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl SystemMessageParamContentBlock {
    /// Creates a value whose `type` field is `text`.
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text(TextBlockParam::new(text))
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
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<String> for SystemMessageParamContentBlock {
    #[inline]
    fn from(value: String) -> Self {
        Self::Text(value.into())
    }
}

impl From<&str> for SystemMessageParamContentBlock {
    #[inline]
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}

impl From<&String> for SystemMessageParamContentBlock {
    #[inline]
    fn from(value: &String) -> Self {
        Self::Text(value.into())
    }
}

impl From<TextBlockParam> for SystemMessageParamContentBlock {
    #[inline]
    fn from(value: TextBlockParam) -> Self {
        Self::Text(value)
    }
}

impl TryFrom<serde_json::Value> for SystemMessageParamContentBlock {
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

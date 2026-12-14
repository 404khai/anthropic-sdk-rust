// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Content block in a tool result. Can be `text`, `image`, `document`, or `search_result`.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(both, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsToolResultContentBlock {
    /// Regular text content.
    ///
    /// `"type": "text"`
    #[wire("text")]
    Text(BetaManagedAgentsTextBlock),
    /// Image content specified directly as base64 data or as a reference via a URL.
    ///
    /// `"type": "image"`
    #[wire("image")]
    Image(BetaManagedAgentsImageBlock),
    /// Document content, either specified directly as base64 data, as text, or as a reference via a URL.
    ///
    /// `"type": "document"`
    #[wire("document")]
    Document(BetaManagedAgentsDocumentBlock),
    /// A block containing a web search result.
    ///
    /// `"type": "search_result"`
    #[wire("search_result")]
    SearchResult(BetaManagedAgentsSearchResultBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsToolResultContentBlock {
    /// Creates a value whose `type` field is `text`.
    ///
    /// Regular text content.
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text(BetaManagedAgentsTextBlock::new(text))
    }

    /// Creates a value whose `type` field is `image`.
    ///
    /// Image content specified directly as base64 data or as a reference via a URL.
    #[must_use]
    pub fn image(source: impl Into<BetaManagedAgentsImageSource>) -> Self {
        Self::Image(BetaManagedAgentsImageBlock::new(source))
    }

    /// Creates a value whose `type` field is `document`.
    ///
    /// Document content, either specified directly as base64 data, as text, or as a reference via a URL.
    #[must_use]
    pub fn document(source: impl Into<BetaManagedAgentsDocumentSource>) -> Self {
        Self::Document(BetaManagedAgentsDocumentBlock::new(source))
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
            Self::Image(_) => "image",
            Self::Document(_) => "document",
            Self::SearchResult(_) => "search_result",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `title` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn title(&self) -> Option<&str> {
        match self {
            Self::Document(value) => value.title.as_deref().into_option(),
            Self::SearchResult(value) => Some(value.title.as_str()),
            Self::Unknown(value) => value.as_json()["title"].as_str(),
            _ => None,
        }
    }
}

impl From<String> for BetaManagedAgentsToolResultContentBlock {
    #[inline]
    fn from(value: String) -> Self {
        Self::Text(value.into())
    }
}

impl From<&str> for BetaManagedAgentsToolResultContentBlock {
    #[inline]
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}

impl From<&String> for BetaManagedAgentsToolResultContentBlock {
    #[inline]
    fn from(value: &String) -> Self {
        Self::Text(value.into())
    }
}

impl From<BetaManagedAgentsTextBlock> for BetaManagedAgentsToolResultContentBlock {
    #[inline]
    fn from(value: BetaManagedAgentsTextBlock) -> Self {
        Self::Text(value)
    }
}

impl From<BetaManagedAgentsImageBlock> for BetaManagedAgentsToolResultContentBlock {
    #[inline]
    fn from(value: BetaManagedAgentsImageBlock) -> Self {
        Self::Image(value)
    }
}

impl From<BetaManagedAgentsDocumentBlock> for BetaManagedAgentsToolResultContentBlock {
    #[inline]
    fn from(value: BetaManagedAgentsDocumentBlock) -> Self {
        Self::Document(value)
    }
}

impl From<BetaManagedAgentsSearchResultBlock> for BetaManagedAgentsToolResultContentBlock {
    #[inline]
    fn from(value: BetaManagedAgentsSearchResultBlock) -> Self {
        Self::SearchResult(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsToolResultContentBlock {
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

crate::optional::text_items!(BetaManagedAgentsToolResultContentBlock);

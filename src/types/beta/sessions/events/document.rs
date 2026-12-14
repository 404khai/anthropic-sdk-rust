// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Document content, either specified directly as base64 data, as text, or as a reference via a URL.
///
/// On the wire: a JSON object with `"type": "document"`.
#[derive(Clone, Object)]
#[wire(both, tag = "document")]
#[non_exhaustive]
pub struct BetaManagedAgentsDocumentBlock {
    /// The source of the document data.
    #[wire(lazy)]
    pub source: BetaManagedAgentsDocumentSource,
    /// Additional context about the document for the model.
    pub context: Nullable<String>,
    /// The title of the document.
    pub title: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsDocumentBlock {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(source: impl Into<BetaManagedAgentsDocumentSource>) -> Self {
        Self {
            source: source.into(),
            context: Nullable::Unset,
            title: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Additional context about the document for the model.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn context(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.context = value.into();
        self
    }

    /// The title of the document.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn title(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.title = value.into();
        self
    }
}

/// Union type for document source variants.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(both, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsDocumentSource {
    /// Base64-encoded document data.
    ///
    /// `"type": "base64"`
    #[wire("base64")]
    Base64(BetaManagedAgentsBase64DocumentSource),
    /// Plain text document content.
    ///
    /// `"type": "text"`
    #[wire("text")]
    Text(BetaManagedAgentsPlainTextDocumentSource),
    /// Document referenced by URL.
    ///
    /// `"type": "url"`
    #[wire("url")]
    Url(BetaManagedAgentsUrlDocumentSource),
    /// Document referenced by file ID.
    ///
    /// `"type": "file"`
    #[wire("file")]
    File(BetaManagedAgentsFileDocumentSource),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsDocumentSource {
    /// Creates a value whose `type` field is `text`.
    ///
    /// Plain text document content.
    #[must_use]
    pub fn text(data: impl Into<String>) -> Self {
        Self::Text(BetaManagedAgentsPlainTextDocumentSource::new(data))
    }

    /// Creates a value whose `type` field is `url`.
    ///
    /// Document referenced by URL.
    #[must_use]
    pub fn url(url: impl Into<String>) -> Self {
        Self::Url(BetaManagedAgentsUrlDocumentSource::new(url))
    }

    /// Creates a value whose `type` field is `file`.
    ///
    /// Document referenced by file ID.
    #[must_use]
    pub fn file(file_id: impl Into<String>) -> Self {
        Self::File(BetaManagedAgentsFileDocumentSource::new(file_id))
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
            Self::Base64(_) => "base64",
            Self::Text(_) => "text",
            Self::Url(_) => "url",
            Self::File(_) => "file",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `data` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn data(&self) -> Option<&str> {
        match self {
            Self::Base64(value) => Some(value.data.as_str()),
            Self::Text(value) => Some(value.data.as_str()),
            Self::Unknown(value) => value.as_json()["data"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `media_type` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn media_type(&self) -> Option<&str> {
        match self {
            Self::Base64(value) => Some(value.media_type.as_str()),
            Self::Text(_) => Some("text/plain"),
            Self::Unknown(value) => value.as_json()["media_type"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaManagedAgentsBase64DocumentSource> for BetaManagedAgentsDocumentSource {
    #[inline]
    fn from(value: BetaManagedAgentsBase64DocumentSource) -> Self {
        Self::Base64(value)
    }
}

impl From<BetaManagedAgentsPlainTextDocumentSource> for BetaManagedAgentsDocumentSource {
    #[inline]
    fn from(value: BetaManagedAgentsPlainTextDocumentSource) -> Self {
        Self::Text(value)
    }
}

impl From<BetaManagedAgentsUrlDocumentSource> for BetaManagedAgentsDocumentSource {
    #[inline]
    fn from(value: BetaManagedAgentsUrlDocumentSource) -> Self {
        Self::Url(value)
    }
}

impl From<BetaManagedAgentsFileDocumentSource> for BetaManagedAgentsDocumentSource {
    #[inline]
    fn from(value: BetaManagedAgentsFileDocumentSource) -> Self {
        Self::File(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsDocumentSource {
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

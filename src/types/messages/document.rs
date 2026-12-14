// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The type of the [`WebFetchBlock::content`] field.
///
/// On the wire: a JSON object with `"type": "document"`.
///
/// [`WebFetchBlock::content`]: field@crate::types::messages::WebFetchBlock::content
#[derive(Clone, Object)]
#[wire(reply, tag = "document")]
#[non_exhaustive]
pub struct DocumentBlock {
    /// Citation configuration for the document
    #[wire(required, lazy)]
    pub citations: Option<CitationsConfig>,
    /// The `source` field.
    #[wire(lazy)]
    pub source: DocumentBlockSource,
    /// The title of the document
    #[wire(required)]
    pub title: Option<String>,
    pub(crate) rest: Rest,
}

/// The type of the [`DocumentBlock::source`] field.
///
/// [`DocumentBlock::source`]: field@crate::types::messages::DocumentBlock::source
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum DocumentBlockSource {
    /// `"type": "base64"`
    #[wire("base64")]
    Base64(Base64PdfSource),
    /// `"type": "text"`
    #[wire("text")]
    Text(PlainTextSource),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl DocumentBlockSource {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Base64(_) => "base64",
            Self::Text(_) => "text",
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
        }
    }
}

impl From<Base64PdfSource> for DocumentBlockSource {
    #[inline]
    fn from(value: Base64PdfSource) -> Self {
        Self::Base64(value)
    }
}

impl From<PlainTextSource> for DocumentBlockSource {
    #[inline]
    fn from(value: PlainTextSource) -> Self {
        Self::Text(value)
    }
}

/// Carried by the [`ContentBlockParam::Document`] and [`ToolResultBlockParamContentItem::Document`] variants.
///
/// Also the type of the [`WebFetchBlockParam::content`] field.
///
/// On the wire: a JSON object with `"type": "document"`.
///
/// [`ContentBlockParam::Document`]: variant@crate::types::messages::ContentBlockParam::Document
/// [`ToolResultBlockParamContentItem::Document`]: variant@crate::types::messages::ToolResultBlockParamContentItem::Document
/// [`WebFetchBlockParam::content`]: field@crate::types::messages::WebFetchBlockParam::content
#[derive(Clone, Object)]
#[wire(request, tag = "document")]
#[non_exhaustive]
pub struct DocumentBlockParam {
    /// The `source` field.
    pub source: DocumentBlockParamSource,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<CacheControl>,
    /// The `citations` field.
    pub citations: Nullable<CitationsConfigParam>,
    /// The `context` field.
    pub context: Nullable<String>,
    /// The `title` field.
    pub title: Nullable<String>,
    pub(crate) rest: Rest,
}

impl DocumentBlockParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(source: impl Into<DocumentBlockParamSource>) -> Self {
        Self {
            source: source.into(),
            cache_control: Nullable::Unset,
            citations: Nullable::Unset,
            context: Nullable::Unset,
            title: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<CacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }

    /// Sets [`citations`](field@Self::citations).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn citations(mut self, value: impl crate::IntoNullable<CitationsConfigParam>) -> Self {
        self.citations = value.into();
        self
    }

    /// Sets [`context`](field@Self::context).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn context(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.context = value.into();
        self
    }

    /// Sets [`title`](field@Self::title).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn title(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.title = value.into();
        self
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<DocumentBlock> for DocumentBlockParam {
    #[inline]
    fn from(value: DocumentBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            source: value.source.into(),
            cache_control: Nullable::Unset,
            citations: Nullable::some_or_unset(value.citations.map(Into::into)),
            context: Nullable::Unset,
            title: Nullable::some_or_unset(value.title),
            rest: value.rest.convert(DocumentBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// The type of the [`DocumentBlockParam::source`] field.
///
/// [`DocumentBlockParam::source`]: field@crate::types::messages::DocumentBlockParam::source
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum DocumentBlockParamSource {
    /// `"type": "base64"`
    #[wire("base64")]
    Base64(Base64PdfSource),
    /// `"type": "text"`
    #[wire("text")]
    Text(PlainTextSource),
    /// `"type": "content"`
    #[wire("content")]
    Content(ContentBlockSource),
    /// `"type": "url"`
    #[wire("url")]
    Url(UrlPdfSource),
    /// `"type": "file"`
    #[wire("file")]
    File(FileDocumentSource),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl DocumentBlockParamSource {
    /// Creates a value whose `type` field is `base64`.
    #[must_use]
    pub fn base64(data: impl Into<String>) -> Self {
        Self::Base64(Base64PdfSource::new(data))
    }

    /// Creates a value whose `type` field is `text`.
    #[must_use]
    pub fn text(data: impl Into<String>) -> Self {
        Self::Text(PlainTextSource::new(data))
    }

    /// Creates a value whose `type` field is `content`.
    #[must_use]
    pub fn content(content: impl Into<ContentBlockSourceContentUnion>) -> Self {
        Self::Content(ContentBlockSource::new(content))
    }

    /// Creates a value whose `type` field is `url`.
    #[must_use]
    pub fn url(url: impl Into<String>) -> Self {
        Self::Url(UrlPdfSource::new(url))
    }

    /// Creates a value whose `type` field is `file`.
    #[must_use]
    pub fn file(file_id: impl Into<String>) -> Self {
        Self::File(FileDocumentSource::new(file_id))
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
            Self::Content(_) => "content",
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
}

impl From<Base64PdfSource> for DocumentBlockParamSource {
    #[inline]
    fn from(value: Base64PdfSource) -> Self {
        Self::Base64(value)
    }
}

impl From<PlainTextSource> for DocumentBlockParamSource {
    #[inline]
    fn from(value: PlainTextSource) -> Self {
        Self::Text(value)
    }
}

impl From<ContentBlockSource> for DocumentBlockParamSource {
    #[inline]
    fn from(value: ContentBlockSource) -> Self {
        Self::Content(value)
    }
}

impl From<UrlPdfSource> for DocumentBlockParamSource {
    #[inline]
    fn from(value: UrlPdfSource) -> Self {
        Self::Url(value)
    }
}

impl From<FileDocumentSource> for DocumentBlockParamSource {
    #[inline]
    fn from(value: FileDocumentSource) -> Self {
        Self::File(value)
    }
}

impl TryFrom<serde_json::Value> for DocumentBlockParamSource {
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

/// Converts into the matching variant. If there is none, the value becomes `Unknown`, which serializes
/// to the same JSON as the original.
impl From<DocumentBlockSource> for DocumentBlockParamSource {
    #[inline]
    fn from(value: DocumentBlockSource) -> Self {
        match value {
            DocumentBlockSource::Base64(value) => Self::Base64(value),
            DocumentBlockSource::Text(value) => Self::Text(value),
            DocumentBlockSource::Unknown(value) => crate::wire::from_value(value.as_json().clone()),
        }
    }
}

/// The request's PDFs hold too much text, or its cited documents and web search results could be split
/// into too many sentences. Send less text.
///
/// On the wire: a JSON object with `"error_code": "document_text_limit_exceeded"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "document_text_limit_exceeded"))]
#[non_exhaustive]
pub struct DocumentTextLimitExceededErrorDetails {
    pub(crate) rest: Rest,
}

impl DocumentTextLimitExceededErrorDetails {
    /// Returns the `error_code` field. It is normally `document_text_limit_exceeded`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

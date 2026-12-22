// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Deserialize;
use serde_json::{Map, Value};

use super::accumulator::INVALID_JSON;
use crate::{
    Result,
    error::ParseJsonError,
    helpers::internal::json::from_json,
    types::messages::{
        Base64ImageSource, Base64ImageSourceMediaType, Base64PdfSource, ContentBlock,
        ContentBlockDelta, DocumentBlockParam, FileDocumentSource, FileImageSource,
        ImageBlockParam, Message, MessageStreamEvent, PlainTextSource, ServerToolUseBlock,
        ToolResultBlockParam, ToolResultBlockParamContent, ToolUseBlock, UrlImageSource,
        UrlPdfSource,
    },
};

mod beta;

impl Message {
    /// Returns the text of all text blocks in the message, concatenated.
    ///
    /// Thinking blocks, tool calls and other blocks are ignored.
    #[must_use]
    pub fn text(&self) -> String {
        let texts = self.content.iter().filter_map(|block| match block {
            ContentBlock::Text(block) => Some(block.text.as_str()),
            _ => None,
        });
        texts.collect()
    }

    /// Returns the calls to tools that your code runs, in order.
    ///
    /// Run them only if `stop_reason` is `tool_use`. After another stop reason, such as
    /// `max_tokens`, the last call may be cut off even if its input parses.
    ///
    /// Tool calls before the last
    /// [`fallback` block](https://platform.claude.com/docs/en/build-with-claude/refusals-and-fallback) are
    /// ignored, because they come from a model that refused. The API rejects them in a request, so
    /// remove them from `content` before you send the message back. To find the last `fallback`
    /// block, check `kind() == "fallback"`.
    #[must_use = "iterators do nothing unless consumed"]
    pub fn tool_uses(&self) -> impl DoubleEndedIterator<Item = &ToolUseBlock> {
        let blocks = self.last_attempt().iter();
        blocks.filter_map(|block| match block {
            ContentBlock::ToolUse(call) => Some(call),
            _ => None,
        })
    }
}

impl ToolUseBlock {
    /// Deserializes the input of this tool call into `T`.
    ///
    /// An empty input (`{}`) also deserializes into `()` or a unit struct.
    ///
    /// # Errors
    ///
    /// Returns a [`ParseJsonError`] if the input does not match `T` or is not a JSON object, for
    /// example because a streamed call was cut off. Without streaming, the input of a call that
    /// `max_tokens` cut off may still deserialize, so check `stop_reason`.
    ///
    /// Until its `content_block_stop` event, the input of a streamed call is usually `{}`, which
    /// may deserialize without an error.
    pub fn parse_input<'a, T: Deserialize<'a>>(&'a self) -> Result<T, ParseJsonError> {
        parse_input(&self.input)
    }

    /// Creates the `tool_result` block that returns `content` to the model as the result of
    /// this tool call. A `serde_json::Value` is sent as text.
    #[must_use]
    pub fn result(&self, content: impl Into<ToolResultBlockParamContent>) -> ToolResultBlockParam {
        let mut result = ToolResultBlockParam::new(&self.id).content(content);
        if let Some(toolset) = &self.toolset_name {
            result = result.toolset_name(toolset);
        }
        result
    }

    /// Creates a `tool_result` block with `is_error` set, which tells the model that this
    /// tool call failed. Put the error message in `content`, as text.
    #[must_use]
    pub fn error_result(
        &self,
        content: impl Into<ToolResultBlockParamContent>,
    ) -> ToolResultBlockParam {
        self.result(content).is_error(true)
    }
}

impl ServerToolUseBlock {
    /// Deserializes the input of this tool call into `T`.
    ///
    /// An empty input (`{}`) also deserializes into `()` or a unit struct.
    ///
    /// # Errors
    ///
    /// Returns a [`ParseJsonError`] if the input does not match `T` or is not a JSON object, for
    /// example because a streamed call was cut off. Without streaming, the input of a call that
    /// `max_tokens` cut off may still deserialize, so check `stop_reason`.
    ///
    /// Until its `content_block_stop` event, the input of a streamed call is usually `{}`, which
    /// may deserialize without an error.
    pub fn parse_input<'a, T: Deserialize<'a>>(&'a self) -> Result<T, ParseJsonError> {
        parse_input(&self.input)
    }
}

impl MessageStreamEvent {
    /// Returns the new text if this event is a `content_block_delta` whose delta is a
    /// `text_delta`, and `None` otherwise.
    #[must_use]
    #[doc(alias("text_stream", "next_text"))]
    pub fn text_delta(&self) -> Option<&str> {
        if let Self::ContentBlockDelta(event) = self
            && let ContentBlockDelta::Text(delta) = &event.delta
        {
            Some(&delta.text)
        } else {
            None
        }
    }
}

impl ImageBlockParam {
    /// Creates an image from raw bytes, such as the content of a file, and encodes them as
    /// base64.
    #[must_use]
    pub fn from_bytes(
        bytes: impl AsRef<[u8]>,
        media_type: impl Into<Base64ImageSourceMediaType>,
    ) -> Self {
        Self::from_base64(STANDARD.encode(bytes), media_type)
    }

    /// Creates an image from `data` that is already base64.
    #[must_use]
    pub fn from_base64(
        data: impl Into<String>,
        media_type: impl Into<Base64ImageSourceMediaType>,
    ) -> Self {
        let source = Base64ImageSource::builder()
            .data(data)
            .media_type(media_type)
            .build();
        Self::new(source)
    }

    /// Creates an image that the API fetches from `url`.
    #[must_use]
    pub fn from_url(url: impl Into<String>) -> Self {
        Self::new(UrlImageSource::new(url))
    }

    /// Creates an image from the id of a file uploaded with the
    /// [Files API](https://platform.claude.com/docs/en/build-with-claude/files).
    #[must_use]
    pub fn from_file_id(file_id: impl Into<String>) -> Self {
        Self::new(FileImageSource::new(file_id))
    }
}

impl DocumentBlockParam {
    /// Creates a document from the raw bytes of a PDF file, and encodes them as base64.
    #[must_use]
    pub fn from_pdf_bytes(bytes: impl AsRef<[u8]>) -> Self {
        Self::new(Base64PdfSource::new(STANDARD.encode(bytes)))
    }

    /// Creates a document from a PDF file whose `data` is already base64.
    #[must_use]
    pub fn from_pdf_base64(data: impl Into<String>) -> Self {
        Self::new(Base64PdfSource::new(data))
    }

    /// Creates a PDF document that the API fetches from `url`.
    #[must_use]
    pub fn from_pdf_url(url: impl Into<String>) -> Self {
        Self::new(UrlPdfSource::new(url))
    }

    /// Creates a document from the id of a file uploaded with the
    /// [Files API](https://platform.claude.com/docs/en/build-with-claude/files).
    #[must_use]
    pub fn from_file_id(file_id: impl Into<String>) -> Self {
        Self::new(FileDocumentSource::new(file_id))
    }

    /// Creates a plain text document.
    #[must_use]
    pub fn from_text(text: impl Into<String>) -> Self {
        Self::new(PlainTextSource::new(text))
    }
}

fn parse_input<'a, T: Deserialize<'a>>(input: &'a Value) -> Result<T, ParseJsonError> {
    let error =
        |source, text| ParseJsonError::new("the input of the tool call", source, text, None);
    if !input.is_object() {
        let source = serde::de::Error::custom("expected a JSON object");
        return Err(error(source, input.to_string()));
    }
    if let Some(text) = input[INVALID_JSON].as_str()
        && let Err(source) = crate::wire::from_str::<Map<_, _>>(text)
    {
        return Err(error(source, text.to_owned()));
    }
    crate::wire::refuse_reserved(input)
        .and_then(|()| from_json(input))
        .or_else(|source| match input.as_object() {
            // serde reads a unit struct only from `null`. The size rules out an `Option`, which
            // would become `None`.
            Some(fields) if fields.is_empty() && size_of::<T>() == 0 => {
                T::deserialize(&Value::Null).map_err(|_| source)
            }
            _ => Err(source),
        })
        .map_err(|source| error(source, input.to_string()))
}

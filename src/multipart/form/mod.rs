// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

#[cfg(test)]
mod tests;

use bytes::Bytes;

use super::{
    Upload,
    segments::{AbortSlot, Segment, body_of},
};
use crate::{
    dispatch::{FORM_STYLE, ParamStyle},
    error::RequestError,
    transport::Body,
    wire::View,
};

pub(super) const BOUNDARY_PREFIX: &str = "----formdata-";

/// A builder for a `multipart/form-data` body.
pub(crate) struct Form {
    boundary: String,
    style: ParamStyle,
    parts: Vec<Part>,
}

struct Part {
    name: String,
    contents: PartContents,
}

enum PartContents {
    Text(String),
    File(Upload),
}

pub(crate) enum FormBody {
    Buffered(Bytes),
    Streamed {
        body: Body,
        length: Option<u64>,
        aborted: AbortSlot,
    },
}

impl Form {
    pub(crate) fn new() -> Self {
        Self::with_boundary(generate_boundary())
    }

    pub(crate) fn with_boundary(boundary: impl Into<String>) -> Self {
        Self {
            boundary: boundary.into(),
            style: FORM_STYLE,
            parts: Vec::new(),
        }
    }

    pub(crate) fn content_type(&self) -> String {
        format!("multipart/form-data; boundary={}", self.boundary)
    }

    /// Returns the names of the SDK helpers that created the uploads, for the
    /// `x-stainless-helper` header.
    pub(crate) fn helpers(&self) -> impl Iterator<Item = &'static str> {
        self.parts.iter().filter_map(|part| match &part.contents {
            PartContents::File(upload) => upload.helper,
            PartContents::Text(_) => None,
        })
    }

    pub(crate) fn text(&mut self, name: impl Into<String>, value: impl Into<String>) {
        self.parts.push(Part {
            name: name.into(),
            contents: PartContents::Text(value.into()),
        });
    }

    pub(crate) fn file(&mut self, name: impl Into<String>, upload: Upload) {
        self.parts.push(Part {
            name: name.into(),
            contents: PartContents::File(upload),
        });
    }

    /// Appends one file part per upload, for a field that is a list of files.
    pub(crate) fn files(&mut self, name: &str, uploads: impl IntoIterator<Item = Upload>) {
        for (index, upload) in uploads.into_iter().enumerate() {
            self.file(self.style.item_name(name, index), upload);
        }
    }

    /// Appends the fields of an object as text parts.
    pub(crate) fn fields<'a>(&mut self, object: impl Into<View<'a>>) {
        let mut pairs = Vec::new();
        object.into().for_each_entry(|name, value| {
            self.style.encode(name.to_owned().into(), value, &mut pairs);
        });
        for (name, text) in pairs {
            self.text(name, text);
        }
    }

    pub(crate) fn into_body(self) -> Result<FormBody, RequestError> {
        let boundary = self.boundary;
        let mut segments = Vec::new();
        let mut buffer = Vec::new();
        for Part { name, contents } in self.parts {
            let disposition = format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"{}\"",
                escape(&name)
            );
            match contents {
                PartContents::Text(text) => {
                    buffer.extend(format!("{disposition}\r\n\r\n{text}").into_bytes());
                }
                PartContents::File(upload) => {
                    let content_type = upload.get_content_type();
                    // A line break would inject headers into the part.
                    if http::HeaderValue::from_str(content_type).is_err() {
                        return Err(RequestError::invalid_media_type(&upload.filename));
                    }
                    let filename = escape(&upload.filename);
                    buffer.extend(format!("{disposition}; filename=\"{filename}\"\r\n").bytes());
                    if !content_type.trim().is_empty() {
                        buffer.extend(format!("Content-Type: {content_type}\r\n").bytes());
                    }
                    buffer.extend_from_slice(b"\r\n");
                    match Segment::new(upload.contents, upload.filename) {
                        Segment::Bytes(bytes) => buffer.extend_from_slice(&bytes),
                        streamed => {
                            segments.push(Segment::Bytes(std::mem::take(&mut buffer).into()));
                            segments.push(streamed);
                        }
                    }
                }
            }
            buffer.extend_from_slice(b"\r\n");
        }
        buffer.extend(format!("--{boundary}--\r\n").into_bytes());
        if segments.is_empty() {
            return Ok(FormBody::Buffered(buffer.into()));
        }
        segments.push(Segment::Bytes(buffer.into()));
        let (body, length, aborted) = body_of(segments);
        Ok(FormBody::Streamed {
            body,
            length,
            aborted,
        })
    }
}

impl std::fmt::Debug for Form {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Form")
            .field("boundary", &self.boundary)
            .field("parts", &self.parts.len())
            .finish_non_exhaustive()
    }
}

/// Escapes quotes and line breaks as HTML forms do, and doubles backslashes.
fn escape(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '"' => escaped.push_str("%22"),
            '\r' => escaped.push_str("%0D"),
            '\n' => escaped.push_str("%0A"),
            // Servers treat a backslash as an escape, so a trailing one would escape the closing
            // quote.
            '\\' => escaped.push_str("\\\\"),
            other => escaped.push(other),
        }
    }
    escaped
}

fn generate_boundary() -> String {
    format!(
        "{BOUNDARY_PREFIX}{:016x}{:016x}",
        crate::random::u64(),
        crate::random::u64()
    )
}

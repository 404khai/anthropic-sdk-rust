// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use bytes::Bytes;

use crate::{
    error::RequestError,
    multipart::{AbortSlot, FormBody},
    transport::Body,
};

#[derive(Debug)]
pub(crate) enum RequestBody {
    Multipart(crate::multipart::Form),
    Bytes {
        bytes: Bytes,
        content_type: http::HeaderValue,
    },
    /// A stream can be sent only once, unless it can restart from the beginning.
    Stream {
        body: Body,
        content_type: http::HeaderValue,
        length: Option<u64>,
        aborted: AbortSlot,
    },
}

impl RequestBody {
    pub(crate) fn json(bytes: Vec<u8>) -> Self {
        Self::Bytes {
            bytes: bytes.into(),
            content_type: http::HeaderValue::from_static("application/json"),
        }
    }

    pub(crate) fn stream(body: Body, content_type: http::HeaderValue) -> Self {
        Self::Stream {
            length: http_body::Body::size_hint(&body).exact(),
            body,
            content_type,
            aborted: AbortSlot::default(),
        }
    }

    pub(crate) fn is_json(&self) -> bool {
        let Self::Bytes { content_type, .. } = self else {
            return false;
        };
        let mut parts = content_type.as_bytes().split(|byte| *byte == b';');
        let media_type = parts.next().unwrap_or_default().trim_ascii();
        media_type.eq_ignore_ascii_case(b"application/json")
    }

    /// Copies the body if it is in memory.
    pub(super) fn try_clone(&self) -> Option<Self> {
        match self {
            Self::Bytes {
                bytes,
                content_type,
            } => Some(Self::Bytes {
                bytes: bytes.clone(),
                content_type: content_type.clone(),
            }),
            _ => None,
        }
    }
}

/// A request body, encoded once per call.
pub(super) struct PreparedBody {
    /// `None` once a body that can be sent only once has been taken for sending.
    body: Option<Body>,
    content_type: http::HeaderValue,
    /// The length of a stream. If it is unknown, the stream is sent chunked.
    length: Option<u64>,
    aborted: AbortSlot,
}

impl PreparedBody {
    pub(super) fn new(body: RequestBody) -> Result<Self, RequestError> {
        let (body, content_type, length, aborted) = match body {
            RequestBody::Bytes {
                bytes,
                content_type,
            } => (bytes.into(), content_type, None, AbortSlot::default()),
            RequestBody::Stream {
                body,
                content_type,
                length,
                aborted,
            } => (body, content_type, length, aborted),
            RequestBody::Multipart(form) => {
                let content_type = http::HeaderValue::from_str(&form.content_type())
                    .expect("a generated boundary is a valid header value");
                match form.into_body()? {
                    FormBody::Buffered(bytes) => {
                        (bytes.into(), content_type, None, AbortSlot::default())
                    }
                    FormBody::Streamed {
                        body,
                        length,
                        aborted,
                    } => (body, content_type, length, aborted),
                }
            }
        };
        Ok(Self {
            body: Some(body),
            content_type,
            length,
            aborted,
        })
    }

    pub(super) fn content_type(&self) -> &http::HeaderValue {
        &self.content_type
    }

    pub(super) fn declared_length(&self) -> Option<u64> {
        self.length
    }

    pub(super) fn bytes(&self) -> Option<&Bytes> {
        self.body.as_ref()?.as_bytes()
    }

    pub(super) fn is_replayable(&self) -> bool {
        self.body
            .as_ref()
            .is_some_and(|body| body.as_bytes().is_some() || body.is_restartable())
    }

    /// Returns the error that aborted the upload. The transport's error may not include this cause.
    pub(super) fn failure(&self) -> Option<RequestError> {
        self.aborted.get().map(RequestError::upload_aborted)
    }

    pub(super) fn next_attempt(&mut self) -> Option<Body> {
        copy_or_take(&mut self.body)
    }
}

/// Copies the body, or takes it if it cannot be copied. Returns `None` once it has been taken.
pub(super) fn copy_or_take(body: &mut Option<Body>) -> Option<Body> {
    body.as_ref()
        .and_then(Body::try_clone)
        .or_else(|| body.take())
}

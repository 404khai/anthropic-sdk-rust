// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::fmt;

use bytes::Bytes;
use serde::de::DeserializeOwned;

use super::{LenientResponse, RawReply, Reader};
use crate::{
    dispatch::lossy_string,
    error::{BodyError, CallError, StreamError},
    streaming::{ByteStream, MaxEventSize, ServerSentEvents},
    transport::Body,
};

/// A successful response whose body has not been read, returned by [`Call::raw`](super::Call::raw).
///
/// ```no_run
/// # async fn run(client: anthropic::Client, params: anthropic::types::messages::MessageCreateParams) -> anthropic::Result<()> {
/// let response = client.messages().create(params).raw().await?;
/// println!("{:?}", response.request_id());
/// let reply = response.parse().await?;
/// # Ok(())
/// # }
/// ```
///
/// [`parse`](Self::parse) returns the call's usual result, a `T`. [`json`](Self::json),
/// [`text`](Self::text), [`bytes`](Self::bytes), [`into_stream`](Self::into_stream) and
/// [`into_events`](Self::into_events) return the body in other forms.
///
/// The request is not retried once the headers have arrived, so a connection error while reading
/// the body is returned to you. The [read timeout](super::Call::read_timeout) limits the wait for
/// each chunk of the body.
#[must_use = "dropping it cancels the request"]
pub struct ApiResponse<T> {
    reply: RawReply,
    /// Whether the whole body must be buffered before the `reader` field can decode it.
    buffers: bool,
    reader: Reader<T>,
}

impl<T> ApiResponse<T> {
    pub(super) fn new(reply: RawReply, buffers: bool, reader: Reader<T>) -> Self {
        if buffers {
            reply.span.received();
        }
        Self {
            reply,
            buffers,
            reader,
        }
    }

    /// Returns the status of the response. It can be compared with a number: `status() == 200`.
    #[must_use]
    pub fn status(&self) -> http::StatusCode {
        self.reply.head.status
    }

    /// Returns the headers of the response.
    #[must_use]
    pub fn headers(&self) -> &http::HeaderMap {
        &self.reply.head.headers
    }

    /// Returns the first value of a header, if it is present and valid UTF-8. The name is a
    /// `&str` or a constant from [`header`](crate::header).
    #[must_use]
    pub fn header(&self, name: impl http::header::AsHeaderName) -> Option<&str> {
        crate::dispatch::header_str(self.headers(), name)
    }

    /// Returns the id that the API assigned to the request. Include it when you report a
    /// problem with the request.
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        crate::dispatch::request_id(self.headers())
    }

    /// Returns the `anthropic-workspace-id` header of the response.
    #[doc(alias = "workspace_id")]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        self.header("anthropic-workspace-id")
    }

    /// Returns the HTTP version of the response.
    #[must_use]
    pub fn version(&self) -> http::Version {
        self.reply.head.version
    }

    /// Returns the method of the final request. A redirect can change the method.
    #[must_use]
    pub fn method(&self) -> &http::Method {
        &self.reply.target.method
    }

    /// Returns the final URL, after any redirects.
    #[must_use]
    pub fn url(&self) -> &str {
        &self.reply.target.url
    }

    /// Returns the number of retries before this response.
    #[must_use]
    pub fn retries_taken(&self) -> u32 {
        self.reply.retries_taken
    }

    /// Decodes the body into a `T`, the same value that the call returns without `raw()`.
    ///
    /// # Errors
    ///
    /// Returns [`StreamError::Event`] if the body is an API error that `T` cannot hold.
    ///
    /// Returns [`StreamError::Connection`] or [`StreamError::Timeout`] if reading the body fails, and
    /// [`StreamError::Decode`] if the body is too large or cannot be decoded as a `T`.
    pub async fn parse(self) -> Result<T, StreamError> {
        let reply = if self.buffers {
            self.reply.buffered().await.map_err(CallError::in_stream)?
        } else {
            self.reply
        };
        self.reader.finish(reply).map_err(CallError::in_stream)
    }

    /// Deserializes the body from JSON into any type, such as `serde_json::Value`. An empty body is
    /// treated as `null`, so it deserializes into `()` or an `Option`.
    ///
    /// # Errors
    ///
    /// Returns [`StreamError::Event`] if the body is an API error that `U` cannot hold.
    ///
    /// Returns [`StreamError::Connection`] or [`StreamError::Timeout`] if reading the body fails, and
    /// [`StreamError::Decode`] if the body is too large or cannot be deserialized as a `U`.
    pub async fn json<U: DeserializeOwned>(self) -> Result<U, StreamError> {
        let reply = self.reply.buffered().await.map_err(CallError::in_stream)?;
        let read = Reader(RawReply::json_or_empty).finish(reply);
        read.map_err(CallError::in_stream)
    }

    /// Reads the body as a string, replacing invalid UTF-8 with U+FFFD.
    ///
    /// # Errors
    ///
    /// Returns [`BodyError::Connection`] or [`BodyError::Timeout`] if reading the body fails.
    pub async fn text(self) -> Result<String, BodyError> {
        self.bytes().await.map(lossy_string)
    }

    /// Reads the body as bytes.
    ///
    /// # Errors
    ///
    /// Returns [`BodyError::Connection`] or [`BodyError::Timeout`] if reading the body fails.
    pub async fn bytes(self) -> Result<Bytes, BodyError> {
        self.into_stream().bytes().await
    }

    /// Converts the body into raw server-sent events without deserializing their data, for example
    /// to forward them to another client.
    pub fn into_events(self) -> ServerSentEvents {
        ServerSentEvents::from_stream(self.into_stream())
    }

    /// Converts the body into a stream of bytes.
    pub fn into_stream(self) -> ByteStream {
        ByteStream::from_response(self.reply.into_chunks())
    }
}

impl<T> From<ApiResponse<T>> for http::Response<Body> {
    fn from(response: ApiResponse<T>) -> Self {
        let stream = response.into_stream();
        let mut head = stream.head.clone();
        // A middleware can make its own call and return that response in place of the original
        // one. Remove the decoding settings of the middleware's call, so that those of the original
        // call apply.
        head.extensions.remove::<LenientResponse>();
        head.extensions.remove::<MaxEventSize>();
        Self::from_parts(head, Body::from_stream(stream))
    }
}

impl<T> fmt::Debug for ApiResponse<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ApiResponse")
            .field("status", &self.status())
            .field("request_id", &self.request_id())
            .finish_non_exhaustive()
    }
}

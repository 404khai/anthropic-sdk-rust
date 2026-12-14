// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{
    fmt,
    pin::Pin,
    task::{Context, Poll},
};

use bytes::Bytes;
use futures_util::{Stream, StreamExt, TryStreamExt};
use http_body_util::BodyExt;
use serde::de::DeserializeOwned;

use super::BoxError;
use crate::{
    error::{BodyError, BodyJsonError, CallError, ParseJsonError},
    multipart::Restart,
};

type BoxBody =
    Pin<Box<dyn http_body::Body<Data = Bytes, Error = BoxError> + Send + Sync + 'static>>;

/// The body of a request or a response: bytes in memory, or a stream.
///
/// A request body is usually in memory. It is a stream, which is read while the request is sent,
/// if it contains an [`Upload`](crate::Upload) of a reader, a stream or a large file, or if a
/// stream was passed to [`Call::body`](crate::Call::body).
///
/// `Body` implements [`http_body::Body`], so hyper and `reqwest::Body::wrap` accept it directly.
/// Reading a body through that trait, as an HTTP client does to send a request, consumes the body.
#[must_use]
pub struct Body(Inner);

enum Inner {
    Full(Option<Bytes>),
    Streaming(Streaming),
}

struct Streaming {
    body: BoxBody,
    restart: Option<Restart>,
    /// The length set by `with_length`.
    length: Option<u64>,
    /// The number of bytes not read yet, out of `length`.
    remaining: Option<u64>,
    bytes_since_pending: usize,
}

/// A body that never has to wait for data yields to the runtime after this many bytes, so that
/// timers and other tasks can run.
const YIELD_AFTER_BYTES: usize = 1 << 20;

/// Each frame counts as at least this many bytes toward `YIELD_AFTER_BYTES`, so that a long run of
/// empty frames also yields.
const MIN_FRAME_BYTES: usize = 16;

impl Body {
    /// Creates an empty body.
    pub const fn empty() -> Self {
        Self(Inner::Full(Some(Bytes::new())))
    }

    /// Wraps an [`http_body::Body`], such as hyper's or reqwest's.
    ///
    /// For a body that is not `Sync`, such as axum's, convert it into a stream of chunks and use
    /// [`from_stream`](Self::from_stream).
    pub fn new<B>(body: B) -> Self
    where
        B: http_body::Body<Data = Bytes> + Send + Sync + 'static,
        B::Error: Into<BoxError>,
    {
        Self(Inner::Streaming(Streaming {
            body: Box::pin(body.map_err(Into::into)),
            restart: None,
            length: None,
            remaining: None,
            bytes_since_pending: 0,
        }))
    }

    /// Wraps a stream of chunks.
    pub fn from_stream<S, D, E>(stream: S) -> Self
    where
        S: Stream<Item = Result<D, E>> + Send + 'static,
        D: Into<Bytes> + 'static,
        E: Into<BoxError> + 'static,
    {
        Self::new(http_body_util::StreamBody::new(
            sync_wrapper::SyncStream::new(
                stream
                    .fuse()
                    .map_ok(|chunk| http_body::Frame::data(chunk.into()))
                    .map_err(Into::into),
            ),
        ))
    }

    /// Returns the bytes if the body is in memory and has not been consumed.
    #[must_use]
    pub fn as_bytes(&self) -> Option<&Bytes> {
        match &self.0 {
            Inner::Full(bytes) => bytes.as_ref(),
            Inner::Streaming(..) => None,
        }
    }

    /// Converts the body into its bytes if it is in memory and has not been consumed.
    ///
    /// # Errors
    ///
    /// Returns the body unchanged if it is a stream or has been consumed.
    pub fn try_into_bytes(self) -> Result<Bytes, Self> {
        match self.0 {
            Inner::Full(Some(bytes)) => Ok(bytes),
            other => Err(Self(other)),
        }
    }

    /// Returns `true` if the body is a stream.
    #[must_use]
    pub fn is_streaming(&self) -> bool {
        matches!(self.0, Inner::Streaming(..))
    }

    /// Reads the whole body and returns its bytes.
    ///
    /// # Errors
    ///
    /// Returns an error if reading the stream fails, for example because the API call timed out.
    pub async fn bytes(self) -> Result<Bytes, BodyError> {
        self.collect_bytes()
            .await
            .map_err(|error| CallError::from_body("", error).in_body())
    }

    /// Reads the whole body and stores it in memory, so that it can be read again.
    ///
    /// There is no limit on the size.
    ///
    /// # Errors
    ///
    /// Returns an error if reading the stream fails, for example because the API call timed out.
    /// Later reads of the body then fail too.
    pub async fn buffer(&mut self) -> Result<&Bytes, BodyError> {
        static EMPTY: Bytes = Bytes::new();

        if self.is_streaming() {
            // This placeholder remains as the body if the read fails or is cancelled.
            let broken = futures_util::stream::iter([Err::<Bytes, _>(
                "an earlier read of the body failed or was cancelled",
            )]);
            let body = std::mem::replace(self, Self::from_stream(broken));
            *self = body.bytes().await?.into();
        }
        Ok(self.as_bytes().unwrap_or(&EMPTY))
    }

    /// Deserializes the body from JSON, and stores it in memory as [`buffer`](Self::buffer) does.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`buffer`](Self::buffer). Also returns [`BodyJsonError::ParseJson`] if the
    /// body cannot be deserialized into `T`.
    pub async fn json<T: DeserializeOwned>(&mut self) -> Result<T, BodyJsonError> {
        let text = crate::dispatch::json_text(self.buffer().await?);
        crate::wire::parse(&text)
            .map_err(|source| ParseJsonError::new("the body", source, text, None).into())
    }

    /// Returns a copy of the body, or `None` if the body cannot be copied.
    ///
    /// A body in memory can be copied until it is consumed. A request body that streams an
    /// [`Upload`](crate::Upload) of a file can be copied at any time, unless it also contains an
    /// upload of a reader or a stream. The copy reads the upload again from its beginning. A body
    /// created with [`new`](Self::new) or [`from_stream`](Self::from_stream) cannot be copied.
    #[must_use]
    pub fn try_clone(&self) -> Option<Self> {
        match &self.0 {
            Inner::Full(bytes) => bytes.clone().map(Self::from),
            Inner::Streaming(stream) => {
                let copy = Self::restartable(stream.restart.clone()?);
                Some(match stream.length {
                    Some(length) => copy.with_length(length),
                    None => copy,
                })
            }
        }
    }

    /// Converts the body into a stream of chunks, without trailers.
    pub fn into_stream(
        self,
    ) -> impl Stream<Item = Result<Bytes, BoxError>> + Send + Sync + Unpin + 'static {
        http_body_util::BodyDataStream::new(self)
    }

    /// Like [`bytes`](Self::bytes), but does not wrap the stream's error in a [`BodyError`].
    pub(crate) async fn collect_bytes(self) -> Result<Bytes, BoxError> {
        match self.0 {
            Inner::Full(bytes) => Ok(bytes.unwrap_or_default()),
            streaming @ Inner::Streaming(_) => Ok(Self(streaming).collect().await?.to_bytes()),
        }
    }

    /// Collects the body, or returns `None` if it is larger than `limit`.
    pub(crate) async fn collect_up_to(mut self, limit: usize) -> Result<Option<Bytes>, BoxError> {
        if http_body::Body::size_hint(&self).lower() > limit as u64 {
            return Ok(None);
        }
        if limit == usize::MAX || matches!(self.0, Inner::Full(_)) {
            return self.collect_bytes().await.map(Some);
        }
        let mut bytes = Vec::new();
        while let Some(frame) = self.frame().await {
            let chunk = frame?.into_data().unwrap_or_default();
            if chunk.len() > limit - bytes.len() {
                return Ok(None);
            }
            bytes.extend_from_slice(&chunk);
        }
        Ok(Some(bytes.into()))
    }

    /// Creates a streaming body. [`Body::try_clone`] copies it by starting it again.
    pub(crate) fn restartable(restart: Restart) -> Self {
        let mut body = restart.start();
        if let Inner::Streaming(stream) = &mut body.0 {
            stream.restart = Some(restart);
        }
        body
    }

    /// Sets the length of a stream and of its copies. The length is reported as the size hint.
    pub(crate) fn with_length(mut self, length: u64) -> Self {
        if let Inner::Streaming(stream) = &mut self.0 {
            stream.length = Some(length);
            stream.remaining = Some(length);
        }
        self
    }

    pub(crate) fn is_restartable(&self) -> bool {
        matches!(&self.0, Inner::Streaming(stream) if stream.restart.is_some())
    }
}

impl Default for Body {
    fn default() -> Self {
        Self::empty()
    }
}

impl fmt::Debug for Body {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            Inner::Full(Some(bytes)) if bytes.is_empty() => f.write_str("Body(empty)"),
            Inner::Full(Some(bytes)) => write!(f, "Body({} bytes)", bytes.len()),
            Inner::Full(None) => f.write_str("Body(consumed)"),
            Inner::Streaming(..) => f.write_str("Body(streaming)"),
        }
    }
}

impl http_body::Body for Body {
    type Data = Bytes;
    type Error = BoxError;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<http_body::Frame<Bytes>, BoxError>>> {
        match &mut self.0 {
            Inner::Full(bytes) => Poll::Ready(
                bytes
                    .take()
                    .filter(|b| !b.is_empty())
                    .map(|b| Ok(http_body::Frame::data(b))),
            ),
            Inner::Streaming(stream) => {
                if stream.bytes_since_pending >= YIELD_AFTER_BYTES {
                    stream.bytes_since_pending = 0;
                    #[cfg(feature = "test-util")]
                    super::mock::record_yield();
                    cx.waker().wake_by_ref();
                    return Poll::Pending;
                }
                #[cfg(feature = "test-util")]
                super::mock::clear_yield();
                let polled = stream.body.as_mut().poll_frame(cx);
                stream.bytes_since_pending = match &polled {
                    Poll::Ready(Some(Ok(frame))) => {
                        let len = frame.data_ref().map_or(0, Bytes::len);
                        // A transport would otherwise cut the body off at the declared length.
                        if stream.remaining.is_some_and(|left| left < len as u64) {
                            let error = "the body is longer than its content-length";
                            return Poll::Ready(Some(Err(error.into())));
                        }
                        stream.remaining = stream.remaining.map(|left| left - len as u64);
                        stream.bytes_since_pending + len.max(MIN_FRAME_BYTES)
                    }
                    _ => 0,
                };
                polled
            }
        }
    }

    fn is_end_stream(&self) -> bool {
        match &self.0 {
            Inner::Full(bytes) => bytes.as_ref().is_none_or(Bytes::is_empty),
            Inner::Streaming(stream) => stream.body.is_end_stream(),
        }
    }

    fn size_hint(&self) -> http_body::SizeHint {
        match &self.0 {
            Inner::Full(bytes) => {
                http_body::SizeHint::with_exact(bytes.as_ref().map_or(0, |b| b.len() as u64))
            }
            Inner::Streaming(stream) => stream
                .remaining
                .map_or_else(|| stream.body.size_hint(), http_body::SizeHint::with_exact),
        }
    }
}

impl From<Bytes> for Body {
    fn from(bytes: Bytes) -> Self {
        Self(Inner::Full(Some(bytes)))
    }
}

impl From<Vec<u8>> for Body {
    fn from(bytes: Vec<u8>) -> Self {
        Bytes::from(bytes).into()
    }
}

impl From<&'static [u8]> for Body {
    fn from(bytes: &'static [u8]) -> Self {
        Bytes::from_static(bytes).into()
    }
}

impl<const N: usize> From<&'static [u8; N]> for Body {
    fn from(bytes: &'static [u8; N]) -> Self {
        Bytes::from_static(bytes).into()
    }
}

impl From<serde_json::Value> for Body {
    fn from(json: serde_json::Value) -> Self {
        json.to_string().into()
    }
}

impl From<String> for Body {
    fn from(text: String) -> Self {
        Bytes::from(text).into()
    }
}

impl From<&'static str> for Body {
    fn from(text: &'static str) -> Self {
        Bytes::from_static(text.as_bytes()).into()
    }
}

impl From<()> for Body {
    fn from((): ()) -> Self {
        Self::empty()
    }
}

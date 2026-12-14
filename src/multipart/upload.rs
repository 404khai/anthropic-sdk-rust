// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{fmt, pin::Pin};

use bytes::Bytes;
use futures_util::{Stream, StreamExt};
use sync_wrapper::SyncStream;

#[cfg(all(feature = "rt-tokio", not(target_family = "wasm")))]
use super::files::{at_path, file_contents, file_name, read_tree};
use super::{
    FileRange,
    media_type::{DEFAULT_MEDIA_TYPE, is_media_type},
};
use crate::{streaming::ByteStream, transport::BoxError};

/// A file to upload: its contents, filename and media type.
///
/// Create an upload from a path, bytes, a reader or a stream. `Vec<u8>`, [`Bytes`] and
/// [`ByteStream`] also convert into an `Upload`, which then has an empty filename.
///
/// The media type is not guessed from the filename. It is `application/octet-stream` unless you
/// set it with [`content_type`](Self::content_type). An upload converted from a [`ByteStream`]
/// defaults to [`ByteStream::content_type`] instead, if that is a valid media type.
#[must_use]
pub struct Upload {
    pub(super) contents: Contents,
    pub(super) filename: String,
    pub(super) content_type: Option<String>,
    /// The name of the SDK helper that created the upload, sent in `x-stainless-helper`.
    pub(crate) helper: Option<&'static str>,
}

pub(super) type ChunkStream =
    SyncStream<Pin<Box<dyn Stream<Item = Result<Bytes, BoxError>> + Send>>>;

pub(super) enum Contents {
    Bytes(Bytes),
    /// A file on disk, which is read again when the request is retried.
    File(FileRange),
    /// A stream, which can be sent only once.
    Stream {
        stream: ChunkStream,
        length: Option<u64>,
    },
}

impl Contents {
    fn stream<S, D, E>(stream: S, length: Option<u64>) -> Self
    where
        S: Stream<Item = Result<D, E>> + Send + 'static,
        D: Into<Bytes> + 'static,
        E: Into<BoxError> + 'static,
    {
        let chunks = stream.map(|chunk| chunk.map(Into::into).map_err(Into::into));
        Self::Stream {
            stream: ChunkStream::new(Box::pin(chunks)),
            length,
        }
    }
}

impl Upload {
    /// Creates an upload from bytes in memory, such as a `Vec<u8>`, a `String`, [`Bytes`], a
    /// string or byte string literal, or the result of `include_bytes!`.
    ///
    /// A multipart request copies the bytes into its body, so prefer `from_path` for large files.
    ///
    /// ```
    /// use anthropic::Upload;
    ///
    /// let text = Upload::from_bytes("name,age\nAda,36\n", "people.csv");
    /// let bytes = Upload::from_bytes(b"\x89PNG", "empty.png");
    /// ```
    pub fn from_bytes(
        contents: impl AsRef<[u8]> + Send + 'static,
        filename: impl Into<String>,
    ) -> Self {
        Self::new(Contents::Bytes(Bytes::from_owner(contents)), filename)
    }

    /// Creates an upload from the file at `path`. The filename is the last component of the path.
    ///
    /// The file is read as described for [`from_file`](Self::from_file).
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be read or `path` has no file name. The error message
    /// includes the path, and `source()` returns the underlying OS error, if any.
    #[cfg(all(feature = "rt-tokio", not(target_family = "wasm")))]
    pub async fn from_path(path: impl AsRef<std::path::Path>) -> std::io::Result<Self> {
        let path = path.as_ref();
        let upload =
            async { Self::from_file(tokio::fs::File::open(path).await?, file_name(path)?).await };
        upload.await.map_err(at_path(path))
    }

    /// Creates an upload from an open Tokio or standard library file.
    ///
    /// The upload covers the file from its current position to its current end. This function
    /// requires a Tokio runtime.
    ///
    /// Small files (currently up to 256 KiB) and files without a length, such as pipes, are read
    /// into memory immediately. Larger files are read while the request is sent, and again on a
    /// retry, so do not modify them until the API call completes. On Windows, sending a larger
    /// file changes the file's position. Handles created with `File::try_clone` share that
    /// position.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be read.
    #[cfg(all(feature = "rt-tokio", not(target_family = "wasm")))]
    pub async fn from_file(
        file: impl Into<tokio::fs::File>,
        filename: impl Into<String>,
    ) -> std::io::Result<Self> {
        let file = file.into().into_std().await;
        Ok(Self::new(
            tokio::task::spawn_blocking(move || file_contents(file)).await??,
            filename,
        ))
    }

    /// Creates an upload for every file under the directory at `path`, sorted by filename.
    ///
    /// Each filename is the directory's name followed by the file's path within it, such as
    /// `greeting/scripts/run.py` for a directory named `greeting`. Hidden files are included, and
    /// symlinks to files within the directory are followed.
    ///
    /// The files are read into memory immediately, and a hard link is read like any file. Use a
    /// directory that only you can write to. This function requires a Tokio runtime.
    ///
    /// # Errors
    ///
    /// Returns an error that includes the path if:
    ///
    /// - an entry cannot be read, or
    /// - a symlink is broken, points outside the directory or points to a directory.
    #[cfg(all(feature = "rt-tokio", not(target_family = "wasm")))]
    #[doc(alias = "files_from_dir")]
    pub async fn from_dir(path: impl AsRef<std::path::Path>) -> std::io::Result<Vec<Self>> {
        let path = path.as_ref().to_owned();
        tokio::task::spawn_blocking(move || {
            let name = file_name(&path)
                .or_else(|_| file_name(&path.canonicalize()?))
                .map_err(at_path(&path))?;
            read_tree(path, name)
        })
        .await?
    }

    /// Creates an upload that streams from `reader`.
    ///
    /// The upload can be sent only once, as described for [`from_stream`](Self::from_stream).
    #[cfg(feature = "rt-tokio")]
    pub fn from_reader(
        reader: impl tokio::io::AsyncRead + Send + 'static,
        filename: impl Into<String>,
    ) -> Self {
        Self::from_stream(chunks_of(reader), filename)
    }

    /// Like [`from_reader`](Self::from_reader), for a reader that yields exactly `length` bytes. See
    /// [`from_stream_with_length`](Self::from_stream_with_length).
    #[cfg(feature = "rt-tokio")]
    pub fn from_reader_with_length(
        reader: impl tokio::io::AsyncRead + Send + 'static,
        length: u64,
        filename: impl Into<String>,
    ) -> Self {
        Self::from_stream_with_length(chunks_of(reader), length, filename)
    }

    /// Creates an upload from a stream, which is read while the request is sent.
    ///
    /// The upload can be sent only once. The request is not retried, and a redirect that requires
    /// resending the body, such as a 307, is returned as [`CallError::Api`](crate::CallError::Api).
    ///
    /// The time it takes to send the stream counts toward [`Call::timeout`](crate::Call::timeout).
    /// The request has no `content-length` header. If you know the length, use
    /// [`from_stream_with_length`](Self::from_stream_with_length).
    pub fn from_stream<S, D, E>(stream: S, filename: impl Into<String>) -> Self
    where
        S: Stream<Item = Result<D, E>> + Send + 'static,
        D: Into<Bytes> + 'static,
        E: Into<BoxError> + 'static,
    {
        Self::new(Contents::stream(stream, None), filename)
    }

    /// Like [`from_stream`](Self::from_stream), for a stream of exactly `length` bytes, so that the
    /// request can have a `content-length` header.
    ///
    /// If the stream has a different length, the request is aborted with
    /// [`RequestError::UploadLengthMismatch`](crate::error::RequestError::UploadLengthMismatch).
    pub fn from_stream_with_length<S, D, E>(
        stream: S,
        length: u64,
        filename: impl Into<String>,
    ) -> Self
    where
        S: Stream<Item = Result<D, E>> + Send + 'static,
        D: Into<Bytes> + 'static,
        E: Into<BoxError> + 'static,
    {
        Self::new(Contents::stream(stream, Some(length)), filename)
    }

    /// Returns a copy of the upload, or `None` if it can be sent only once because it was created
    /// from a reader, a stream or a [`ByteStream`].
    #[must_use]
    pub fn try_clone(&self) -> Option<Self> {
        Some(Self {
            contents: match &self.contents {
                Contents::Bytes(bytes) => Contents::Bytes(bytes.clone()),
                Contents::File(file) => Contents::File(file.clone()),
                Contents::Stream { .. } => return None,
            },
            filename: self.filename.clone(),
            content_type: self.content_type.clone(),
            helper: self.helper,
        })
    }

    /// Sets the filename. Double quotes, line breaks and backslashes in it are escaped in the
    /// request.
    pub fn filename(mut self, filename: impl Into<String>) -> Self {
        self.filename = filename.into();
        self
    }

    /// Sets the media type, such as `text/csv; charset=utf-8`. With an empty or blank string, a
    /// multipart request names no media type for the file.
    ///
    /// The SDK does not validate the value, except that an ASCII control character other than a
    /// tab, such as a line break, makes the API call fail with
    /// [`RequestError::InvalidMediaType`](crate::error::RequestError::InvalidMediaType).
    pub fn content_type(mut self, media_type: impl Into<String>) -> Self {
        self.content_type = Some(media_type.into());
        self
    }

    /// Returns the filename.
    #[must_use]
    pub fn get_filename(&self) -> &str {
        &self.filename
    }

    /// Returns the media type of the upload, which is `application/octet-stream` if none is set.
    #[must_use]
    pub fn get_content_type(&self) -> &str {
        self.content_type.as_deref().unwrap_or(DEFAULT_MEDIA_TYPE)
    }

    fn new(contents: Contents, filename: impl Into<String>) -> Self {
        Self {
            contents,
            filename: filename.into(),
            content_type: None,
            helper: None,
        }
    }
}

#[cfg(feature = "rt-tokio")]
fn chunks_of(
    reader: impl tokio::io::AsyncRead + Send + 'static,
) -> impl Stream<Item = std::io::Result<Bytes>> + Send + 'static {
    let mut reader = Box::pin(reader);
    let mut buffer = vec![0; 64 * 1024];
    futures_util::stream::poll_fn(move |cx| {
        let mut read = tokio::io::ReadBuf::new(&mut buffer);
        let result = std::task::ready!(reader.as_mut().poll_read(cx, &mut read));
        std::task::Poll::Ready(match result {
            Ok(()) if read.filled().is_empty() => None,
            result => Some(result.map(|()| Bytes::copy_from_slice(read.filled()))),
        })
    })
}

impl From<Bytes> for Upload {
    fn from(contents: Bytes) -> Self {
        Self::new(Contents::Bytes(contents), "")
    }
}

impl From<Vec<u8>> for Upload {
    fn from(contents: Vec<u8>) -> Self {
        Bytes::from(contents).into()
    }
}

/// Creates an upload from the body of a response, such as a file download. The body is uploaded
/// while it is still being downloaded, with the media type and length from the response headers.
/// An invalid media type is ignored, and so is the length if there is a `content-encoding` header.
///
/// If you already read part of the stream, the length from the headers is wrong. In that case,
/// pass the stream to [`Upload::from_stream`], which sets no length.
impl From<ByteStream> for Upload {
    fn from(download: ByteStream) -> Self {
        let content_type = download
            .content_type()
            .filter(|given| is_media_type(given))
            .map(str::to_owned);
        let length = download
            .content_length()
            .filter(|_| download.header(http::header::CONTENT_ENCODING).is_none());
        Self {
            content_type,
            ..Self::new(Contents::stream(download, length), "")
        }
    }
}

impl fmt::Debug for Upload {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut debug = f.debug_struct("Upload");
        debug
            .field("filename", &self.filename)
            .field("content_type", &self.get_content_type());
        match &self.contents {
            Contents::Bytes(bytes) => debug.field("bytes", &bytes.len()),
            Contents::File(file) => debug.field("file_length", &file.length()),
            Contents::Stream {
                length: Some(length),
                ..
            } => debug.field("stream_length", length),
            Contents::Stream { length: None, .. } => {
                debug.field("stream_length", &format_args!("unknown"))
            }
        };
        debug.finish_non_exhaustive()
    }
}

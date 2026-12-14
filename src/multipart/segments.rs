// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{
    collections::VecDeque,
    error::Error,
    fmt,
    sync::{Arc, OnceLock},
};

use bytes::Bytes;
use futures_util::{
    StreamExt,
    stream::{self, Fuse},
};

use super::{
    FileRange,
    upload::{ChunkStream, Contents},
};
use crate::transport::{Body, BoxError};

/// Records why a streamed body was aborted, because an HTTP/2 transport's error does not include
/// the body's error.
pub(crate) type AbortSlot = Arc<OnceLock<Aborted>>;

#[derive(Debug)]
pub(crate) enum Aborted {
    Length(LengthMismatch),
    Read {
        filename: String,
        error: Arc<dyn Error + Send + Sync>,
    },
}

impl Aborted {
    fn to_error(&self) -> BoxError {
        match self {
            Self::Length(mismatch) => mismatch.clone().into(),
            Self::Read { error, .. } => Arc::clone(error).into(),
        }
    }
}

impl fmt::Display for Aborted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length(mismatch) => mismatch.fmt(f),
            Self::Read { filename, error } => write!(
                f,
                "could not read upload {filename:?}, so the request was aborted: {error}"
            ),
        }
    }
}

/// Returns the body, its length if all segments have one, and its [`AbortSlot`].
pub(super) fn body_of(segments: Vec<Segment>) -> (Body, Option<u64>, AbortSlot) {
    let aborted = AbortSlot::default();
    let length = segments
        .iter()
        .try_fold(0u64, |total, segment| total.checked_add(segment.length()?));
    let body = if segments
        .iter()
        .any(|segment| matches!(segment, Segment::Stream(_)))
    {
        stream_of(segments.into(), Arc::clone(&aborted))
    } else {
        Body::restartable(Restart {
            segments: segments.into(),
            aborted: Arc::clone(&aborted),
        })
    };
    (body, length, aborted)
}

/// The parts of a body that can be sent again from its beginning.
#[derive(Clone)]
pub(crate) struct Restart {
    /// Never contains a `Segment::Stream`, which cannot be copied.
    segments: Arc<[Segment]>,
    aborted: AbortSlot,
}

impl Restart {
    pub(crate) fn start(&self) -> Body {
        let segments = self.segments.iter().filter_map(Segment::try_clone);
        stream_of(segments.collect(), Arc::clone(&self.aborted))
    }
}

fn stream_of(segments: VecDeque<Segment>, aborted: AbortSlot) -> Body {
    Body::from_stream(stream::unfold(
        (segments, aborted),
        |(mut segments, aborted)| async move {
            loop {
                let next = match segments.pop_front()? {
                    Segment::Bytes(bytes) => (!bytes.is_empty()).then_some(Ok(bytes)),
                    Segment::File { file, filename } => {
                        segments.push_front(Segment::Stream(Source {
                            declared: Some(file.length()),
                            stream: file.chunks().fuse(),
                            filename,
                            produced: 0,
                            on_disk: true,
                        }));
                        None
                    }
                    Segment::Stream(mut source) => {
                        let next = source.next().await;
                        if let Some(Ok(_)) = &next {
                            segments.push_front(Segment::Stream(source));
                        }
                        next
                    }
                };
                match next {
                    None => {}
                    Some(Ok(chunk)) => return Some((Ok(chunk), (segments, aborted))),
                    // The remaining segments are dropped, so that the server never receives a
                    // complete body.
                    Some(Err(reason)) => {
                        let error = reason.to_error();
                        let _ = aborted.set(reason);
                        return Some((Err(error), (VecDeque::new(), aborted)));
                    }
                }
            }
        },
    ))
}

pub(super) enum Segment {
    Bytes(Bytes),
    /// A file on disk, which is not read until the earlier segments have been sent.
    File {
        file: FileRange,
        filename: String,
    },
    Stream(Source),
}

impl Segment {
    pub(super) fn new(contents: Contents, filename: String) -> Self {
        match contents {
            Contents::Bytes(bytes) => Self::Bytes(bytes),
            Contents::File(file) => Self::File { file, filename },
            Contents::Stream { stream, length } => Self::Stream(Source {
                stream: stream.fuse(),
                filename,
                declared: length,
                produced: 0,
                on_disk: false,
            }),
        }
    }

    fn length(&self) -> Option<u64> {
        match self {
            Self::Bytes(bytes) => Some(bytes.len() as u64),
            Self::File { file, .. } => Some(file.length()),
            Self::Stream(source) => source.declared,
        }
    }

    fn try_clone(&self) -> Option<Self> {
        match self {
            Self::Bytes(bytes) => Some(Self::Bytes(bytes.clone())),
            Self::File { file, filename } => Some(Self::File {
                file: file.clone(),
                filename: filename.clone(),
            }),
            Self::Stream(_) => None,
        }
    }
}

pub(super) struct Source {
    stream: Fuse<ChunkStream>,
    filename: String,
    declared: Option<u64>,
    produced: u64,
    on_disk: bool,
}

impl Source {
    async fn next(&mut self) -> Option<Result<Bytes, Aborted>> {
        let next = self.read().await;
        // A transport stops reading at the declared length and would not notice extra bytes. To
        // detect them, the chunk that reaches that length is held back until the stream ends.
        if matches!(next, Some(Ok(_))) && self.declared == Some(self.produced) {
            while let Some(more) = self.read().await {
                if more.is_err() {
                    return Some(more);
                }
            }
        }
        next
    }

    async fn read(&mut self) -> Option<Result<Bytes, Aborted>> {
        match self.stream.next().await {
            Some(Ok(chunk)) => {
                self.produced = self.produced.saturating_add(chunk.len() as u64);
                match self.declared {
                    Some(declared) if self.produced > declared => {
                        Some(Err(self.mismatch(declared)))
                    }
                    _ => Some(Ok(chunk)),
                }
            }
            Some(Err(error)) => Some(Err(Aborted::Read {
                filename: self.filename.clone(),
                error: error.into(),
            })),
            None => match self.declared {
                Some(declared) if self.produced < declared => Some(Err(self.mismatch(declared))),
                _ => None,
            },
        }
    }

    fn mismatch(&self, declared: u64) -> Aborted {
        Aborted::Length(LengthMismatch {
            filename: self.filename.clone(),
            declared,
            produced: self.produced,
            on_disk: self.on_disk,
        })
    }
}

/// The error for a stream whose length differs from its declared length, or a file that shrank.
#[derive(Clone, Debug, thiserror::Error)]
pub(crate) struct LengthMismatch {
    pub(crate) filename: String,
    pub(crate) declared: u64,
    pub(crate) produced: u64,
    pub(crate) on_disk: bool,
}

impl fmt::Display for LengthMismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            filename,
            declared,
            produced,
            on_disk,
        } = self;
        if *on_disk {
            write!(
                f,
                "the file {filename:?} shrank before it was sent: only {produced} of {declared} bytes could be read, so the request was aborted"
            )
        } else if produced > declared {
            write!(
                f,
                "streamed upload {filename:?} produced more than the {declared} bytes it declared, so the request was aborted; a declared length must be exact"
            )
        } else {
            write!(
                f,
                "streamed upload {filename:?} ended after {produced} of the {declared} bytes it declared, so the request was aborted; a declared length must be exact"
            )
        }
    }
}

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{
    error::Error,
    fmt,
    fs::File,
    io,
    path::{Path, PathBuf},
    sync::Arc,
};

use bytes::Bytes;

use super::{
    Upload,
    upload::{ChunkStream, Contents},
};

const CHUNK_SIZE: u64 = 256 * 1024;

/// The bytes of an open file from `start` up to `end`.
#[derive(Clone)]
pub(super) struct FileRange {
    pub(super) file: Arc<File>,
    pub(super) start: u64,
    pub(super) end: u64,
}

impl FileRange {
    pub(super) fn length(&self) -> u64 {
        self.end.saturating_sub(self.start)
    }

    /// Reads the range by offset, so that several streams can read the file at the same time.
    pub(super) fn chunks(self) -> ChunkStream {
        let chunks = futures_util::stream::try_unfold(self, |mut rest| async move {
            let chunk = rest.first_chunk().await?;
            rest.start += chunk.len() as u64;
            Ok((!chunk.is_empty()).then_some((chunk, rest)))
        });
        ChunkStream::new(Box::pin(chunks))
    }

    async fn first_chunk(&self) -> io::Result<Bytes> {
        let range = self.clone();
        let read = move || read_chunk(&range.file, range.start, range.length().min(CHUNK_SIZE));
        // A custom transport may poll the body outside a Tokio runtime, where `spawn_blocking` is
        // not available.
        match tokio::runtime::Handle::try_current() {
            Ok(runtime) => yielding(runtime.spawn_blocking(read)).await?,
            Err(_) => read(),
        }
    }
}

pub(super) fn file_name(path: &Path) -> io::Result<String> {
    let name = path.file_name().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "the path does not end in a file name",
        )
    })?;
    Ok(name.to_string_lossy().into_owned())
}

/// Returns a function that adds `path` to an error's message and keeps its `ErrorKind`.
pub(crate) fn at_path(path: &Path) -> impl Fn(io::Error) -> io::Error {
    move |error| {
        let path = path.to_owned();
        io::Error::new(error.kind(), PathError { path, error })
    }
}

#[derive(Debug)]
struct PathError {
    path: PathBuf,
    error: io::Error,
}

impl fmt::Display for PathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path.display(), self.error)
    }
}

impl Error for PathError {
    /// Returns an OS error as the source even though the message already includes it, because
    /// callers have no other way to reach its `raw_os_error`.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self.error.raw_os_error() {
            Some(_) => Some(&self.error),
            None => self.error.source(),
        }
    }
}

pub(super) fn file_contents(mut file: File) -> io::Result<Contents> {
    use io::{Read, Seek, SeekFrom};

    let metadata = file.metadata()?;
    let Some(start) = file.stream_position().ok().filter(|_| metadata.is_file()) else {
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        return Ok(Contents::Bytes(bytes.into()));
    };
    let end = metadata.len();
    let small = if end <= CHUNK_SIZE {
        Some(read_all(&file, start)?)
    } else {
        // Fails early if the file is not readable.
        read_chunk(&file, start, 1)?;
        None
    };
    if cfg!(windows) {
        file.seek(SeekFrom::Start(start))?;
    }
    if let Some(bytes) = small {
        return Ok(Contents::Bytes(bytes.into()));
    }
    let file = Arc::new(file);
    Ok(Contents::File(FileRange { file, start, end }))
}

/// Awaits a disk read, and tells the test timer `InstantSleep` not to fire during the read.
async fn yielding<T>(reading: impl Future<Output = T>) -> T {
    let mut reading = std::pin::pin!(reading);
    std::future::poll_fn(|cx| {
        let polled = reading.as_mut().poll(cx);
        #[cfg(feature = "test-util")]
        if polled.is_pending() {
            crate::transport::mock::record_yield();
        }
        polled
    })
    .await
}

/// Reads until the end of the file instead of trusting its length, which files under /proc and
/// /sys misreport.
fn read_all(file: &File, start: u64) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    loop {
        let chunk = read_chunk(file, start + bytes.len() as u64, CHUNK_SIZE)?;
        if chunk.is_empty() {
            return Ok(bytes);
        }
        bytes.extend_from_slice(&chunk);
    }
}

/// Reads up to `limit` bytes at `offset`. On Windows, this moves the file cursor.
pub(super) fn read_chunk(file: &File, offset: u64, limit: u64) -> io::Result<Bytes> {
    let mut chunk = vec![0; usize::try_from(limit).unwrap_or(usize::MAX)];
    #[cfg(unix)]
    let read = std::os::unix::fs::FileExt::read_at(file, &mut chunk, offset)?;
    #[cfg(windows)]
    let read = std::os::windows::fs::FileExt::seek_read(file, &mut chunk, offset)?;
    chunk.truncate(read);
    Ok(chunk.into())
}

pub(super) fn read_tree(root: PathBuf, name: String) -> io::Result<Vec<Upload>> {
    let mut uploads = Vec::new();
    let canonical_root = root.canonicalize().map_err(at_path(&root))?;
    let mut directories = vec![(root, canonical_root.clone(), name)];
    while let Some((display_path, directory, name)) = directories.pop() {
        let with_path = at_path(&display_path);
        for entry in std::fs::read_dir(&directory).map_err(&with_path)? {
            let entry = entry.map_err(&with_path)?;
            let path = display_path.join(entry.file_name());
            let name = format!("{name}/{}", entry.file_name().to_string_lossy());
            let target = entry.path().canonicalize().map_err(at_path(&path))?;
            if !target.starts_with(&canonical_root) {
                let outside = io::Error::other("a symlink points outside the uploaded directory");
                return Err(at_path(&path)(outside));
            }
            let metadata = target.metadata().map_err(at_path(&path))?;
            if metadata.is_dir() {
                if entry.file_type().map_err(at_path(&path))?.is_symlink() {
                    let linked = io::Error::other("a symlink leads to a directory");
                    return Err(at_path(&path)(linked));
                }
                directories.push((path, target, name));
            } else if metadata.is_file() {
                let contents = std::fs::read(&target).map_err(at_path(&path))?;
                uploads.push(Upload::from_bytes(contents, name));
            }
        }
    }
    uploads.sort_by(|a, b| a.filename.cmp(&b.filename));
    Ok(uploads)
}

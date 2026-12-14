// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! File uploads and `multipart/form-data` encoding.

#[cfg(all(feature = "rt-tokio", not(target_family = "wasm")))]
mod files;
mod form;
pub(crate) mod media_type;
#[cfg(any(not(feature = "rt-tokio"), target_family = "wasm"))]
mod no_files;
mod segments;
#[cfg(test)]
mod tests;
mod upload;

#[cfg(all(feature = "rt-tokio", not(target_family = "wasm")))]
use self::files::FileRange;
#[cfg(all(feature = "rt-tokio", not(target_family = "wasm")))]
pub(crate) use self::files::at_path;
#[cfg(any(not(feature = "rt-tokio"), target_family = "wasm"))]
use self::no_files::FileRange;
pub use self::upload::Upload;
pub(crate) use self::{
    form::{Form, FormBody},
    segments::{AbortSlot, Aborted, Restart},
};

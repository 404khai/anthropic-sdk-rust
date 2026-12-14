// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A stand-in for builds that cannot read files.

use std::convert::Infallible;

use super::upload::ChunkStream;

/// Cannot be created. It is not an empty enum, because the compiler would then warn about
/// unreachable code where it is used.
#[derive(Clone)]
pub(super) struct FileRange(Infallible);

impl FileRange {
    pub(super) fn length(&self) -> u64 {
        match self.0 {}
    }

    pub(super) fn chunks(self) -> ChunkStream {
        match self.0 {}
    }
}

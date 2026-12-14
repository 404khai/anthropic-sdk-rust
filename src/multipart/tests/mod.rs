// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

mod streams;
mod uploads;

use super::{form::*, media_type::*, segments::LengthMismatch, upload::*, *};
use bytes::Bytes;
use futures_util::StreamExt;

/// Drives a form body to completion, whichever shape it took.
async fn collect(body: FormBody) -> (Vec<u8>, Option<u64>, bool) {
    match body {
        FormBody::Buffered(bytes) => (bytes.to_vec(), Some(bytes.len() as u64), false),
        FormBody::Streamed { body, length, .. } => {
            let mut stream = body.into_stream().boxed();
            let mut out = Vec::new();
            while let Some(chunk) = stream.next().await {
                out.extend_from_slice(&chunk.expect("no source error"));
            }
            (out, length, true)
        }
    }
}

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::{RawReply, ReplyBody};
use crate::error::CallError;

/// The function that converts a response into the result of a call.
pub(crate) struct Reader<T>(pub(super) fn(RawReply) -> Result<T, CallError>);

impl<T> Reader<T> {
    /// Decodes the response and ends the call's telemetry span, unless the body is still streaming.
    pub(super) fn finish(self, reply: RawReply) -> Result<T, CallError> {
        if !reply.span.is_recording() {
            return self.read(reply);
        }
        let span = reply.span.clone();
        let body = match &reply.body {
            ReplyBody::Buffered(bytes) => Some(bytes.clone()),
            ReplyBody::Streaming(_) => None,
        };
        let result = self.read(reply);
        match (body, &result) {
            (Some(body), _) => span.replied(&body, result.as_ref().err()),
            (None, Err(error)) => span.fail(error),
            (None, Ok(_)) => {}
        }
        result
    }

    fn read(self, reply: RawReply) -> Result<T, CallError> {
        (self.0)(reply)
    }
}

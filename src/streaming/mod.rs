// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Streaming responses.
//!
//! Awaiting an API method that streams its response returns one of these types, or a stream that
//! wraps one:
//!
//! - [`EventStream`] yields server-sent events.
//! - [`MessageStream`] yields the events of a message, and builds the message. To get one, call
//!   [`accumulate`](crate::Call::accumulate) on a `create_stream` call.
//! - [`JsonlStream`] yields the values of a JSON Lines body, which has one JSON value per line.
//! - [`ByteStream`] yields the chunks of a binary body, such as a file download.
//!
//! Read a stream by calling its `try_next()` method in a loop, or use it as a
//! [`Stream`](futures_util::Stream). The status and headers of the response are available before
//! the first item is read. Dropping the stream cancels the request.
//!
//! [`MessageAccumulator`] builds a message from events that you got elsewhere.
//!
//! To forward or rewrite events without deserializing them, use [`ServerSentEvents`].

mod bytes;
mod events;
mod lines;
mod sse;
#[cfg(test)]
mod tests;

pub(crate) use self::{
    bytes::BodyChunks,
    events::{inspect_events, json_line},
};
pub use self::{
    bytes::ByteStream,
    events::EventStream,
    lines::JsonlStream,
    sse::{ServerSentEvent, ServerSentEvents},
};

pub use crate::helpers::streams::*;

/// The client's limit on the size of an event or a line, stored in the extensions of the request
/// and the response if the client set one.
#[derive(Clone, Copy)]
pub(crate) struct MaxEventSize(pub(crate) usize);

impl MaxEventSize {
    pub(crate) fn of(extensions: &http::Extensions) -> usize {
        let limit = extensions.get::<Self>();
        limit.map_or(crate::Client::DEFAULT_MAX_EVENT_BYTES, |limit| limit.0)
    }
}

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The types that `crate::streaming` re-exports.

pub use super::messages::{
    accumulator::{AccumulateError, MessageAccumulator, MessageEvent},
    stream::MessageStream,
};
use crate::types::beta::messages::BetaMessageStreamEvent;

/// A stream of the events of a beta message, which also builds the message. See [`MessageStream`]
/// for its methods.
pub type BetaMessageStream = MessageStream<BetaMessageStreamEvent>;

/// Builds a beta message from the events of its stream. See [`MessageAccumulator`] for its methods.
///
/// If the request enables `resumption`, a block that was cut off moves from the message's `content`
/// to its `incomplete_content`.
pub type BetaMessageAccumulator = MessageAccumulator<BetaMessageStreamEvent>;

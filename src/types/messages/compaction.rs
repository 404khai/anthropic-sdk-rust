// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// `messages` holds more than one `compaction` block with content. Send only the block the conversation
/// returned last.
///
/// On the wire: a JSON object with `"error_code": "compaction_block_ambiguous"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "compaction_block_ambiguous"))]
#[non_exhaustive]
pub struct CompactionBlockAmbiguousErrorDetails {
    pub(crate) rest: Rest,
}

impl CompactionBlockAmbiguousErrorDetails {
    /// Returns the `error_code` field. It is normally `compaction_block_ambiguous`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The `compaction` block is not the first block of the conversation, or is in a `system` message.
///
/// On the wire: a JSON object with `"error_code": "compaction_block_misplaced"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "compaction_block_misplaced"))]
#[non_exhaustive]
pub struct CompactionBlockMisplacedErrorDetails {
    pub(crate) rest: Rest,
}

impl CompactionBlockMisplacedErrorDetails {
    /// Returns the `error_code` field. It is normally `compaction_block_misplaced`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The `compaction` block's `content` differs from the text its `signature` recorded.
///
/// On the wire: a JSON object with `"error_code": "compaction_content_mismatch"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "compaction_content_mismatch"))]
#[non_exhaustive]
pub struct CompactionContentMismatchErrorDetails {
    pub(crate) rest: Rest,
}

impl CompactionContentMismatchErrorDetails {
    /// Returns the `error_code` field. It is normally `compaction_content_mismatch`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The compaction request ends on an `assistant` turn that is not finished.
///
/// On the wire: a JSON object with `"error_code": "compaction_incomplete_turn"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "compaction_incomplete_turn"))]
#[non_exhaustive]
pub struct CompactionIncompleteTurnErrorDetails {
    pub(crate) rest: Rest,
}

impl CompactionIncompleteTurnErrorDetails {
    /// Returns the `error_code` field. It is normally `compaction_incomplete_turn`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// `messages` holds no `user` or `assistant` content to summarize or adopt.
///
/// On the wire: a JSON object with `"error_code": "compaction_nothing_to_summarize"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "compaction_nothing_to_summarize"))]
#[non_exhaustive]
pub struct CompactionNothingToSummarizeErrorDetails {
    pub(crate) rest: Rest,
}

impl CompactionNothingToSummarizeErrorDetails {
    /// Returns the `error_code` field. It is normally `compaction_nothing_to_summarize`, but a newer
    /// version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The `compaction` block's `signature` does not verify.
///
/// On the wire: a JSON object with `"error_code": "compaction_signature_invalid"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "compaction_signature_invalid"))]
#[non_exhaustive]
pub struct CompactionSignatureInvalidErrorDetails {
    pub(crate) rest: Rest,
}

impl CompactionSignatureInvalidErrorDetails {
    /// Returns the `error_code` field. It is normally `compaction_signature_invalid`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The conversation references more distinct tools than a `compaction` block can record.
///
/// On the wire: a JSON object with `"error_code": "compaction_too_many_tool_references"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "compaction_too_many_tool_references"))]
#[non_exhaustive]
pub struct CompactionTooManyToolReferencesErrorDetails {
    pub(crate) rest: Rest,
}

impl CompactionTooManyToolReferencesErrorDetails {
    /// Returns the `error_code` field. It is normally `compaction_too_many_tool_references`, but a newer
    /// version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The `compaction` block's `tool_changes` differs from what was returned with the block.
///
/// On the wire: a JSON object with `"error_code": "compaction_tool_changes_mismatch"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "compaction_tool_changes_mismatch"))]
#[non_exhaustive]
pub struct CompactionToolChangesMismatchErrorDetails {
    pub(crate) rest: Rest,
}

impl CompactionToolChangesMismatchErrorDetails {
    /// Returns the `error_code` field. It is normally `compaction_tool_changes_mismatch`, but a newer
    /// version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The compaction could not be completed for a transient server reason. Retry the request.
///
/// On the wire: a JSON object with `"error_code": "compaction_unavailable"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "compaction_unavailable"))]
#[non_exhaustive]
pub struct CompactionUnavailableErrorDetails {
    pub(crate) rest: Rest,
}

impl CompactionUnavailableErrorDetails {
    /// Returns the `error_code` field. It is normally `compaction_unavailable`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

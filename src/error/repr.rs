// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Cow, error::Error as StdError, fmt, sync::Arc};

pub(super) type SharedError = Arc<dyn StdError + Send + Sync>;

/// The message and the cause of an error.
#[derive(Clone)]
pub struct Detail(Box<Inner>);

#[derive(Clone)]
struct Inner {
    message: Cow<'static, str>,
    cause: Option<SharedError>,
}

impl Detail {
    pub(crate) fn new(message: impl Into<Cow<'static, str>>) -> Self {
        let message = message.into();
        let cause = None;
        Self(Box::new(Inner { message, cause }))
    }

    pub(crate) fn caused_by(mut self, cause: SharedError) -> Self {
        self.0.cause = Some(cause);
        self
    }

    pub(super) fn message(&self) -> &str {
        &self.0.message
    }

    pub(super) fn cause(&self) -> Option<&(dyn StdError + 'static)> {
        self.0.cause.as_deref().map(|cause| cause as _)
    }

    pub(super) fn source(&self) -> Option<&(dyn StdError + 'static)> {
        super::source_after(self.message(), self.cause()?)
    }

    /// The output is short, because `Debug` is what users see when `main` returns the error.
    pub(super) fn debug(&self, name: &str, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut debug = f.debug_struct(name);
        debug.field("message", &self.message());
        if let Some(source) = self.source() {
            debug.field("source", &source);
        }
        debug.finish_non_exhaustive()
    }

    /// Like `debug`, but shows the causes as text. The `Debug` output of an error from a source of
    /// credentials can contain the response of a token endpoint.
    pub(super) fn debug_as_text(&self, name: &str, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut debug = f.debug_struct(name);
        debug.field("message", &self.message());
        if let Some(source) = self.source() {
            let causes: Vec<_> = super::chain(source).map(ToString::to_string).collect();
            debug.field("causes", &causes);
        }
        debug.finish_non_exhaustive()
    }
}

impl fmt::Debug for Detail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.debug("Detail", f)
    }
}

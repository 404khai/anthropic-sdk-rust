// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! No-op spans, used without the `opentelemetry-0_33` feature.

#![allow(clippy::unused_self, dead_code)] // mirrors the real implementation

use std::task::Poll;

use super::{Operation, Request};
use crate::CallError;

#[derive(Clone, Debug)]
pub(crate) struct Tracer;

impl Tracer {
    pub(crate) fn new(_: &str, _: Option<(&str, &http::Extensions)>) -> Self {
        Self
    }

    pub(crate) fn is_on(&self) -> bool {
        false
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Span(());

pub(crate) struct Entered;

impl Span {
    pub(crate) fn in_scope<F: Future>(&self, future: F) -> F {
        future
    }

    #[must_use]
    pub(crate) fn enter(&self) -> Entered {
        Entered
    }

    pub(crate) fn succeed(&self) {}

    pub(crate) fn fail(&self, _: &CallError) {}

    pub(crate) fn fail_as(&self, _: &'static str) {}

    pub(crate) fn cancel(&self) {}
}

#[derive(Clone, Default)]
pub(crate) struct CallSpan(());

impl CallSpan {
    pub(crate) fn start(_: &Tracer, _: &Request<'_>) -> Self {
        Self(())
    }

    pub(crate) fn in_scope<F: Future>(&self, future: F) -> F {
        future
    }

    pub(crate) fn is_recording(&self) -> bool {
        false
    }

    pub(crate) fn attempting(&self, _: &mut http::HeaderMap, _: &[String]) {}

    pub(crate) fn sending(&self, _: &url::Url) {}

    pub(crate) fn answered(&self, _: http::StatusCode, _: &http::HeaderMap) {}

    pub(crate) fn returned(&self) {}

    pub(crate) fn replied(&self, _: &[u8], _: Option<&CallError>) {}

    pub(crate) fn event(&self, _: &str, _: &str) {}

    pub(crate) fn accumulate(&self) {}

    pub(crate) fn read_events<T>(&self, _: &Poll<Option<Result<T, CallError>>>) {}

    pub(crate) fn read_body<T>(&self, _: &Poll<Option<Result<T, CallError>>>) {}

    pub(crate) fn fail(&self, _: &CallError) {}

    pub(crate) fn cancel(&self) {}

    pub(crate) fn hold(&self) -> Self {
        Self(())
    }

    pub(crate) fn release(&self) {}

    pub(crate) fn item_failed(&self) {}

    pub(crate) fn received(&self) {}

    pub(crate) fn reading(&self) {}
}

pub(crate) fn is_trace_header(name: &str) -> bool {
    super::is_w3c_trace_header(name)
}

pub(super) fn reads_request_field(_: &Operation, _: &str) -> bool {
    false
}

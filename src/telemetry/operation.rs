// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

/// Describes the endpoint of a generated method, for logs and spans.
#[derive(Debug)]
#[cfg_attr(not(feature = "opentelemetry-0_33"), allow(dead_code))]
pub(crate) struct Operation {
    /// The span name.
    pub(crate) name: &'static str,
    /// The path template, with parameters in braces.
    pub(super) route: &'static str,
    pub(super) query: &'static [&'static str],
    /// This endpoint's query parameters whose values are recorded only with `ContentMode::Content`.
    pub(super) content_query: &'static [&'static str],
    /// The span attribute key for each path parameter, in order.
    pub(super) path_ids: &'static [&'static str],
    /// The span attribute key for the id of the created resource, and the response field that
    /// contains the id.
    pub(super) created_id: Option<(&'static str, &'static str)>,
    pub(crate) reply: Reply,
}

/// What a method returns, whole or as a stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reply {
    Message,
    Other,
}

impl Operation {
    pub(crate) const fn new(name: &'static str, route: &'static str) -> Self {
        Self {
            name,
            route,
            query: &[],
            content_query: &[],
            path_ids: &[],
            created_id: None,
            reply: Reply::Other,
        }
    }

    pub(crate) const fn query(mut self, names: &'static [&'static str]) -> Self {
        self.query = names;
        self
    }

    pub(crate) const fn content_query(mut self, names: &'static [&'static str]) -> Self {
        self.content_query = names;
        self
    }

    pub(crate) const fn path_ids(mut self, attributes: &'static [&'static str]) -> Self {
        self.path_ids = attributes;
        self
    }

    pub(crate) const fn created_id(mut self, attribute: &'static str, field: &'static str) -> Self {
        self.created_id = Some((attribute, field));
        self
    }

    pub(crate) const fn reply(mut self, reply: Reply) -> Self {
        self.reply = reply;
        self
    }
}

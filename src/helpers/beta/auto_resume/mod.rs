// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{collections::HashMap, sync::Arc};

use crate::{
    Call, Client, RequestOptions,
    dispatch::RequestParts,
    platforms::{Builder, Platform},
    streaming::{BetaMessageStream, EventStream},
    types::beta::messages::{
        BetaMessage, BetaMessageStreamEvent, BetaStopReason, ParsedBetaMessage,
    },
};

mod stream;
mod turn;
mod usage;

impl<P: Platform> Builder<P> {
    /// Sets how many times the model's turn is resumed if it stops early. By default, it is not.
    ///
    /// When a reply stops at `max_tokens`, the server timeout or `pause_turn`, the client sends
    /// another request that continues where the reply stopped. You get the whole turn as one
    /// message or one stream. The client keeps a copy of the request and the output meanwhile.
    ///
    /// This applies to `create`, `create_stream` and `parse` of `client.beta().messages()`, unless
    /// the params have a `thread` or their `messages` end in a server tool's block. To turn it off
    /// for one call, set `resumption` in the params to `BetaResumptionParam::disabled()`. With a
    /// maximum of 0, a reply still has its resumption token. Other methods, such as `count_tokens`,
    /// do not get the `resumption-2026-10-08` beta unless it is in their `betas`.
    ///
    /// - A turn that reaches the maximum, or that the API cannot resume, is returned as it is. A
    ///   block that was cut off is in `incomplete_content`, so `content` can be empty, and `parse`
    ///   has no output.
    /// - If a request that resumes the turn fails, the call returns its error. A stream returns an
    ///   error response as [`StreamError::Other`](crate::StreamError::Other).
    /// - If a streamed response ends before its `message_stop` event, the stream returns a
    ///   connection error, even without [`accumulate`](Call::accumulate).
    /// - A stream has the headers and request id of the first response. Any other result has those
    ///   of the last response, so [`raw`](Call::raw) waits for the whole turn and is subject to
    ///   `max_response_bytes`.
    /// - `max_tokens`, `timeout` and `max_retries` apply to each request. `total_timeout` applies
    ///   to the whole turn. If the reply is streamed, `total_timeout` limits only the wait for the
    ///   headers of each response, so the turn can take longer.
    /// - Each request that resumes the turn has its own [OpenTelemetry span](crate::telemetry).
    /// - Middleware runs for each request. If it edits the body, it has to make the same edit each
    ///   time, or the API rejects the request.
    /// - `usage` is the total of the turn. If several models served the turn, `usage` covers the
    ///   last one, and `usage.iterations` covers them all.
    /// - With this setting, a model from the `fallbacks` param starts the text again instead of
    ///   continuing it, so text before a `fallback` block can be repeated after it. To avoid
    ///   showing it twice, clear the reply's displayed text since the last tool result when that
    ///   block arrives, and send the history back unchanged.
    /// - Fallbacks are not tried once a turn resumes.
    /// - A call fails if it uses a
    ///   [`BetaRefusalFallbackMiddleware`](crate::beta::BetaRefusalFallbackMiddleware). Use the
    ///   `fallbacks` param instead, where it is available.
    #[doc(alias = "auto_resume")]
    pub fn beta_max_resumes(mut self, max_resumes: u32) -> Self {
        self.config.options = self.config.options.beta_max_resumes(max_resumes);
        self
    }

    /// Resumes the model's turn if it stops early and `predicate` returns `true`.
    ///
    /// There is no maximum unless you also set [`beta_max_resumes`](Self::beta_max_resumes), which
    /// is checked first. See that method for how a turn is resumed.
    #[doc(alias = "should_resume")]
    pub fn beta_resume_if(
        mut self,
        predicate: impl Fn(&BetaAutoResumeContext) -> bool + Send + Sync + 'static,
    ) -> Self {
        self.config.options = self.config.options.beta_resume_if(predicate);
        self
    }
}

#[expect(private_bounds, reason = "sealed")]
impl<T: BetaReply> Call<T> {
    /// Sets how many times the model's turn is resumed if it stops early, overriding the client's
    /// [`beta_max_resumes`](crate::ClientBuilder::beta_max_resumes).
    pub fn beta_max_resumes(self, max_resumes: u32) -> Self {
        self.options(RequestOptions::new().beta_max_resumes(max_resumes))
    }

    /// Resumes the model's turn if it stops early and `predicate` returns `true`, overriding the
    /// client's [`beta_resume_if`](crate::ClientBuilder::beta_resume_if).
    pub fn beta_resume_if(
        self,
        predicate: impl Fn(&BetaAutoResumeContext) -> bool + Send + Sync + 'static,
    ) -> Self {
        self.options(RequestOptions::new().beta_resume_if(predicate))
    }
}

impl RequestOptions {
    /// Sets how many times the model's turn is resumed if it stops early. See
    /// [`Call::beta_max_resumes`].
    pub fn beta_max_resumes(self, max_resumes: u32) -> Self {
        self.extension(AutoResume(turn::exchange))
            .extension(MaxResumes(max_resumes))
    }

    /// Resumes the model's turn if it stops early and `predicate` returns `true`. See
    /// [`Call::beta_resume_if`].
    pub fn beta_resume_if(
        self,
        predicate: impl Fn(&BetaAutoResumeContext) -> bool + Send + Sync + 'static,
    ) -> Self {
        self.extension(AutoResume(turn::exchange))
            .extension(ResumeIf(Arc::new(predicate)))
    }
}

/// A turn of the model that stopped early, for the predicate of
/// [`beta_resume_if`](crate::ClientBuilder::beta_resume_if) to decide whether to resume it.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct BetaAutoResumeContext {
    /// The turn so far, with the `stop_reason` and `request_id()` of its last response.
    pub message: BetaMessage,
    /// How many times the turn was resumed after each stop reason. The current stop reason always
    /// has an entry.
    pub resumes_taken: HashMap<BetaStopReason, u32>,
}

#[derive(Clone)]
pub(crate) struct AutoResume(pub(crate) fn(Client, RequestParts) -> turn::Exchange);

#[derive(Clone)]
struct MaxResumes(u32);

#[derive(Clone)]
struct ResumeIf(Arc<dyn Fn(&BetaAutoResumeContext) -> bool + Send + Sync>);

trait BetaReply {}

impl BetaReply for BetaMessage {}
impl BetaReply for BetaMessageStream {}
impl BetaReply for EventStream<BetaMessageStreamEvent> {}
impl<T> BetaReply for ParsedBetaMessage<T> {}

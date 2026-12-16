// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{
    borrow::Cow,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    task::Poll,
};

use opentelemetry::{KeyValue, global, propagation::Injector, trace::TraceContextExt as _};

use super::{
    Operation, Reply, Request, Span, Tracer,
    attributes::{self, Table},
    content::MessageContent,
    message::StreamedMessage,
};
use crate::{CallError, time::Instant};

/// The span of one call, covering all attempts and the consumption of the response.
#[derive(Clone, Default)]
pub(crate) struct CallSpan(Option<Arc<Inner>>);

struct Inner {
    span: Span,
    operation: &'static Operation,
    propagation: bool,
    content: bool,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    requests: u32,
    response: Vec<KeyValue>,
    /// Whether the response was returned to the caller. If so, `response` is not cleared or
    /// replaced when a middleware sends more requests.
    returned: bool,
    /// `None` if the method does not return a message.
    message: Option<StreamedMessage>,
    /// `None` if spans do not capture content, or the method does not return a message.
    content: Option<MessageContent>,
    outcome: Outcome,
    /// `Failed` if a stream item was invalid, `Succeeded` while the `Call::raw` response of a
    /// non-streaming call is unread (see `received`). The span's status combines this field and
    /// `outcome`: `Failed` takes precedence over `Succeeded`, and `Succeeded` over `Open`
    /// (undecided).
    provisional: Outcome,
    /// Whether the helper that accumulates the stream's events called `hold`. The span then stays
    /// open until `release`.
    held: bool,
}

#[derive(Default)]
enum Outcome {
    #[default]
    Open,
    Succeeded,
    Failed(Cow<'static, str>),
}

impl CallSpan {
    /// Returns a span that does nothing if there is nothing to record or propagate.
    pub(crate) fn start(tracer: &Tracer, request: &Request<'_>) -> Self {
        if !tracer.is_on() {
            return Self::default();
        }
        let operation = request.operation;
        let start = attributes::of_request(request);
        let span = tracer.call(operation.name, start);
        let propagation = tracer.options().propagation;
        if !span.is_recording() && !propagates(&span, propagation) {
            return Self::default();
        }
        let mut state = State::default();
        if span.is_recording() && operation.reply == Reply::Message {
            state.message = Some(StreamedMessage::new());
            if let Some(limit) = tracer.content_limit() {
                state.content = Some(MessageContent::new(request, limit));
            }
        }
        Self(Some(Arc::new(Inner {
            span,
            operation,
            propagation,
            content: tracer.content_limit().is_some(),
            state: Mutex::new(state),
        })))
    }

    /// See [`Span::in_scope`].
    pub(crate) fn in_scope<F: Future>(
        &self,
        future: F,
    ) -> impl Future<Output = F::Output> + use<F> {
        match &self.0 {
            Some(call) => call.span.in_scope(future),
            None => Span::default().in_scope(future),
        }
    }

    pub(crate) fn is_recording(&self) -> bool {
        self.recording().is_some()
    }

    /// Injects the trace context at the start of an attempt, except the headers in `removed`.
    pub(crate) fn attempting(&self, headers: &mut http::HeaderMap, removed: &[String]) {
        let Some(call) = &self.0 else { return };
        call.state().response.clear();
        if call.propagation {
            let mut trace = http::HeaderMap::new();
            inject(&call.span, &mut trace);
            for name in removed {
                trace.remove(name);
            }
            headers.extend(trace);
        }
    }

    /// Adds one to the span's request count. Redirects are not counted.
    pub(crate) fn sending(&self, url: &url::Url) {
        let Some(call) = self.recording() else { return };
        let requests = {
            let mut state = call.state();
            state.requests += 1;
            if state.requests == 1
                && let Some(message) = &mut state.message
            {
                message.sent = Instant::now();
            }
            if !state.returned {
                state.response.clear();
            }
            state.requests
        };
        if requests == 1 {
            call.span
                .set(attributes::of_url(url, call.operation, call.content));
        }
    }

    pub(crate) fn answered(&self, status: http::StatusCode, headers: &http::HeaderMap) {
        let Some(call) = self.recording() else { return };
        let mut state = call.state();
        if !state.returned {
            state.response = attributes::of_head(status, headers);
        }
    }

    /// Records that the response is returned to the caller.
    pub(crate) fn returned(&self) {
        if let Some(call) = self.recording() {
            call.state().returned = true;
        }
    }

    /// Records attributes from the buffered response body and ends the span.
    pub(crate) fn replied(&self, body: &[u8], failure: Option<&CallError>) {
        let Some(call) = self.recording() else { return };
        let mut state = call.state();
        if let Some(content) = &mut state.content {
            content.reply(body);
        }
        let table = Table::of(call.operation);
        if call.operation.created_id.is_some()
            || !table.response.is_empty()
            || table.response_sums.is_some()
        {
            let body = crate::wire::fields(body, |name| {
                attributes::reads_reply_field(call.operation, name)
            });
            let attributes = attributes::of_reply(call.operation, &body);
            state.response.extend(attributes);
            if failure.is_none() {
                let created = attributes::created_id(call.operation, &body);
                state.response.extend(created);
            }
        }
        drop(state);
        match failure {
            Some(error) => self.fail(error),
            None => self.end(|_| Outcome::Succeeded),
        }
    }

    pub(crate) fn event(&self, name: &str, data: &str) {
        if let Some(call) = self.recording()
            && let Some(message) = &mut call.state().message
        {
            message.event(name, data);
        }
    }

    /// Records the reply that the events add up to, if spans capture content.
    pub(crate) fn accumulate(&self) {
        if let Some(call) = self.recording()
            && call.content
            && let Some(message) = &mut call.state().message
        {
            message.keeps_content = true;
        }
    }

    /// Updates the span from a poll of an event stream. If streams of this operation have no final
    /// event, a stream that closes without an error leaves the status unset.
    pub(crate) fn read_events<T>(&self, polled: &Poll<Option<Result<T, CallError>>>) {
        let Some(call) = self.recording() else { return };
        match polled {
            Poll::Ready(None) => self.end(State::at_end_of_events),
            // A truncated event is ignored if the span is held and the final event has arrived.
            Poll::Ready(Some(Err(error)))
                if error.is_truncated_event() && call.state().helper_saw_final_event() => {}
            // The caller of `hold` may ignore an invalid event after the final one, so it decides
            // whether to call `item_failed`.
            Poll::Ready(Some(Err(CallError::Decode(_)))) if call.state().held => {}
            _ => self.read_body(polled),
        }
    }

    /// Updates the span from a poll of a streamed body.
    pub(crate) fn read_body<T>(&self, polled: &Poll<Option<Result<T, CallError>>>) {
        match polled {
            Poll::Ready(None) => self.end(|_| Outcome::Succeeded),
            // The stream continues after an invalid item, so the span stays open.
            Poll::Ready(Some(Err(CallError::Decode(_)))) => self.item_failed(),
            Poll::Ready(Some(Err(error))) => self.fail(error),
            Poll::Ready(Some(Ok(_))) | Poll::Pending => {}
        }
    }

    pub(crate) fn fail(&self, error: &CallError) {
        // Record the error's own status, because a middleware may return the error of a request
        // other than the last one.
        if let CallError::Api(error) = error
            && let Some(status) = error.error_status()
        {
            self.answered(status, error.headers());
        }
        self.end(|_| Outcome::Failed(attributes::error_type(error)));
    }

    /// Ends the span without a status.
    pub(crate) fn cancel(&self) {
        if let Some(call) = self.recording() {
            call.span.cancel();
        }
    }

    /// Keeps the span open past the end of its stream, until [`release`](Self::release).
    pub(crate) fn hold(&self) -> Self {
        if let Some(call) = self.recording() {
            call.state().held = true;
        }
        self.clone()
    }

    /// Ends a held span. An undecided outcome becomes `Succeeded` if the final event arrived.
    pub(crate) fn release(&self) {
        let Some(call) = self.recording() else { return };
        let mut state = call.state();
        if matches!(state.outcome, Outcome::Open) && state.helper_saw_final_event() {
            state.outcome = Outcome::Succeeded;
        }
        call.finish(state);
    }

    pub(crate) fn item_failed(&self) {
        if let Some(call) = self.recording() {
            call.state().provisional = Outcome::Failed(attributes::CLIENT_ERROR.into());
        }
    }

    /// Records that the raw response of a non-streaming call arrived. If its body is never read,
    /// the call counts as successful.
    pub(crate) fn received(&self) {
        if let Some(call) = self.recording() {
            call.state().provisional = Outcome::Succeeded;
        }
    }

    /// Records that the body of a raw response is being read.
    pub(crate) fn reading(&self) {
        if let Some(call) = self.recording() {
            call.state().provisional = Outcome::Open;
        }
    }

    fn end(&self, outcome: impl FnOnce(&State) -> Outcome) {
        let Some(call) = self.recording() else { return };
        let mut state = call.state();
        if matches!(state.outcome, Outcome::Open) {
            state.outcome = outcome(&state);
        }
        if !state.held {
            call.finish(state);
        }
    }

    fn recording(&self) -> Option<&Inner> {
        self.0.as_deref().filter(|call| call.span.is_recording())
    }
}

impl Inner {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn finish(&self, mut state: MutexGuard<'_, State>) {
        // The lock is released before span processors run.
        let last = std::mem::take(&mut *state);
        drop(state);
        self.span.set(last.response);
        if last.requests > 1 {
            let resent = i64::from(last.requests - 1);
            self.span
                .set([KeyValue::new("http.request.resend_count", resent)]);
        }
        if let Some(mut content) = last.content {
            if let Some(reply) = last.message.as_ref().and_then(StreamedMessage::content) {
                content.set_output(&reply);
            }
            self.span.set(content.attributes());
        }
        if let Some(message) = last.message {
            self.span.set(message.attributes(self.operation));
        }
        match (last.outcome, last.provisional) {
            (Outcome::Failed(error_type), _) | (_, Outcome::Failed(error_type)) => {
                self.span.fail_as(error_type);
            }
            (Outcome::Succeeded, _) | (_, Outcome::Succeeded) => self.span.succeed(),
            (Outcome::Open, Outcome::Open) => self.span.cancel(),
        }
    }
}

impl Drop for Inner {
    fn drop(&mut self) {
        if self.span.is_recording() {
            self.finish(self.state());
        }
    }
}

impl State {
    fn at_end_of_events(&self) -> Outcome {
        match &self.message {
            Some(message) if message.is_complete() => Outcome::Succeeded,
            // An invalid item came first, so it names the error.
            Some(_) if matches!(self.provisional, Outcome::Failed(_)) => Outcome::Open,
            Some(_) => Outcome::Failed("api_error".into()),
            None => Outcome::Open,
        }
    }

    fn helper_saw_final_event(&self) -> bool {
        self.held && matches!(self.at_end_of_events(), Outcome::Succeeded)
    }
}

/// Whether a header carries trace context. Code that signs requests must exclude these headers,
/// because HTTP instrumentation may change them after signing.
pub(crate) fn is_trace_header(name: &str) -> bool {
    let is_field = || {
        global::get_text_map_propagator(|propagator| {
            propagator
                .fields()
                .any(|field| field.eq_ignore_ascii_case(name))
        })
    };
    super::is_w3c_trace_header(name) || is_field()
}

/// Whether a non-recording span still propagates a trace, through headers or as the parent of
/// the spans that HTTP instrumentation creates.
fn propagates(span: &Span, propagation: bool) -> bool {
    if propagation {
        let mut headers = http::HeaderMap::new();
        inject(span, &mut headers);
        !headers.is_empty()
    } else {
        span.context()
            .is_some_and(|context| context.span().span_context().is_valid())
    }
}

fn inject(span: &Span, headers: &mut http::HeaderMap) {
    struct Headers<'a>(&'a mut http::HeaderMap);

    impl Injector for Headers<'_> {
        fn set(&mut self, key: &str, value: String) {
            let Ok(name) = http::HeaderName::try_from(key) else {
                return;
            };
            // An empty trace state yields an empty value, which is not sent.
            if let Ok(mut value) = http::HeaderValue::try_from(value)
                && !value.is_empty()
            {
                // Baggage and trace state contain application data, which must not be logged.
                value.set_sensitive(name != "traceparent");
                self.0.insert(name, value);
            }
        }
    }

    if let Some(context) = span.context() {
        global::get_text_map_propagator(|propagator| {
            propagator.inject_context(context, &mut Headers(headers));
        });
    }
}

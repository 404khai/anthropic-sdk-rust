// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{
    borrow::Cow,
    sync::{
        Arc, Once,
        atomic::{AtomicBool, Ordering},
    },
};

use futures_util::future::Either;
use opentelemetry::{
    Context, ContextGuard, InstrumentationScope, KeyValue,
    context::FutureExt,
    global::{self, BoxedTracer},
    trace::{Span as _, SpanBuilder, SpanKind, Status, TraceContextExt, Tracer as _},
};

use super::{ContentMode, OpenTelemetry, attributes};
use crate::{CallError, platforms::GenAiProvider};

/// Creates the spans of a client.
#[derive(Clone, Debug)]
pub(crate) struct Tracer {
    options: OpenTelemetry,
    scope: InstrumentationScope,
    /// Attributes of every span.
    client: Vec<KeyValue>,
    /// The server's address and port, which only the spans of API calls have.
    server: Vec<KeyValue>,
}

impl Tracer {
    /// `host` is the name and extensions of a third-party platform that hosts the API, if any. The
    /// name is appended to the instrumentation scope's name. The extensions are passed to
    /// `host_attributes`, which returns values for the `client` field.
    pub(crate) fn new(
        options: OpenTelemetry,
        base_url: &str,
        host: Option<(&str, &http::Extensions)>,
    ) -> Self {
        let name: Cow<'static, str> = match host {
            Some((name, _)) => format!("{}.{name}", attributes::SCOPE).into(),
            None => attributes::SCOPE.into(),
        };
        let overrides = host.map(|(_, extensions)| host_attributes(extensions));
        let client = attributes::CLIENT.iter().map(|&(key, value)| {
            let custom = overrides.iter().flatten().find(|(name, _)| *name == key);
            KeyValue::new(key, custom.map_or(value, |&(_, value)| value))
        });
        Self {
            options,
            scope: InstrumentationScope::builder(name)
                .with_version(crate::VERSION)
                .build(),
            client: client.collect(),
            server: attributes::server(base_url),
        }
    }

    pub(crate) fn options(&self) -> &OpenTelemetry {
        &self.options
    }

    pub(crate) fn is_on(&self) -> bool {
        self.options.traces.enabled
    }

    /// The size limit for request and response content, or `None` if spans do not capture it.
    pub(crate) fn content_limit(&self) -> Option<usize> {
        let traces = &self.options.traces;
        (traces.content_mode == ContentMode::Content).then_some(traces.max_content_bytes.get())
    }

    /// Starts an internal span under the current one.
    pub(crate) fn internal(
        &self,
        name: impl Into<Cow<'static, str>>,
        attributes: Vec<KeyValue>,
    ) -> Span {
        self.start(name.into(), SpanKind::Internal, attributes)
    }

    pub(super) fn call(&self, name: &'static str, mut attributes: Vec<KeyValue>) -> Span {
        attributes.extend_from_slice(&self.server);
        self.start(name.into(), SpanKind::Client, attributes)
    }

    fn start(
        &self,
        name: Cow<'static, str>,
        kind: SpanKind,
        mut attributes: Vec<KeyValue>,
    ) -> Span {
        if !self.is_on() {
            return Span::default();
        }
        attributes.extend_from_slice(&self.client);
        let builder = SpanBuilder::from_name(name)
            .with_kind(kind)
            .with_attributes(attributes);
        let parent = Context::current();
        // Not cached, because the provider may be set after the client is built.
        let tracer = match &self.options.provider {
            Some(provider) => BoxedTracer::new(provider.boxed_tracer(self.scope.clone())),
            None => global::tracer_with_scope(self.scope.clone()),
        };
        let span = tracer.build_with_context(builder, &parent);
        if !span.span_context().is_valid() {
            static HINT: Once = Once::new();
            HINT.call_once(|| {
                tracing::debug!(
                    target: "anthropic",
                    "no span was created, because no tracer provider is set for opentelemetry 0.33"
                );
            });
        }
        Span(Some(Arc::new(Open {
            context: parent.with_span(span),
            ended: AtomicBool::new(false),
        })))
    }
}

/// An optional span. Dropping the last clone ends it without a status, as for a cancelled call.
#[derive(Clone, Debug, Default)]
pub(crate) struct Span(Option<Arc<Open>>);

#[derive(Debug)]
struct Open {
    context: Context,
    ended: AtomicBool,
}

impl Drop for Open {
    fn drop(&mut self) {
        // Dropping `context` does not end the span if a spawned task holds a clone.
        self.end(Status::Unset);
    }
}

impl Span {
    /// Makes this span current whenever `future` is polled.
    pub(crate) fn in_scope<F: Future>(
        &self,
        future: F,
    ) -> impl Future<Output = F::Output> + use<F> {
        match self.scope() {
            Some(context) => Either::Left(future.with_context(context)),
            None => Either::Right(future),
        }
    }

    /// Makes this span current until the guard is dropped. Do not hold it across an `.await`.
    #[must_use]
    pub(crate) fn enter(&self) -> Option<ContextGuard> {
        self.scope().map(Context::attach)
    }

    pub(crate) fn succeed(&self) {
        self.end(Status::Ok);
    }

    pub(crate) fn fail(&self, error: &CallError) {
        if self.is_recording() {
            self.fail_as(attributes::error_type(error));
        }
    }

    /// Ends the span as failed, with `error_type` as its `error.type` attribute.
    pub(crate) fn fail_as(&self, error_type: impl Into<Cow<'static, str>>) {
        self.set([KeyValue::new("error.type", error_type.into())]);
        self.end(Status::error(""));
    }

    /// Ends the span without a status.
    pub(crate) fn cancel(&self) {
        self.end(Status::Unset);
    }

    pub(crate) fn is_recording(&self) -> bool {
        self.context()
            .is_some_and(|context| context.span().is_recording())
    }

    /// Sets attributes. Set each key only once, because the OpenTelemetry SDK keeps duplicates.
    pub(crate) fn set(&self, attributes: impl IntoIterator<Item = KeyValue>) {
        if let Some(context) = self.context() {
            context.span().set_attributes(attributes);
        }
    }

    pub(super) fn context(&self) -> Option<&Context> {
        self.0.as_deref().map(|open| &open.context)
    }

    /// The context to make current. `None` for a span without ids (no tracer provider and no
    /// parent), because spans that the program starts under it would be dropped.
    fn scope(&self) -> Option<Context> {
        let context = self.context()?;
        let has_ids = context.span().span_context().is_valid();
        has_ids.then(|| context.clone())
    }

    fn end(&self, status: Status) {
        if let Some(open) = &self.0 {
            open.end(status);
        }
    }
}

impl Open {
    fn end(&self, status: Status) {
        // Not a `Once`, which would panic again on drop after a span processor panicked.
        if !self.ended.swap(true, Ordering::SeqCst) {
            let span = self.context.span();
            span.set_status(status);
            span.end();
        }
    }
}

/// Values that replace attributes of every span, for a client of another platform.
fn host_attributes(extensions: &http::Extensions) -> Vec<(&'static str, &'static str)> {
    match extensions.get() {
        Some(GenAiProvider(name)) => vec![("gen_ai.provider.name", name)],
        None => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use opentelemetry::trace::noop::NoopTracerProvider;
    use opentelemetry_sdk::{
        error::OTelSdkResult,
        trace::{SdkTracerProvider, SpanData, SpanProcessor},
    };

    use super::*;

    #[test]
    fn a_span_can_be_dropped_while_its_thread_exits() {
        thread_local! {
            static KEPT: RefCell<Span> = RefCell::default();
        }
        let tracer = Tracer::new(OpenTelemetry::new(), "", None);

        let keep = move || KEPT.with_borrow_mut(|kept| *kept = tracer.internal("", Vec::new()));

        std::thread::spawn(keep).join().unwrap();
    }

    #[test]
    #[should_panic(expected = "processor")]
    fn a_panic_in_a_span_processor_reaches_the_caller() {
        #[derive(Debug)]
        struct Panics;

        impl SpanProcessor for Panics {
            fn on_start(&self, _: &mut opentelemetry_sdk::trace::Span, _: &Context) {}

            fn on_end(&self, _: SpanData) {
                panic!("processor");
            }

            fn force_flush(&self) -> OTelSdkResult {
                Ok(())
            }

            fn shutdown_with_timeout(&self, _: std::time::Duration) -> OTelSdkResult {
                Ok(())
            }
        }
        let provider = SdkTracerProvider::builder().with_span_processor(Panics);
        let options = OpenTelemetry::new().tracer_provider(provider.build());

        Tracer::new(options, "", None)
            .internal("", Vec::new())
            .succeed();
    }

    #[test]
    fn a_span_without_ids_does_not_become_current() {
        let options = OpenTelemetry::new().tracer_provider(NoopTracerProvider::new());
        let span = Tracer::new(options, "", None).internal("", Vec::new());

        let _entered = span.enter();

        assert!(!Context::current().has_active_span());
    }
}

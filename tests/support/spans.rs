// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A client whose spans are kept in memory.

use std::sync::{Arc, Mutex, Once};

use anthropic::{
    Client, ClientBuilder,
    telemetry::OpenTelemetry,
    transport::{
        mock::{InstantSleep, MockHttpClient},
        sleep_fn,
    },
};
use opentelemetry::{
    Context, global,
    propagation::TextMapCompositePropagator,
    trace::{Status, TraceContextExt, Tracer, TracerProvider},
};
use opentelemetry_sdk::{
    error::OTelSdkResult,
    propagation::{BaggagePropagator, TraceContextPropagator},
    trace::{Sampler, SdkTracerProvider, SpanData, SpanExporter},
};
use serde_json::{Value, json};

#[derive(Clone, Debug, Default)]
struct Ended(Arc<Mutex<Vec<SpanData>>>);

impl SpanExporter for Ended {
    async fn export(&self, batch: Vec<SpanData>) -> OTelSdkResult {
        self.0.lock().unwrap().extend(batch);
        Ok(())
    }
}

/// A mock transport and a tracer provider that one test has to itself.
pub struct Traced {
    pub mock: MockHttpClient,
    provider: SdkTracerProvider,
    ended: Ended,
}

impl Traced {
    pub fn new() -> Self {
        Self::sampling(Sampler::AlwaysOn)
    }

    pub fn sampling(sampler: Sampler) -> Self {
        static PROPAGATOR: Once = Once::new();
        PROPAGATOR.call_once(|| {
            global::set_text_map_propagator(TextMapCompositePropagator::new(vec![
                Box::new(TraceContextPropagator::new()),
                Box::new(BaggagePropagator::new()),
            ]));
        });
        let ended = Ended::default();
        let provider = SdkTracerProvider::builder()
            .with_sampler(sampler)
            .with_simple_exporter(ended.clone())
            .build();
        Self {
            mock: MockHttpClient::new(),
            provider,
            ended,
        }
    }

    pub fn options(&self) -> OpenTelemetry {
        OpenTelemetry::new().tracer_provider(self.provider.clone())
    }

    /// Waits and timeouts are over at once.
    pub fn builder(&self) -> ClientBuilder {
        super::builder_with_key("span-test-key")
            .base_url("https://api.test")
            .open_telemetry(self.options())
            .http_client(self.mock.clone())
            .async_sleep(InstantSleep::new())
    }

    pub fn client(&self) -> Client {
        self.builder().build().unwrap()
    }

    /// A client whose timeouts never come.
    pub fn patient_client(&self) -> Client {
        let never = sleep_fn(|_| std::future::pending());
        self.builder().async_sleep(never).build().unwrap()
    }

    /// A context whose current span is one of the application.
    pub fn app_span(&self) -> Context {
        Context::current_with_span(self.provider.tracer("app").start("app"))
    }

    /// The spans that have ended, in that order.
    pub fn spans(&self) -> Vec<SpanData> {
        self.ended.0.lock().unwrap().clone()
    }

    #[track_caller]
    pub fn only_span(&self) -> SpanData {
        let [span] = self.spans().try_into().expect("one span");
        span
    }
}

/// The value of an attribute, or null. Panics if the span has it twice.
#[track_caller]
pub fn attribute(span: &SpanData, key: &str) -> Value {
    let mut found = span.attributes.iter().filter(|kv| kv.key.as_str() == key);
    let first = found.next().map(|kv| match &kv.value {
        opentelemetry::Value::I64(number) => json!(number),
        other => json!(other.as_str()),
    });
    assert!(found.next().is_none(), "{key} twice");
    first.into()
}

#[track_caller]
pub fn assert_attributes(span: &SpanData, expected: &Value) {
    for (key, value) in expected.as_object().unwrap() {
        assert_eq!(&attribute(span, key), value, "{key}");
    }
}

/// Either `ok`, `unset`, or the span's `error.type`.
#[track_caller]
pub fn outcome(span: &SpanData) -> String {
    match (&span.status, attribute(span, "error.type")) {
        (Status::Ok, Value::Null) => "ok".into(),
        (Status::Unset, Value::Null) => "unset".into(),
        (Status::Error { description }, Value::String(error_type)) if description.is_empty() => {
            error_type
        }
        other => panic!("{other:?}"),
    }
}

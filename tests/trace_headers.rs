// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The headers that carry a trace to the server.
#![cfg(all(feature = "test-util", feature = "opentelemetry-0_33"))]

mod support;

use std::{
    collections::HashSet,
    fmt::Debug,
    sync::{Arc, Mutex},
};

use anthropic::{
    Call, RequestOptions,
    middleware::{from_fn, try_clone},
    telemetry::Traces,
};
use opentelemetry::{
    Context, KeyValue,
    baggage::BaggageExt,
    context::FutureExt,
    trace::{SpanId, TraceContextExt, noop::NoopTracerProvider},
};
use opentelemetry_sdk::trace::{Sampler, SpanData};
use serde_json::Value;
use support::{spans::*, *};

fn traceparent(span: &SpanData) -> String {
    let ids = &span.span_context;
    format!("00-{}-{}-01", ids.trace_id(), ids.span_id())
}

fn span_id(context: &Context) -> SpanId {
    context.span().span_context().span_id()
}

fn with_tenant(context: &Context) -> Context {
    context.with_baggage([KeyValue::new("tenant", "crab")])
}

/// Answers the call with `REPLY`, and returns the trace headers of its last request.
async fn sent(traced: &Traced, call: Call<impl Debug>, context: &Context) -> [Option<String>; 3] {
    traced.mock.push_json(200, REPLY);
    answered(call).with_context(context.clone()).await.unwrap();
    let request = traced.mock.last_request();
    ["traceparent", "tracestate", "baggage"].map(|name| request.header(name).map(str::to_owned))
}

/// Answers one request on its second poll, and keeps the id of the span that is current then.
fn push_watched(traced: &Traced, status: u16, seen: &Arc<Mutex<Vec<SpanId>>>) {
    let seen = seen.clone();
    traced.mock.push_handler(move |_, _| async move {
        tokio::task::yield_now().await;
        seen.lock().unwrap().push(span_id(&Context::current()));
        Ok(response(status, &[], REPLY))
    });
}

#[tokio::test]
async fn the_span_is_a_child_of_the_current_one_and_replaces_the_headers_it_has_values_for() {
    let traced = Traced::new();
    let app = with_tenant(&traced.app_span());
    let call = call(&traced.client())
        .header("traceparent", "mine")
        .header("tracestate", "mine=1")
        .header("baggage", "mine=1");

    let [parent, state, baggage] = sent(&traced, call, &app).await;

    let span = traced.only_span();
    assert_eq!(span.parent_span_id, span_id(&app));
    assert_eq!(
        span.span_context.trace_id(),
        app.span().span_context().trace_id()
    );
    assert_eq!(parent, Some(traceparent(&span)));
    assert_eq!(state.as_deref(), Some("mine=1"));
    assert_eq!(baggage.as_deref(), Some("tenant=crab"));
}

#[tokio::test]
async fn a_trace_header_that_was_removed_is_not_sent() {
    let traced = Traced::new();
    let app = with_tenant(&traced.app_span());
    let without = traced.builder().remove_default_header("baggage");
    let calls = [
        call(&traced.client()).remove_header("Baggage"),
        call(&without.build().unwrap()),
    ];

    for call in calls {
        let [parent, _, baggage] = sent(&traced, call, &app).await;

        assert!(parent.is_some());
        assert_eq!(baggage, None);
    }
}

#[tokio::test]
async fn every_attempt_is_sent_under_the_span_of_the_call() {
    let traced = Traced::new();
    let seen = Arc::default();
    push_watched(&traced, 500, &seen);
    push_watched(&traced, 200, &seen);

    let call = call(&traced.client()).timeout(None);
    answered(call.max_retries(1)).await.unwrap();

    let span = traced.only_span();
    assert_eq!(*seen.lock().unwrap(), [span.span_context.span_id(); 2]);
    assert_eq!(span_id(&Context::current()), SpanId::INVALID);
    for request in traced.mock.requests() {
        assert_eq!(request.header("traceparent"), Some(&*traceparent(&span)));
    }
}

#[tokio::test]
async fn concurrent_calls_that_share_options_have_a_span_each() {
    let traced = Traced::new();
    let options = RequestOptions::new().header("x-probe", "shared");
    let client = traced.patient_client();
    let seen = Arc::default();
    push_watched(&traced, 200, &seen);
    push_watched(&traced, 200, &seen);

    let (first, second) = tokio::join!(
        answered(call(&client).options(&options)),
        answered(call(&client).options(&options)),
    );

    assert!(first.is_ok() && second.is_ok());
    let requests = traced.mock.requests();
    let sent = requests
        .iter()
        .filter_map(|sent| sent.header("traceparent"));
    let sent: HashSet<_> = sent.map(str::to_owned).collect();
    assert_eq!(sent.len(), 2);
    assert_eq!(sent, traced.spans().iter().map(traceparent).collect());
}

#[tokio::test]
async fn each_page_has_a_span_under_the_one_that_is_current_when_it_is_fetched() {
    let traced = Traced::new();
    let item: Value = serde_json::from_str(LIST.item).unwrap();
    let mut page = serde_json::json!({ LIST.items_field: [item], LIST.next_field: "next" });
    if let Some(field) = LIST.has_more_field {
        page[field] = true.into();
    }
    let apps = [traced.app_span(), traced.app_span()];

    let mut items = list(&traced.client())
        .conversation_id("conv_1")
        .auto_pager();
    for app in &apps {
        traced.mock.push_json(200, page.to_string());
        items.try_next().with_context(app.clone()).await.unwrap();
    }

    let spans = traced.spans();
    assert_eq!(spans.len(), 2);
    for (span, app) in spans.iter().zip(&apps) {
        assert_eq!(span.parent_span_id, span_id(app));
        assert_eq!(attribute(span, "gen_ai.conversation.id"), "conv_1");
    }
}

#[tokio::test]
async fn middleware_gets_the_trace_headers_and_can_replace_them() {
    let traced = Traced::new();
    traced.mock.push_json(200, REPLY);
    let twice = from_fn(|request, next| async move {
        assert!(!request.headers()["traceparent"].is_sensitive());
        assert!(request.headers()["baggage"].is_sensitive());
        let mut again = try_clone(&request).unwrap();
        next.clone().run(request).await?;
        let replaced = "replaced".parse().unwrap();
        again.headers_mut().insert("traceparent", replaced);
        next.run(again).await
    });
    let call = call(&traced.client()).middleware(twice);

    let [parent, ..] = sent(&traced, call, &with_tenant(&traced.app_span())).await;

    assert_eq!(parent.as_deref(), Some("replaced"));
}

#[tokio::test]
async fn a_redirect_keeps_the_trace_headers_on_the_same_origin_only() {
    for (location, kept) in [("/moved", true), ("https://other.test/moved", false)] {
        let traced = Traced::new();
        let moved = response(307, &[("location", location)], "");
        traced.mock.push_response(moved);
        let app = with_tenant(&Context::new());

        let [parent, _, baggage] = sent(&traced, call(&traced.client()), &app).await;

        assert_eq!((parent.is_some(), baggage.is_some()), (kept, kept));
        let first = &traced.mock.requests()[0];
        let span = traced.only_span();
        assert_eq!(attribute(&span, "url.path"), first.uri.path());
        assert_eq!(attribute(&span, "http.request.resend_count"), Value::Null);
    }
}

#[tokio::test]
async fn a_custom_request_has_no_trace_headers() {
    for path in ["/widgets", "https://other.test/widgets"] {
        let traced = Traced::new();
        let app = with_tenant(&traced.app_span());

        let headers = sent(&traced, traced.client().get::<Value>(path), &app).await;

        assert_eq!(headers, [None, None, None], "{path}");
    }
}

#[tokio::test]
async fn a_client_without_spans_sends_no_trace_headers() {
    let traced = Traced::new();
    let off = traced.options().traces(Traces::new().enabled(false));
    let client = traced.builder().open_telemetry(off).build().unwrap();
    let app = with_tenant(&traced.app_span());

    let headers = sent(&traced, call(&client), &app).await;

    assert_eq!(headers, [None, None, None]);
    assert!(traced.spans().is_empty());
}

#[tokio::test]
async fn without_propagation_only_the_headers_of_the_caller_are_sent() {
    let traced = Traced::new();
    let options = traced.options().propagation(false);
    let client = traced.builder().open_telemetry(options).build().unwrap();
    let call = call(&client).header("baggage", "mine=1");

    let headers = sent(&traced, call, &with_tenant(&Context::new())).await;

    assert_eq!(headers, [None, None, Some("mine=1".into())]);
    assert_eq!(traced.spans().len(), 1);
}

#[tokio::test]
async fn a_span_that_the_sampler_drops_still_passes_the_trace_on() {
    for propagation in [true, false] {
        let traced = Traced::sampling(Sampler::AlwaysOff);
        let seen = Arc::default();
        push_watched(&traced, 200, &seen);
        let options = traced.options().propagation(propagation);
        let client = traced.builder().open_telemetry(options).build().unwrap();

        answered(call(&client).timeout(None)).await.unwrap();

        assert!(traced.spans().is_empty());
        assert_ne!(*seen.lock().unwrap(), [SpanId::INVALID]);
        let sent = traced.mock.last_request();
        let unsampled = sent.header("traceparent").map(|ids| ids.ends_with("-00"));
        assert_eq!(unsampled, propagation.then_some(true));
    }
}

#[tokio::test]
async fn without_a_tracer_provider_the_context_of_the_application_is_sent() {
    let traced = Traced::new();
    let options = traced.options().tracer_provider(NoopTracerProvider::new());
    let client = traced.builder().open_telemetry(options).build().unwrap();
    let app = traced.app_span();

    let [parent, ..] = sent(&traced, call(&client), &app).await;
    let baggage_only = sent(&traced, call(&client), &with_tenant(&Context::new())).await;

    assert!(parent.unwrap().contains(&span_id(&app).to_string()));
    assert_eq!(baggage_only, [None, None, Some("tenant=crab".into())]);
}

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use serde_json::json;

use crate::{
    common::platforms::{MESSAGE, build_on, hello},
    platforms::every_platform::{MODEL, cases},
    support::spans::{Traced, assert_attributes},
};

#[tokio::test]
async fn spans_name_the_platform_including_those_of_a_copy() {
    for case in cases() {
        let traced = Traced::new();
        traced.mock.push_json(200, MESSAGE);
        let client = build_on(case.builder.open_telemetry(traced.options()), &traced.mock);
        let copy = build_on(client.to_builder(), &traced.mock);

        copy.messages().create(hello(MODEL)).await.unwrap();

        let span = traced.only_span();
        let scope = format!("com.anthropic.sdk.rust.{}", case.span.0);
        assert_eq!(span.instrumentation_scope.name(), scope);
        let expected = json!({ "gen_ai.provider.name": case.span.1, "server.address": case.host });
        assert_attributes(&span, &expected);
    }
}

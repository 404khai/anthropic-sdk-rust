// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Prints the OpenTelemetry span of a call, with the prompt and the reply in it.
//!
//! ```sh
//! export ANTHROPIC_OPEN_TELEMETRY_TRACES_CONTENT_MODE=content
//! ANTHROPIC_API_KEY=... cargo run --example open_telemetry --features opentelemetry-0_33
//! ```

use anthropic::{
    Client,
    types::messages::{MessageCreateParams, MessageParam, Model},
};
use opentelemetry::global;
use opentelemetry_sdk::{
    error::OTelSdkResult,
    trace::{SdkTracerProvider, SpanData, SpanExporter},
};

#[tokio::main]
async fn main() -> Result<(), anthropic::BoxError> {
    let provider = SdkTracerProvider::builder()
        .with_batch_exporter(Print)
        .build();
    global::set_tracer_provider(provider.clone());
    let client = Client::from_env()?;

    let question = MessageParam::user("Name three cats.");
    let params = MessageCreateParams::new(Model::ClaudeOpus5_6, [question], 1024);
    let reply = client.messages().create(params).await;

    provider.shutdown()?; // exports the remaining spans, even if the call failed
    reply?;
    Ok(())
}

/// To send spans to a collector, use the exporter of `opentelemetry-otlp` instead.
#[derive(Debug)]
struct Print;

impl SpanExporter for Print {
    async fn export(&self, spans: Vec<SpanData>) -> OTelSdkResult {
        for span in spans {
            println!("{}", span.name);
            for attribute in span.attributes {
                println!("  {} = {}", attribute.key, attribute.value);
            }
        }
        Ok(())
    }
}

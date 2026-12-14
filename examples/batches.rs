// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Creates a message batch, waits until processing ends and reads the results.
//!
//! ```sh
//! ANTHROPIC_API_KEY=... cargo run --example batches
//! ```

use std::time::Duration;

use anthropic::{
    Client, ErrorEvent,
    types::messages::{
        MessageParam, Model,
        batches::{
            BatchCreateRequest, BatchCreateRequestParams, MessageBatchProcessingStatus,
            MessageBatchResult,
        },
    },
};

#[tokio::main]
async fn main() -> anthropic::Result<()> {
    let client = Client::from_env()?;
    let batches = client.messages().batches();

    let requests = [("en", "Hello!"), ("fr", "Bonjour !")].map(|(id, greeting)| {
        let params = BatchCreateRequestParams::builder()
            .model(Model::ClaudeHaiku5_5)
            .messages([MessageParam::user(greeting)])
            .max_tokens(1024)
            .build();
        BatchCreateRequest::builder()
            .custom_id(id)
            .params(params)
            .build()
    });
    let mut batch = batches.create(requests).await?;
    println!("Created {}", batch.id);

    while batch.processing_status != MessageBatchProcessingStatus::Ended {
        tokio::time::sleep(Duration::from_secs(30)).await;
        batch = batches.retrieve(&batch.id).await?;
        println!(
            "{} requests still processing",
            batch.request_counts.processing
        );
    }

    let mut results = batches.results(&batch.id).await?;
    while let Some(line) = results.try_next().await? {
        match line.result {
            MessageBatchResult::Succeeded(result) => {
                println!("{}: {}", line.custom_id, result.message.text());
            }
            MessageBatchResult::Errored(result) => {
                println!("{}: {}", line.custom_id, ErrorEvent::from(&result.error));
            }
            other => println!("{}: {}", line.custom_id, other.kind()),
        }
    }
    Ok(())
}

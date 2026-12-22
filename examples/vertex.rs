// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Sends a message to Claude on Vertex AI.
//!
//! ```sh
//! gcloud auth application-default login
//! export CLOUD_ML_REGION=global
//! export ANTHROPIC_VERTEX_PROJECT_ID=...
//! cargo run --example vertex --features vertex
//! ```

use anthropic::{
    platforms::vertex::Client,
    types::messages::{MessageCreateParams, MessageParam, Model},
};

#[tokio::main]
async fn main() -> anthropic::Result<()> {
    let client = Client::from_env()?;

    let question = MessageParam::user("Hello, Claude");
    let params = MessageCreateParams::new(Model::ClaudeSonnet5_6, [question], 1024);
    let message = client.messages().create(params).await?;

    println!("{}", message.text());
    Ok(())
}

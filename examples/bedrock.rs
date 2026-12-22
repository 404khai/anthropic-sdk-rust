// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Sends a message to Claude on Amazon Bedrock.
//!
//! ```sh
//! export AWS_REGION=us-east-1
//! export AWS_BEARER_TOKEN_BEDROCK=...
//! cargo run --example bedrock --features bedrock
//! ```

use anthropic::{
    platforms::bedrock::Client,
    types::messages::{MessageCreateParams, MessageParam},
};

#[tokio::main]
async fn main() -> anthropic::Result<()> {
    let client = Client::from_env()?;

    // The ID of an inference profile.
    let model = "global.anthropic.claude-sonnet-5-6";
    let params = MessageCreateParams::new(model, [MessageParam::user("Hello, Claude")], 1024);
    let message = client.messages().create(params).await?;

    println!("{}", message.text());
    Ok(())
}

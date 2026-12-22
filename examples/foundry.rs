// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Sends a message to Claude in Microsoft Foundry.
//!
//! ```sh
//! export ANTHROPIC_FOUNDRY_RESOURCE=...
//! export ANTHROPIC_FOUNDRY_API_KEY=...
//! cargo run --example foundry --features foundry
//! ```

use anthropic::{
    platforms::foundry::Client,
    types::messages::{MessageCreateParams, MessageParam},
};

#[tokio::main]
async fn main() -> anthropic::Result<()> {
    let client = Client::from_env()?;

    // The name of your deployment.
    let model = "claude-sonnet-5-6";
    let params = MessageCreateParams::new(model, [MessageParam::user("Hello, Claude")], 1024);
    let message = client.messages().create(params).await?;

    println!("{}", message.text());
    Ok(())
}

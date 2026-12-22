// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Sends a message and prints the reply.
//!
//! ```sh
//! ANTHROPIC_API_KEY=... cargo run --example messages
//! ```

use anthropic::{
    Client,
    types::messages::{MessageCreateParams, MessageParam, Model},
};

#[tokio::main]
async fn main() -> anthropic::Result<()> {
    let client = Client::from_env()?;

    let params = MessageCreateParams::new(
        Model::ClaudeOpus5_6,
        [MessageParam::user("What is a quaternion?")],
        1024,
    )
    .system("Answer in one paragraph.");
    let message = client.messages().create(params).await?;

    println!("{}", message.text());
    Ok(())
}

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Prints the text of a message while it arrives, and then the whole message.
//!
//! ```sh
//! ANTHROPIC_API_KEY=... cargo run --example messages_stream
//! ```

use std::io::{Write, stdout};

use anthropic::{
    Client,
    types::messages::{MessageCreateParams, MessageParam, Model},
};

#[tokio::main]
async fn main() -> anthropic::Result<()> {
    let client = Client::from_env()?;
    let question = MessageParam::user("Say hello there!");
    let params = MessageCreateParams::new(Model::ClaudeOpus5_5, [question], 1024);

    let mut stream = client.messages().create_stream(params).accumulate().await?;
    while let Some(event) = stream.try_next().await? {
        if let Some(text) = event.text_delta() {
            print!("{text}");
            stdout().flush()?;
        }
    }

    let message = stream.final_message().await?;
    println!("\n{}", serde_json::to_string_pretty(&message)?);
    Ok(())
}

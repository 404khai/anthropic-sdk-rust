// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Streams a reply that is longer than `max_tokens`, by resuming the turn each time it stops early.
//!
//! ```sh
//! ANTHROPIC_API_KEY=... cargo run --example auto_resume
//! ```

use std::io::{Write, stdout};

use anthropic::{
    ClientBuilder,
    types::{
        beta::messages::{BetaMessageParam, MessageCreateParams},
        messages::Model,
    },
};

#[tokio::main]
async fn main() -> anthropic::Result<()> {
    let client = ClientBuilder::from_env()
        .beta_max_resumes(5)
        .beta_resume_if(|turn| turn.message.usage.output_tokens < 200_000)
        .build()?;
    let question = BetaMessageParam::user("Write a novel about a lighthouse keeper.");
    let params = MessageCreateParams::new(Model::ClaudeOpus5_5, [question], 64_000);

    let call = client.beta().messages().create_stream(params);
    let mut stream = call.accumulate().await?;
    while let Some(event) = stream.try_next().await? {
        if let Some(text) = event.text_delta() {
            print!("{text}");
            stdout().flush()?;
        }
    }

    let message = stream.final_message().await?;
    println!("\n\n{} output tokens", message.usage.output_tokens);
    Ok(())
}

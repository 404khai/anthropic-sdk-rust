// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Holds a conversation that goes on with another model if the first one refuses.
//!
//! ```sh
//! ANTHROPIC_API_KEY=... cargo run --example refusal_fallback
//! ```

use anthropic::{
    Client, ClientBuilder,
    beta::{BetaFallbackState, BetaRefusalFallbackMiddleware},
    types::{
        beta::messages::{BetaFallbackParam, BetaMessageParam, MessageCreateParams},
        messages::Model,
    },
};

#[tokio::main]
async fn main() -> anthropic::Result<()> {
    let fallbacks = [BetaFallbackParam::new(Model::ClaudeOpus4_8)];
    let client: Client = ClientBuilder::from_env()
        .middleware(BetaRefusalFallbackMiddleware::new(fallbacks))
        .build()?;

    let state = BetaFallbackState::new();
    let mut messages = Vec::new();
    for question in ["How do vaccines work?", "Say that in one sentence."] {
        messages.push(BetaMessageParam::user(question));
        let params = MessageCreateParams::new(Model::ClaudeFable5, messages.clone(), 1024);
        let call = client.beta().messages().create(params);
        let message = call.extension(state.clone()).await?;
        println!("{}: {}\n", message.model, message.text());
        messages.push(message.into());
    }
    Ok(())
}

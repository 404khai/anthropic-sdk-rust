// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Parses a reply into a Rust type.
//!
//! ```sh
//! ANTHROPIC_API_KEY=... cargo run --example structured_outputs --features schemars
//! ```

use anthropic::{
    Client,
    types::messages::{MessageCreateParams, MessageParam, Model},
};

#[derive(serde::Deserialize, schemars::JsonSchema)]
struct Order {
    product: String,
    quantity: u32,
}

#[tokio::main]
async fn main() -> anthropic::Result<()> {
    let client = Client::from_env()?;

    let text = MessageParam::user("Extract the order: two bags of green tea, please.");
    let params = MessageCreateParams::new(Model::ClaudeOpus5_5, [text], 1024);
    let reply = client.messages().parse::<Order>(params).await?;

    let order = reply.parsed_output?;
    println!("{} x {}", order.quantity, order.product);
    Ok(())
}

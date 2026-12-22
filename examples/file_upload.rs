// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Uploads a file and refers to it by id in a message.
//!
//! ```sh
//! ANTHROPIC_API_KEY=... cargo run --example file_upload
//! ```

use anthropic::{
    Client, Upload,
    types::messages::{
        ContentBlockParam, DocumentBlockParam, MessageCreateParams, MessageParam, Model,
    },
};

#[tokio::main]
async fn main() -> anthropic::Result<()> {
    let client = Client::from_env()?;

    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/data/file.txt");
    let upload = Upload::from_path(path).await?.content_type("text/plain");
    let file = client.files().upload(upload).await?;

    let question = MessageParam::user([
        DocumentBlockParam::from_file_id(&file.id).into(),
        ContentBlockParam::text("Summarize this file as a Shakespearean sonnet."),
    ]);
    let params = MessageCreateParams::new(Model::ClaudeSonnet5_6, [question], 1024);
    let reply = client.messages().create(params).await;

    let deleted = client.files().delete(file.id).await;
    println!("{}", reply?.text());
    deleted?;
    Ok(())
}

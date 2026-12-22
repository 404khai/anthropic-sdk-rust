// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Signs in with the identity token of a workload, such as a Kubernetes pod, instead of an API key.
//!
//! ```sh
//! export ANTHROPIC_FEDERATION_RULE_ID=...
//! export ANTHROPIC_ORGANIZATION_ID=...
//! export ANTHROPIC_SERVICE_ACCOUNT_ID=...
//! export ANTHROPIC_IDENTITY_TOKEN_FILE=/var/run/secrets/anthropic.com/token
//! cargo run --example workload_identity
//! ```

use anthropic::{
    ClientBuilder,
    credentials::WorkloadIdentity,
    types::messages::{MessageCreateParams, MessageParam, Model},
};

#[tokio::main]
async fn main() -> anthropic::Result<()> {
    let workload = WorkloadIdentity::from_env()?;
    let client = ClientBuilder::from_env().credentials(workload).build()?;

    let question = MessageParam::user("Hello, Claude");
    let params = MessageCreateParams::new(Model::ClaudeOpus5_6, [question], 1024);
    let message = client.messages().create(params).await?;

    println!("{}", message.text());
    Ok(())
}

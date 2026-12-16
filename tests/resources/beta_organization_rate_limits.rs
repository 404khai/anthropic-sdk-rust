// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::organization::rate_limits::{
    RateLimitListGroupType, RateLimitListParams,
};

use crate::support::{mock_client, route};

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .rate_limits()
        .list(RateLimitListParams::new())
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .rate_limits()
        .list(
            RateLimitListParams::new()
                .group_type(RateLimitListGroupType::Batch)
                .limit(1)
                .model("model")
                .page("page"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

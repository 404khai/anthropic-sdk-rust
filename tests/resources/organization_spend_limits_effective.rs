// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::organization::spend_limits::{
    SpendLimitPeriod, effective::EffectiveListParams,
};

use crate::support::mock_client;

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .spend_limits()
        .effective()
        .list(EffectiveListParams::new())
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .spend_limits()
        .effective()
        .list(
            EffectiveListParams::new()
                .limit(1)
                .page("page")
                .period([SpendLimitPeriod::Daily])
                .user_ids(["string"]),
        )
        .await
        .unwrap();
}

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::organization::spend_limits::{
    BetaSpendLimitPeriod, effective::EffectiveListParams,
};

use crate::support::{mock_client, route};

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .spend_limits()
        .effective()
        .list(EffectiveListParams::new())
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
        .spend_limits()
        .effective()
        .list(
            EffectiveListParams::new()
                .limit(1)
                .page("page")
                .period([BetaSpendLimitPeriod::Daily])
                .user_ids(["string"]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

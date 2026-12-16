// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::organization::OrganizationRetrieveParams;

use crate::support::{mock_client, route};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .retrieve(OrganizationRetrieveParams::new())
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

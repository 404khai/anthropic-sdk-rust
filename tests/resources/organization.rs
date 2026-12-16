// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::organization::OrganizationRetrieveParams;

use crate::support::mock_client;

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .retrieve(OrganizationRetrieveParams::new())
        .await
        .unwrap();
}

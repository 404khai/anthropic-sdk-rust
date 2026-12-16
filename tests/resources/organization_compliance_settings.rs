// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::organization::compliance_settings::{
    ComplianceSettingRetrieveParams, ComplianceSettingUpdateParams, ComplianceSettingsStateParam,
};

use crate::support::mock_client;

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .compliance_settings()
        .retrieve(ComplianceSettingRetrieveParams::new())
        .await
        .unwrap();
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .compliance_settings()
        .update(ComplianceSettingUpdateParams::new(
            ComplianceSettingsStateParam::enabled(),
        ))
        .await
        .unwrap();
}

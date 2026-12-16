// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::compliance_settings::{
        BetaComplianceSettingsStateParam, ComplianceSettingRetrieveParams,
        ComplianceSettingUpdateParams,
    },
};

use crate::support::{mock_client, route};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .compliance_settings()
        .retrieve(ComplianceSettingRetrieveParams::new())
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .compliance_settings()
        .retrieve(
            ComplianceSettingRetrieveParams::new().betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .compliance_settings()
        .update(ComplianceSettingUpdateParams::new(
            BetaComplianceSettingsStateParam::enabled(),
        ))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .compliance_settings()
        .update(
            ComplianceSettingUpdateParams::new(BetaComplianceSettingsStateParam::enabled())
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

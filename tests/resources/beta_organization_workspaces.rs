// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::workspaces::{
        BetaAnthropicHumanReviewParam, BetaAnthropicHumanReviewParamType,
        BetaDataResidencyCreateConfig, BetaDataResidencyCreateConfigAllowedInferenceGeos,
        BetaDataResidencyUpdateConfig, BetaDataResidencyUpdateConfigAllowedInferenceGeos,
        BetaInferenceDataPrivacyCreateParam, BetaInferenceDataPrivacyUpdateParam, BetaInferenceGeo,
        BetaStorageMemberParam, BetaWorkspaceGeo, WorkspaceArchiveParams, WorkspaceCreateParams,
        WorkspaceListParams, WorkspaceRetrieveParams, WorkspaceUpdateParams,
    },
};

use crate::support::{assert_refuses_empty, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .workspaces()
        .create(WorkspaceCreateParams::new("Workspace Name"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .workspaces()
        .create(
            WorkspaceCreateParams::new("Workspace Name")
                .data_residency(
                    BetaDataResidencyCreateConfig::new()
                        .allowed_inference_geos(
                            BetaDataResidencyCreateConfigAllowedInferenceGeos::Unrestricted,
                        )
                        .default_inference_geo(BetaInferenceGeo::Global)
                        .workspace_geo(BetaWorkspaceGeo::Us),
                )
                .display_color("#6C5BB9")
                .external_key_id("ekey_01SDCCSbTxrXDpWc1phhtcfK")
                .inference_data_privacy(
                    BetaInferenceDataPrivacyCreateParam::new()
                        .human_review(BetaAnthropicHumanReviewParam::new(
                            BetaAnthropicHumanReviewParamType::Disabled,
                        ))
                        .safeguards_storage(BetaStorageMemberParam::internal())
                        .transcripts_storage(BetaStorageMemberParam::internal()),
                )
                .tags([
                    ("env".to_string(), "prod".to_string()),
                    ("team".to_string(), "platform".to_string()),
                ])
                .user_profile_id("uprof_01SDCCSbTxrXDpWc1phhtcfK")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .workspaces()
        .retrieve(WorkspaceRetrieveParams::new("workspace_id"))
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
        .workspaces()
        .retrieve(
            WorkspaceRetrieveParams::new("workspace_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_workspace_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .workspaces()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("workspace_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .workspaces()
        .update(WorkspaceUpdateParams::new("workspace_id"))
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
        .workspaces()
        .update(
            WorkspaceUpdateParams::new("workspace_id")
                .data_residency(
                    BetaDataResidencyUpdateConfig::new()
                        .allowed_inference_geos(
                            BetaDataResidencyUpdateConfigAllowedInferenceGeos::Unrestricted,
                        )
                        .default_inference_geo(BetaInferenceGeo::Global),
                )
                .display_color("#6C5BB9")
                .external_key_id("ekey_01SDCCSbTxrXDpWc1phhtcfK")
                .inference_data_privacy(
                    BetaInferenceDataPrivacyUpdateParam::new()
                        .human_review(BetaAnthropicHumanReviewParam::new(
                            BetaAnthropicHumanReviewParamType::Disabled,
                        ))
                        .safeguards_storage(BetaStorageMemberParam::internal())
                        .transcripts_storage(BetaStorageMemberParam::internal()),
                )
                .name("Workspace Name")
                .tags([
                    ("env".to_string(), Some("prod".to_string())),
                    ("team".to_string(), Some("platform".to_string())),
                ])
                .user_profile_id("uprof_01SDCCSbTxrXDpWc1phhtcfK")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_workspace_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .workspaces()
        .update("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("workspace_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .workspaces()
        .list(WorkspaceListParams::new())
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
        .workspaces()
        .list(
            WorkspaceListParams::new()
                .after_id("after_id")
                .before_id("before_id")
                .ids(["string"])
                .include_archived(true)
                .include_default(true)
                .limit(1)
                .user_profile_ids(["string"])
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .workspaces()
        .archive(WorkspaceArchiveParams::new("workspace_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .workspaces()
        .archive(
            WorkspaceArchiveParams::new("workspace_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive_rejects_empty_workspace_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .workspaces()
        .archive("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("workspace_id", result);
}

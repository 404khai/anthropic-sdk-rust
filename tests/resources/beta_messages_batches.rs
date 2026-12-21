// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::{
    beta::{
        AnthropicBeta,
        messages::{
            BetaAllowedCaller, BetaBillTo, BetaBillingPolicy, BetaCacheControlEphemeral,
            BetaCacheControlEphemeralTtl, BetaCitationCharLocationParam,
            BetaClearToolUses20250919Edit, BetaClearToolUses20250919EditClearToolInputs,
            BetaClearToolUses20250919EditKeep, BetaClearToolUses20250919EditTrigger,
            BetaContainerParams, BetaContextManagementConfig, BetaContextManagementConfigEdit,
            BetaDiagnosticsParam, BetaEffortLevel, BetaFallbacksParam, BetaInputTokensClearAtLeast,
            BetaJsonOutputFormat, BetaMessageParam, BetaMessageThreadParam, BetaMetadata,
            BetaOutputConfig, BetaRequestMcpServerToolConfiguration,
            BetaRequestMcpServerUrlDefinition, BetaResumptionEnabled, BetaSkillParams,
            BetaSkillParamsType, BetaSpeed, BetaSummarizeCompaction, BetaTextBlockParam,
            BetaTextCitationParam, BetaThinkingBlockBinding, BetaThinkingConfigAdaptive,
            BetaThinkingDisplayMode, BetaThinkingPrefixMismatchBehavior, BetaTokenTaskBudget,
            BetaTool, BetaToolChoiceAuto, BetaToolInputSchema, BetaToolUnion,
            MessageCreateServiceTier, MessageCreateSystem,
            batches::{
                BatchCancelParams, BatchCreateParams, BatchCreateRequest, BatchCreateRequestParams,
                BatchDeleteParams, BatchListParams, BatchResultsParams, BatchRetrieveParams,
            },
        },
    },
    messages::Model,
};

use crate::support::{assert_has_lines, assert_refuses_empty, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .messages()
        .batches()
        .create(BatchCreateParams::new([BatchCreateRequest::builder()
            .custom_id("my-custom-id-1")
            .params(BatchCreateRequestParams::new(
                Model::ClaudeOpus5_5,
                [BetaMessageParam::user("Hello, world")],
                1024,
            ))
            .build()]))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client.beta().messages().batches().create(
        BatchCreateParams::new(
            [BatchCreateRequest::builder()
                .custom_id("my-custom-id-1")
                .params(
                    BatchCreateRequestParams::new(
                        Model::ClaudeOpus5_5,
                        [BetaMessageParam::user("Hello, world")],
                        1024,
                    )
                        .billing_policy(BetaBillingPolicy::new().bill_to(BetaBillTo::Self_))
                        .cache_control(
                            BetaCacheControlEphemeral::new()
                                .ttl(BetaCacheControlEphemeralTtl::FiveMinutes),
                        )
                        .compaction(BetaSummarizeCompaction::new().instructions("instructions"))
                        .container(
                            BetaContainerParams::new()
                                .id("id")
                                .skills(
                                    [BetaSkillParams::builder()
                                        .skill_id("pdf")
                                        .skill_type(BetaSkillParamsType::Anthropic)
                                        .version("latest")
                                        .build()],
                                ),
                        )
                        .context_management(
                            BetaContextManagementConfig::new()
                                .edits(
                                    [BetaContextManagementConfigEdit::ClearToolUses20250919(
                                        BetaClearToolUses20250919Edit::new()
                                            .clear_at_least(BetaInputTokensClearAtLeast::new(0))
                                            .clear_tool_inputs(
                                                BetaClearToolUses20250919EditClearToolInputs::Bool(
                                                    true,
                                                ),
                                            )
                                            .exclude_tools(["string"])
                                            .keep(BetaClearToolUses20250919EditKeep::tool_uses(0))
                                            .trigger(
                                                BetaClearToolUses20250919EditTrigger::input_tokens(
                                                    1,
                                                ),
                                            ),
                                    )],
                                ),
                        )
                        .diagnostics(
                            BetaDiagnosticsParam::new().previous_message_id("previous_message_id"),
                        )
                        .fallback_credit_token("x")
                        .fallbacks(BetaFallbacksParam::Default)
                        .inference_geo("inference_geo")
                        .mcp_servers(
                            [BetaRequestMcpServerUrlDefinition::builder()
                                .name("name")
                                .url("url")
                                .authorization_token("authorization_token")
                                .tool_configuration(
                                    BetaRequestMcpServerToolConfiguration::new()
                                        .allowed_tools(["string"])
                                        .enabled(true),
                                )
                                .build()],
                        )
                        .metadata(
                            BetaMetadata::new().user_id("13803d75-b4b5-4c3e-b2a2-6f21399b021b"),
                        )
                        .output_config(
                            BetaOutputConfig::new()
                                .effort(BetaEffortLevel::Low)
                                .format(
                                    BetaJsonOutputFormat::new(serde_json::json!({ "foo": "bar" })),
                                )
                                .task_budget(BetaTokenTaskBudget::new(1024).remaining(0)),
                        )
                        .output_format(
                            BetaJsonOutputFormat::new(serde_json::json!({ "foo": "bar" })),
                        )
                        .resumption(BetaResumptionEnabled::new().token("token"))
                        .server_timeout_minutes(15)
                        .service_tier(MessageCreateServiceTier::Auto)
                        .speed(BetaSpeed::Standard)
                        .stop_sequences(["string"])
                        .stream(false)
                        .system(
                            MessageCreateSystem::Blocks(
                                vec![BetaTextBlockParam::new("Today's date is 2024-06-01.")
                                    .cache_control(
                                        BetaCacheControlEphemeral::new()
                                            .ttl(BetaCacheControlEphemeralTtl::FiveMinutes),
                                    )
                                    .citations(
                                        [BetaTextCitationParam::CharLocation(
                                            BetaCitationCharLocationParam::builder()
                                                .cited_text("The grass is green. The sky is blue.")
                                                .document_index(0)
                                                .document_title("x")
                                                .end_char_index(0)
                                                .start_char_index(0)
                                                .build(),
                                        )],
                                    )],
                            ),
                        )
                        .thinking(
                            BetaThinkingConfigAdaptive::new()
                                .block_binding(
                                    BetaThinkingBlockBinding::new()
                                        .prefix_mismatch_behavior(
                                            BetaThinkingPrefixMismatchBehavior::Error,
                                        ),
                                )
                                .display(BetaThinkingDisplayMode::Summarized),
                        )
                        .thread(BetaMessageThreadParam::create())
                        .tool_choice(BetaToolChoiceAuto::new().disable_parallel_tool_use(true))
                        .tools(
                            [BetaToolUnion::Custom(
                                BetaTool::new(
                                    "name",
                                    BetaToolInputSchema::new()
                                        .properties(
                                            serde_json::json!({ "location": { "description": "The city and state, e.g. San Francisco, CA", "type": "string" }, "unit": { "description": "Unit for the output - one of (celsius, fahrenheit)", "type": "string" } }),
                                        )
                                        .required(["location"]),
                                )
                                    .allowed_callers([BetaAllowedCaller::Direct])
                                    .cache_control(
                                        BetaCacheControlEphemeral::new()
                                            .ttl(BetaCacheControlEphemeralTtl::FiveMinutes),
                                    )
                                    .defer_loading(true)
                                    .description("Get the current weather in a given location")
                                    .eager_input_streaming(true)
                                    .input_examples([serde_json::json!({ "foo": "bar" })])
                                    .strict(true),
                            )],
                        ),
                )
                .build()],
        )
            .betas([AnthropicBeta::ComputerUse2024_10_22])
            .user_profile_id("anthropic-user-profile-id")
            .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
    ).options(route(&[("beta", "true")])).await.unwrap();
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .messages()
        .batches()
        .retrieve(BatchRetrieveParams::new("message_batch_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .messages()
        .batches()
        .retrieve(
            BatchRetrieveParams::new("message_batch_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_message_batch_id() {
    let client = test_client();
    let result = client
        .beta()
        .messages()
        .batches()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("message_batch_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .messages()
        .batches()
        .list(BatchListParams::new())
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .messages()
        .batches()
        .list(
            BatchListParams::new()
                .after_id("after_id")
                .before_id("before_id")
                .limit(1)
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .messages()
        .batches()
        .delete(BatchDeleteParams::new("message_batch_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .messages()
        .batches()
        .delete(
            BatchDeleteParams::new("message_batch_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_message_batch_id() {
    let client = test_client();
    let result = client
        .beta()
        .messages()
        .batches()
        .delete("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("message_batch_id", result);
}

#[tokio::test]
async fn cancel() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .messages()
        .batches()
        .cancel(BatchCancelParams::new("message_batch_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn cancel_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .messages()
        .batches()
        .cancel(
            BatchCancelParams::new("message_batch_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn cancel_rejects_empty_message_batch_id() {
    let client = test_client();
    let result = client
        .beta()
        .messages()
        .batches()
        .cancel("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("message_batch_id", result);
}

#[tokio::test]
async fn results() {
    let Some(client) = mock_client() else { return };
    let reply = client
        .beta()
        .messages()
        .batches()
        .results(BatchResultsParams::new("message_batch_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
    assert_has_lines(reply).await;
}

#[tokio::test]
async fn results_with_all_params() {
    let Some(client) = mock_client() else { return };
    let reply = client
        .beta()
        .messages()
        .batches()
        .results(
            BatchResultsParams::new("message_batch_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
    assert_has_lines(reply).await;
}

#[tokio::test]
async fn results_rejects_empty_message_batch_id() {
    let client = test_client();
    let result = client
        .beta()
        .messages()
        .batches()
        .results("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("message_batch_id", result);
}

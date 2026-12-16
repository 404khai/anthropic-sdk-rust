// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::messages::{
    AllowedCaller, CacheControlEphemeral, CacheControlEphemeralTtl, CitationCharLocationParam,
    ContainerParams, DiagnosticsParam, EffortLevel, JsonOutputFormat, MessageCreateServiceTier,
    MessageCreateSystem, MessageParam, Metadata, Model, OutputConfig, SkillParams, SkillParamsType,
    Speed, TextBlockParam, TextCitationParam, ThinkingConfigAdaptive, ThinkingDisplayMode, Tool,
    ToolChoiceAuto, ToolInputSchema, ToolUnion,
    batches::{
        BatchCancelParams, BatchCreateParams, BatchCreateRequest, BatchCreateRequestParams,
        BatchDeleteParams, BatchListParams, BatchResultsParams, BatchRetrieveParams,
    },
};

use crate::support::{assert_has_lines, assert_refuses_empty, mock_client, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .messages()
        .batches()
        .create(BatchCreateParams::new([BatchCreateRequest::builder()
            .custom_id("my-custom-id-1")
            .params(BatchCreateRequestParams::new(
                Model::ClaudeOpus5_5,
                [MessageParam::user("Hello, world")],
                1024,
            ))
            .build()]))
        .await
        .unwrap();
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client.messages().batches().create(
        BatchCreateParams::new(
            [BatchCreateRequest::builder()
                .custom_id("my-custom-id-1")
                .params(
                    BatchCreateRequestParams::new(
                        Model::ClaudeOpus5_5,
                        [MessageParam::user("Hello, world")],
                        1024,
                    )
                        .cache_control(
                            CacheControlEphemeral::new().ttl(CacheControlEphemeralTtl::FiveMinutes),
                        )
                        .container(
                            ContainerParams::new()
                                .id("id")
                                .skills(
                                    [SkillParams::builder()
                                        .skill_id("pdf")
                                        .skill_type(SkillParamsType::Anthropic)
                                        .version("latest")
                                        .build()],
                                ),
                        )
                        .diagnostics(
                            DiagnosticsParam::new().previous_message_id("previous_message_id"),
                        )
                        .inference_geo("inference_geo")
                        .metadata(Metadata::new().user_id("13803d75-b4b5-4c3e-b2a2-6f21399b021b"))
                        .output_config(
                            OutputConfig::new()
                                .effort(EffortLevel::Low)
                                .format(JsonOutputFormat::new(serde_json::json!({ "foo": "bar" }))),
                        )
                        .service_tier(MessageCreateServiceTier::Auto)
                        .speed(Speed::Standard)
                        .stop_sequences(["string"])
                        .stream(false)
                        .system(
                            MessageCreateSystem::Blocks(
                                vec![TextBlockParam::new("Today's date is 2024-06-01.")
                                    .cache_control(
                                        CacheControlEphemeral::new()
                                            .ttl(CacheControlEphemeralTtl::FiveMinutes),
                                    )
                                    .citations(
                                        [TextCitationParam::CharLocation(
                                            CitationCharLocationParam::builder()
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
                            ThinkingConfigAdaptive::new().display(ThinkingDisplayMode::Summarized),
                        )
                        .tool_choice(ToolChoiceAuto::new().disable_parallel_tool_use(true))
                        .tools(
                            [ToolUnion::Custom(
                                Tool::new(
                                    "name",
                                    ToolInputSchema::new()
                                        .properties(
                                            serde_json::json!({ "location": { "description": "The city and state, e.g. San Francisco, CA", "type": "string" }, "unit": { "description": "Unit for the output - one of (celsius, fahrenheit)", "type": "string" } }),
                                        )
                                        .required(["location"]),
                                )
                                    .allowed_callers([AllowedCaller::Direct])
                                    .cache_control(
                                        CacheControlEphemeral::new()
                                            .ttl(CacheControlEphemeralTtl::FiveMinutes),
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
            .user_profile_id("anthropic-user-profile-id")
            .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
    ).await.unwrap();
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .messages()
        .batches()
        .retrieve(BatchRetrieveParams::new("message_batch_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .messages()
        .batches()
        .retrieve(
            BatchRetrieveParams::new("message_batch_id")
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_message_batch_id() {
    let client = test_client();
    let result = client.messages().batches().retrieve("").await;
    assert_refuses_empty("message_batch_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .messages()
        .batches()
        .list(BatchListParams::new())
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .messages()
        .batches()
        .list(
            BatchListParams::new()
                .after_id("after_id")
                .before_id("before_id")
                .limit(1)
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn delete() {
    let Some(client) = mock_client() else { return };
    client
        .messages()
        .batches()
        .delete(BatchDeleteParams::new("message_batch_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .messages()
        .batches()
        .delete(
            BatchDeleteParams::new("message_batch_id")
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_message_batch_id() {
    let client = test_client();
    let result = client.messages().batches().delete("").await;
    assert_refuses_empty("message_batch_id", result);
}

#[tokio::test]
async fn cancel() {
    let Some(client) = mock_client() else { return };
    client
        .messages()
        .batches()
        .cancel(BatchCancelParams::new("message_batch_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn cancel_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .messages()
        .batches()
        .cancel(
            BatchCancelParams::new("message_batch_id")
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn cancel_rejects_empty_message_batch_id() {
    let client = test_client();
    let result = client.messages().batches().cancel("").await;
    assert_refuses_empty("message_batch_id", result);
}

#[tokio::test]
async fn results() {
    let Some(client) = mock_client() else { return };
    let reply = client
        .messages()
        .batches()
        .results(BatchResultsParams::new("message_batch_id"))
        .await
        .unwrap();
    assert_has_lines(reply).await;
}

#[tokio::test]
async fn results_with_all_params() {
    let Some(client) = mock_client() else { return };
    let reply = client
        .messages()
        .batches()
        .results(
            BatchResultsParams::new("message_batch_id")
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .await
        .unwrap();
    assert_has_lines(reply).await;
}

#[tokio::test]
async fn results_rejects_empty_message_batch_id() {
    let client = test_client();
    let result = client.messages().batches().results("").await;
    assert_refuses_empty("message_batch_id", result);
}

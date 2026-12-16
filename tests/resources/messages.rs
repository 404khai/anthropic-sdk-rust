// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::messages::{
    AllowedCaller, CacheControlEphemeral, CacheControlEphemeralTtl, CitationCharLocationParam,
    ContainerParams, DiagnosticsParam, EffortLevel, JsonOutputFormat, MessageCountTokensParams,
    MessageCountTokensSystem, MessageCountTokensTool, MessageCreateParams,
    MessageCreateServiceTier, MessageCreateSystem, MessageParam, Metadata, Model, OutputConfig,
    SkillParams, SkillParamsType, Speed, TextBlockParam, TextCitationParam, ThinkingConfigAdaptive,
    ThinkingDisplayMode, Tool, ToolChoiceAuto, ToolInputSchema, ToolUnion,
};

use crate::support::mock_client;

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .messages()
        .create(MessageCreateParams::new(
            Model::ClaudeOpus5_5,
            [MessageParam::user("Hello, world")],
            1024,
        ))
        .await
        .unwrap();
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client.messages().create(
        MessageCreateParams::new(Model::ClaudeOpus5_5, [MessageParam::user("Hello, world")], 1024)
            .cache_control(CacheControlEphemeral::new().ttl(CacheControlEphemeralTtl::FiveMinutes))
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
            .diagnostics(DiagnosticsParam::new().previous_message_id("previous_message_id"))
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
            .system(
                MessageCreateSystem::Blocks(
                    vec![TextBlockParam::new("Today's date is 2024-06-01.")
                        .cache_control(
                            CacheControlEphemeral::new().ttl(CacheControlEphemeralTtl::FiveMinutes),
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
            .thinking(ThinkingConfigAdaptive::new().display(ThinkingDisplayMode::Summarized))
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
                            CacheControlEphemeral::new().ttl(CacheControlEphemeralTtl::FiveMinutes),
                        )
                        .defer_loading(true)
                        .description("Get the current weather in a given location")
                        .eager_input_streaming(true)
                        .input_examples([serde_json::json!({ "foo": "bar" })])
                        .strict(true),
                )],
            )
            .user_profile_id("anthropic-user-profile-id")
            .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
    ).await.unwrap();
}

#[tokio::test]
async fn create_stream() {
    let Some(client) = mock_client() else { return };
    client
        .messages()
        .create_stream(MessageCreateParams::new(
            Model::ClaudeOpus5_5,
            [MessageParam::user("Hello, world")],
            1024,
        ))
        .await
        .unwrap();
}

#[tokio::test]
async fn count_tokens() {
    let Some(client) = mock_client() else { return };
    client
        .messages()
        .count_tokens(
            MessageCountTokensParams::builder()
                .messages([MessageParam::user("Hello, world")])
                .model(Model::ClaudeOpus5_5)
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn count_tokens_with_all_params() {
    let Some(client) = mock_client() else { return };
    client.messages().count_tokens(
        MessageCountTokensParams::builder()
            .messages([MessageParam::user("Hello, world")])
            .model(Model::ClaudeOpus5_5)
            .cache_control(CacheControlEphemeral::new().ttl(CacheControlEphemeralTtl::FiveMinutes))
            .output_config(
                OutputConfig::new()
                    .effort(EffortLevel::Low)
                    .format(JsonOutputFormat::new(serde_json::json!({ "foo": "bar" }))),
            )
            .speed(Speed::Standard)
            .system(
                MessageCountTokensSystem::Blocks(
                    vec![TextBlockParam::new("Today's date is 2024-06-01.")
                        .cache_control(
                            CacheControlEphemeral::new().ttl(CacheControlEphemeralTtl::FiveMinutes),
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
            .thinking(ThinkingConfigAdaptive::new().display(ThinkingDisplayMode::Summarized))
            .tool_choice(ToolChoiceAuto::new().disable_parallel_tool_use(true))
            .tools(
                [MessageCountTokensTool::Custom(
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
                            CacheControlEphemeral::new().ttl(CacheControlEphemeralTtl::FiveMinutes),
                        )
                        .defer_loading(true)
                        .description("Get the current weather in a given location")
                        .eager_input_streaming(true)
                        .input_examples([serde_json::json!({ "foo": "bar" })])
                        .strict(true),
                )],
            )
            .user_profile_id("anthropic-user-profile-id")
            .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
            .build(),
    ).await.unwrap();
}

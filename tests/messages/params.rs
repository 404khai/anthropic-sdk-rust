// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Params and the values that they are made of.

use anthropic::{
    transport::mock::MockHttpClient,
    types::{
        beta::{
            agents::{
                AgentCreateParams, BetaManagedAgentsModelConfigParams, {self},
            },
            messages as beta,
        },
        messages::{Message, MessageCountTokensParams, MessageParam, Model, SkillParams},
    },
};
use serde_json::json;

use crate::messages::support::*;

#[test]
fn count_tokens_params_drop_a_field_that_was_set_by_name() {
    let params = params()
        .extra_field("max_tokens", 5)
        .extra_field("tone", "dry");
    let count = json!(MessageCountTokensParams::from(&params));
    assert_eq!(
        (count.get("max_tokens"), &count["tone"]),
        (None, &json!("dry"))
    );
}

#[test]
fn message_params_convert_into_those_of_count_tokens() {
    let params = params().system("Be brief").extra_field("tone", "dry");
    let sent = json!(params);
    let counted = json!(MessageCountTokensParams::from(params));
    assert_eq!(
        (
            counted.get("max_tokens"),
            &counted["system"],
            &counted["tone"]
        ),
        (None, &sent["system"], &sent["tone"])
    );
}

#[test]
fn count_tokens_params_keep_the_headers() {
    let stable = params().user_profile_id("up_1").workspace_id("wrkspc_1");
    let stable = MessageCountTokensParams::from(&stable);
    assert_eq!(stable.user_profile_id.as_deref(), Some("up_1"));
    assert_eq!(stable.workspace_id.as_deref(), Some("wrkspc_1"));

    let params = beta_params().betas(["later"]);
    let params = params.user_profile_id("up_1").workspace_id("wrkspc_1");
    let beta = beta::MessageCountTokensParams::from(&params);
    assert_eq!(beta.betas, params.betas);
    assert_eq!(beta.user_profile_id.as_deref(), Some("up_1"));
    assert_eq!(beta.workspace_id.as_deref(), Some("wrkspc_1"));
    assert_eq!(json!(beta).get("max_tokens"), None);
}

#[test]
fn a_skill_is_anthropics_or_custom() {
    let skill = |kind: &str| json!({ "type": kind, "skill_id": "xlsx" });
    assert_eq!(json!(SkillParams::anthropic("xlsx")), skill("anthropic"));
    assert_eq!(json!(SkillParams::custom("xlsx")), skill("custom"));
    let beta = [
        beta::BetaSkillParams::anthropic("xlsx"),
        beta::BetaSkillParams::custom("xlsx"),
    ];
    assert_eq!(json!(beta), json!([skill("anthropic"), skill("custom")]));
}

#[test]
fn an_agents_effort_is_sent_as_it_was_received() {
    let json = json!({ "type": "xhigh" });
    let effort: agents::BetaManagedAgentsEffort = serde_json::from_value(json.clone()).unwrap();
    let sent = agents::BetaManagedAgentsEffortParams::from(effort);
    assert!(matches!(
        sent,
        agents::BetaManagedAgentsEffortParams::XHigh(_)
    ));
    assert_eq!(json!(sent), json);
}

#[test]
fn an_agents_model_goes_back_with_its_settings() {
    let json = json!({
        "id": "claude-new",
        "effort": { "type": "high" },
        "inference_geo": "us",
        "speed": "fast",
        "later": 1,
    });
    let model: agents::BetaManagedAgentsModelConfig = serde_json::from_value(json.clone()).unwrap();
    let update = agents::AgentUpdateParams::new("agent_1").model(model.clone());
    assert_eq!(json!(update), json!({ "model": json }));

    let slower = BetaManagedAgentsModelConfigParams::from(model)
        .speed(agents::BetaManagedAgentsSpeed::Standard);
    let mut changed = json;
    changed["speed"] = json!("standard");
    assert_eq!(json!(slower), changed);

    for json in [json!({ "id": "m" }), json!({ "id": "m", "speed": null })] {
        let model: agents::BetaManagedAgentsModelConfig =
            serde_json::from_value(json.clone()).unwrap();
        let params = AgentCreateParams::builder().name("a").model(model).build();
        assert_eq!(json!(params)["model"], json);
    }
}

#[test]
fn an_agents_lists_go_back_into_an_update() {
    let policy = json!({ "type": "always_ask" });
    let tools = json!([
        {
            "type": "agent_toolset_20260401",
            "default_config": { "enabled": true, "permission_policy": policy },
            "configs": [
                { "type": "bash", "name": "bash", "enabled": false, "permission_policy": policy },
            ],
        },
        { "type": "future_tool", "setting": 1 },
        {
            "type": "mcp_toolset",
            "mcp_server_name": "docs",
            "default_config": { "enabled": true, "permission_policy": policy },
            "configs": [{ "name": "search", "enabled": false, "permission_policy": policy }],
        },
        { "type": "custom", "name": "a", "description": "b", "input_schema": { "type": "object" } },
    ]);
    let skills = json!([{ "type": "custom", "skill_id": "skill_1", "version": "1" }]);
    let servers = json!([{ "type": "url", "name": "docs", "url": "https://example.com/" }]);
    let mut agent = agents::BetaManagedAgentsAgent::default();
    agent.tools = serde_json::from_value(tools.clone()).unwrap();
    agent.skills = serde_json::from_value(skills.clone()).unwrap();
    agent.mcp_servers = serde_json::from_value(servers.clone()).unwrap();
    let update = agents::AgentUpdateParams::new("agent_1")
        .tools(agent.tools)
        .skills(agent.skills)
        .mcp_servers(agent.mcp_servers);
    assert!(matches!(
        update.tools.as_deref(),
        anthropic::Nullable::Some([
            agents::BetaManagedAgentsAgentToolParams::AgentToolset20260401(_),
            agents::BetaManagedAgentsAgentToolParams::Unknown(_),
            agents::BetaManagedAgentsAgentToolParams::McpToolset(_),
            agents::BetaManagedAgentsAgentToolParams::Custom(_)
        ])
    ));
    assert_eq!(json!(update.tools), tools);
    assert_eq!(json!(update.skills), skills);
    assert_eq!(json!(update.mcp_servers), servers);
}

#[tokio::test]
async fn a_model_stands_for_its_id() {
    let mock = MockHttpClient::new();
    let client = mock.client();
    let opus = Model::ClaudeOpus5_5;
    for _ in 0..4 {
        mock.push_json(404, "{}");
    }
    client.models().retrieve(&opus).await.unwrap_err();
    client.models().retrieve(opus.clone()).await.unwrap_err();
    client.beta().models().retrieve(&opus).await.unwrap_err();
    client.beta().models().retrieve(opus).await.unwrap_err();
    let paths = mock
        .requests()
        .into_iter()
        .map(|sent| sent.uri.path().to_owned());
    assert_eq!(paths.collect::<Vec<_>>(), ["/v1/models/claude-opus-5-5"; 4]);
}

#[test]
fn a_message_converts_into_an_assistant_turn() {
    let turn = MessageParam::from(Message::default());
    assert!(matches!(turn, MessageParam::Assistant(_)));
}

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

shapes!(
    usage_list_group_by_item_shapes,
    anthropic::types::beta::organization::analytics::usage::UsageListGroupByItem,
    r#""actor""#,
    r#""x""#,
);
request!(
    usage_list_tags_request,
    anthropic::types::beta::organization::analytics::usage::UsageListTags,
    r#"{}"#,
);
reply!(
    beta_analytics_usage_group_reply,
    anthropic::types::beta::organization::analytics::usage::BetaAnalyticsUsageGroup,
    r#"{"actor":{"type":"user_actor","deleted":true,"email_address":"x","name":"x","user_id":"x"},"actor_type":"api_actor","agent_id":"x","api_key_id":"x","claude_project_id":"x","claude_tag_category":"dm","claude_tag_user_id":"x","context_window":"0-200k","deployment_id":"x","environment_id":"x","inference_geo":"global","model":"x","organization_id":"x","product":"x","rbac_group_id":"x","service_tier":"batch","session_id":"x","slack_channel_id":"x","speed":"fast","tags":{},"user_profile_id":"x","workspace_id":"x"}"#,
);
words!(
    beta_analytics_usage_group_by_words,
    anthropic::types::beta::organization::analytics::usage::BetaAnalyticsUsageGroupBy,
);
reply!(
    beta_analytics_usage_item_reply,
    anthropic::types::beta::organization::analytics::usage::BetaAnalyticsUsageItem,
    r#"{"ending_at":"2026-01-01T00:00:00Z","group":{"actor":{"type":"user_actor","deleted":true,"email_address":"x","name":"x","user_id":"x"},"actor_type":"api_actor","agent_id":"x","api_key_id":"x","claude_project_id":"x","claude_tag_category":"dm","claude_tag_user_id":"x","context_window":"0-200k","deployment_id":"x","environment_id":"x","inference_geo":"global","model":"x","organization_id":"x","product":"x","rbac_group_id":"x","service_tier":"batch","session_id":"x","slack_channel_id":"x","speed":"fast","tags":{},"user_profile_id":"x","workspace_id":"x"},"starting_at":"2026-01-01T00:00:00Z","usage":{"cache_creation":{"ephemeral_1h_input_tokens":1,"ephemeral_5m_input_tokens":1},"cache_read_input_tokens":1,"output_tokens":1,"requests":1,"server_tool_use":{"web_search_requests":1},"total_tokens":1,"uncached_input_tokens":1}}"#,
);
reply!(
    beta_analytics_usage_metrics_reply,
    anthropic::types::beta::organization::analytics::usage::BetaAnalyticsUsageMetrics,
    r#"{"cache_creation":{"ephemeral_1h_input_tokens":1,"ephemeral_5m_input_tokens":1},"cache_read_input_tokens":1,"output_tokens":1,"requests":1,"server_tool_use":{"web_search_requests":1},"total_tokens":1,"uncached_input_tokens":1}"#,
);
words!(
    beta_analytics_usage_order_by_words,
    anthropic::types::beta::organization::analytics::usage::BetaAnalyticsUsageOrderBy,
);

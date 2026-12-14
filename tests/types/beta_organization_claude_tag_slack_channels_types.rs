// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

request!(
    slack_channel_create_params_request,
    anthropic::types::beta::organization::claude_tag::slack_channels::SlackChannelCreateParams,
    r#"{"slack":{"channel_id":"x","workspace_id":"x"},"settings":{}}"#,
);
reply!(
    beta_claude_tag_deleted_slack_channel_reply,
    anthropic::types::beta::organization::claude_tag::slack_channels::BetaClaudeTagDeletedSlackChannel,
    r#"{"type":"slack_channel_deleted","id":"x"}"#,
);
reply!(
    beta_claude_tag_slack_channel_reply,
    anthropic::types::beta::organization::claude_tag::slack_channels::BetaClaudeTagSlackChannel,
    r#"{"type":"slack_channel","id":"x","created_at":"2026-01-01T00:00:00Z","settings":{"enabled":true,"environment_id":"x","guest_policy":{"type":"allow"},"instructions":"x","model":"x","reply_mode":{"type":"automatic"}},"slack":{"channel_id":"x","workspace_id":"x"},"sources":{"enabled":{"type":"slack_channel","slack_channel_id":"x"},"environment_id":{"type":"slack_channel","slack_channel_id":"x"},"guest_policy":{"type":"slack_channel","slack_channel_id":"x"},"instructions":[],"model":{"type":"slack_channel","slack_channel_id":"x"},"reply_mode":{"type":"slack_channel","slack_channel_id":"x"}},"updated_at":"2026-01-01T00:00:00Z"}"#,
);

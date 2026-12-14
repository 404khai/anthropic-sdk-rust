// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

reply!(
    beta_claude_tag_slack_workspace_reply,
    anthropic::types::beta::organization::claude_tag::slack_workspaces::BetaClaudeTagSlackWorkspace,
    r#"{"type":"slack_workspace","id":"x","created_at":"2026-01-01T00:00:00Z","settings":{"enabled":true,"environment_id":"x","guest_policy":{"type":"allow"},"instructions":"x","model":"x","reply_mode":{"type":"automatic"}},"slack":{"workspace_id":"x"},"sources":{"enabled":{"type":"slack_channel","slack_channel_id":"x"},"environment_id":{"type":"slack_channel","slack_channel_id":"x"},"guest_policy":{"type":"slack_channel","slack_channel_id":"x"},"instructions":[],"model":{"type":"slack_channel","slack_channel_id":"x"},"reply_mode":{"type":"slack_channel","slack_channel_id":"x"}},"updated_at":"2026-01-01T00:00:00Z"}"#,
);

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

reply!(
    beta_plugin_version_reply,
    anthropic::types::beta::organization::plugins::versions::BetaPluginVersion,
    r#"{"type":"plugin_version","id":"x","components":[],"content_scan":{"assessment":"fail","reason":"covert_behavior_override","status":"completed"},"created_at":"2026-01-01T00:00:00Z","created_by":{"type":"user_actor","email_address":"x","user_id":"x"},"description":"x","display_name":"x","manifest_version":"x","plugin_id":"x","reach":"contained","release_notes":"x"}"#,
);

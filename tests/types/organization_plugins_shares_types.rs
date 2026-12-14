// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

words!(
    share_list_target_type_words,
    anthropic::types::organization::plugins::shares::ShareListTargetType,
);
reply!(
    plugin_share_reply,
    anthropic::types::organization::plugins::shares::PluginShare,
    r#"{"type":"plugin_share","granted_at":"2026-01-01T00:00:00Z","plugin_id":"x","target":{"type":"organization"}}"#,
);

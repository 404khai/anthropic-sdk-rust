// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

request!(
    bundle_create_params_request,
    anthropic::types::beta::organization::claude_tag::bundles::BundleCreateParams,
    r#"{"display_name":"x","description":"x","instructions":"x"}"#,
);
reply!(
    beta_claude_tag_bundle_reply,
    anthropic::types::beta::organization::claude_tag::bundles::BetaClaudeTagBundle,
    r#"{"type":"bundle","id":"x","created_at":"2026-01-01T00:00:00Z","description":"x","display_name":"x","instructions":"x","updated_at":"2026-01-01T00:00:00Z"}"#,
);

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

request!(
    rbac_group_default_update_params_request,
    anthropic::types::beta::organization::claude_code::managed_settings::rbac_group_default::RbacGroupDefaultUpdateParams,
    r#"{"settings":{}}"#,
);
reply!(
    beta_claude_code_rbac_group_default_managed_settings_reply,
    anthropic::types::beta::organization::claude_code::managed_settings::rbac_group_default::BetaClaudeCodeRbacGroupDefaultManagedSettings,
    r#"{"type":"claude_code_rbac_group_default_managed_settings","settings":{},"updated_at":"2026-01-01T00:00:00Z"}"#,
);

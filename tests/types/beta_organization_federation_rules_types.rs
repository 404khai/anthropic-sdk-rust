// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

request!(
    rule_create_params_request,
    anthropic::types::beta::organization::federation::rules::RuleCreateParams,
    r#"{"issuer_id":"x","match":{},"name":"x","oauth_scope":"x","target":{"type":"service_account","service_account_id":"x"},"applies_to_all_workspaces":true,"attributes":{},"description":"x","token_lifetime_seconds":1,"workspace_id":"x"}"#,
);
reply!(
    beta_federation_rule_reply,
    anthropic::types::beta::organization::federation::rules::BetaFederationRule,
    r#"{"type":"federation_rule","id":"x","applies_to_all_workspaces":true,"archived_at":"2026-01-01T00:00:00Z","archived_by_actor_id":"x","attributes":{},"created_at":"2026-01-01T00:00:00Z","created_by_actor_id":"x","description":"x","issuer_id":"x","issuer_name":"x","match":{},"name":"x","oauth_scope":"x","target":{"type":"service_account","service_account_id":"x"},"token_lifetime_seconds":1,"updated_at":"2026-01-01T00:00:00Z","updated_by_actor_id":"x","workspace_id":"x","workspace_ids":[]}"#,
);
reply!(
    beta_federation_rule_match_reply,
    anthropic::types::beta::organization::federation::rules::BetaFederationRuleMatch,
    r#"{}"#,
);
kinds!(
    beta_federation_rule_target_kinds,
    anthropic::types::beta::organization::federation::rules::BetaFederationRuleTarget,
    "type",
    r#"{"type":"service_account","service_account_id":"x"}"#,
);
reply!(
    beta_federation_rule_workspace_reply,
    anthropic::types::beta::organization::federation::rules::BetaFederationRuleWorkspace,
    r#"{"type":"federation_rule_workspace","created_at":"2026-01-01T00:00:00Z","created_by_actor_id":"x","federation_rule_id":"x","workspace_id":"x","workspace_name":"x"}"#,
);
reply!(
    beta_service_account_target_reply,
    anthropic::types::beta::organization::federation::rules::BetaServiceAccountTarget,
    r#"{"type":"service_account","service_account_id":"x"}"#,
);

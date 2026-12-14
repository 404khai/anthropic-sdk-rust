// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

words!(
    service_account_create_organization_role_words,
    anthropic::types::beta::organization::service_accounts::ServiceAccountCreateOrganizationRole,
);
request!(
    service_account_create_params_request,
    anthropic::types::beta::organization::service_accounts::ServiceAccountCreateParams,
    r#"{"name":"x","description":"x","organization_role":"admin"}"#,
);
words!(
    service_account_update_organization_role_words,
    anthropic::types::beta::organization::service_accounts::ServiceAccountUpdateOrganizationRole,
);
reply!(
    beta_service_account_reply,
    anthropic::types::beta::organization::service_accounts::BetaServiceAccount,
    r#"{"type":"service_account","id":"x","archived_at":"2026-01-01T00:00:00Z","archived_by_actor_id":"x","created_at":"2026-01-01T00:00:00Z","created_by_actor_id":"x","description":"x","name":"x","organization_role":"admin","updated_at":"2026-01-01T00:00:00Z","updated_by_actor_id":"x"}"#,
);
words!(
    beta_service_account_organization_role_words,
    anthropic::types::beta::organization::service_accounts::BetaServiceAccountOrganizationRole,
);
reply!(
    beta_service_account_workspace_member_reply,
    anthropic::types::beta::organization::service_accounts::BetaServiceAccountWorkspaceMember,
    r#"{"type":"service_account_workspace_member","created_by_actor_id":"x","implicit":true,"service_account_id":"x","workspace_id":"x","workspace_role":"workspace_admin"}"#,
);

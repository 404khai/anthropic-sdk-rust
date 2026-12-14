// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

request!(
    vault_create_params_request,
    anthropic::types::beta::vaults::VaultCreateParams,
    r#"{"display_name":"x","metadata":{}}"#,
);
reply!(
    beta_managed_agents_deleted_vault_reply,
    anthropic::types::beta::vaults::BetaManagedAgentsDeletedVault,
    r#"{"type":"vault_deleted","id":"x"}"#,
);
reply!(
    beta_managed_agents_vault_reply,
    anthropic::types::beta::vaults::BetaManagedAgentsVault,
    r#"{"type":"vault","id":"x","archived_at":"2026-01-01T00:00:00Z","created_at":"2026-01-01T00:00:00Z","display_name":"x","metadata":{},"updated_at":"2026-01-01T00:00:00Z"}"#,
);

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

reply!(
    service_account_remove_response_reply,
    anthropic::types::beta::organization::workspaces::service_accounts::ServiceAccountRemoveResponse,
    r#"{"type":"service_account_workspace_member_deleted","service_account_id":"x","workspace_id":"x"}"#,
);

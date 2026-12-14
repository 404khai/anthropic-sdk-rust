// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

reply!(
    workspace_remove_response_reply,
    anthropic::types::beta::organization::service_accounts::workspaces::WorkspaceRemoveResponse,
    r#"{"type":"service_account_workspace_member_deleted","service_account_id":"x","workspace_id":"x"}"#,
);

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

reply!(
    workspace_remove_response_reply,
    anthropic::types::beta::organization::federation::rules::workspaces::WorkspaceRemoveResponse,
    r#"{"type":"federation_rule_workspace_deleted","federation_rule_id":"x","workspace_id":"x"}"#,
);

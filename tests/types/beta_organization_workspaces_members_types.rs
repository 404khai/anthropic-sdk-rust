// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

reply!(
    member_remove_response_reply,
    anthropic::types::beta::organization::workspaces::members::MemberRemoveResponse,
    r#"{"type":"workspace_member_deleted","user_id":"x","workspace_id":"x"}"#,
);

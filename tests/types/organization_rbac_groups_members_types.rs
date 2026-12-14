// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

reply!(
    deleted_rbac_group_member_reply,
    anthropic::types::organization::rbac_groups::members::DeletedRbacGroupMember,
    r#"{"type":"rbac_group_member_deleted","rbac_group_id":"x","user_id":"x"}"#,
);
reply!(
    rbac_group_member_reply,
    anthropic::types::organization::rbac_groups::members::RbacGroupMember,
    r#"{"type":"rbac_group_member","created_at":"2026-01-01T00:00:00Z","email":"x","rbac_group_id":"x","user_id":"x"}"#,
);

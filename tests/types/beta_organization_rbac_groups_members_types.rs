// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

reply!(
    beta_deleted_rbac_group_member_reply,
    anthropic::types::beta::organization::rbac_groups::members::BetaDeletedRbacGroupMember,
    r#"{"type":"rbac_group_member_deleted","rbac_group_id":"x","user_id":"x"}"#,
);
reply!(
    beta_rbac_group_member_reply,
    anthropic::types::beta::organization::rbac_groups::members::BetaRbacGroupMember,
    r#"{"type":"rbac_group_member","created_at":"2026-01-01T00:00:00Z","email":"x","rbac_group_id":"x","user_id":"x"}"#,
);

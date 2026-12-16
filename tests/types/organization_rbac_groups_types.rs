// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

request!(
    rbac_group_create_params_request,
    anthropic::types::organization::rbac_groups::RbacGroupCreateParams,
    r#"{"name":"x"}"#,
);
reply!(
    deleted_rbac_group_reply,
    anthropic::types::organization::rbac_groups::DeletedRbacGroup,
    r#"{"type":"rbac_group_deleted","id":"x","rbac_group_id":"x"}"#,
);
reply!(
    rbac_group_reply,
    anthropic::types::organization::rbac_groups::RbacGroup,
    r#"{"type":"rbac_group","id":"x","created_at":"2026-01-01T00:00:00Z","name":"x","role_ids":[],"source_type":"direct","updated_at":"2026-01-01T00:00:00Z"}"#,
);
words!(
    rbac_group_source_type_words,
    anthropic::types::organization::rbac_groups::RbacGroupSourceType,
);

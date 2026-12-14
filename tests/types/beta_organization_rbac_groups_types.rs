// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

request!(
    rbac_group_create_params_request,
    anthropic::types::beta::organization::rbac_groups::RbacGroupCreateParams,
    r#"{"name":"x"}"#,
);
reply!(
    beta_deleted_rbac_group_reply,
    anthropic::types::beta::organization::rbac_groups::BetaDeletedRbacGroup,
    r#"{"type":"rbac_group_deleted","id":"x","rbac_group_id":"x"}"#,
);
reply!(
    beta_rbac_group_reply,
    anthropic::types::beta::organization::rbac_groups::BetaRbacGroup,
    r#"{"type":"rbac_group","id":"x","created_at":"2026-01-01T00:00:00Z","name":"x","role_ids":[],"source_type":"direct","updated_at":"2026-01-01T00:00:00Z"}"#,
);
words!(
    beta_rbac_group_source_type_words,
    anthropic::types::beta::organization::rbac_groups::BetaRbacGroupSourceType,
);

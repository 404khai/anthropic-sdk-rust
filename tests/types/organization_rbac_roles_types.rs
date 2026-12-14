// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

reply!(
    rbac_role_reply,
    anthropic::types::organization::rbac_roles::RbacRole,
    r#"{"type":"rbac_role","id":"x","created_at":"2026-01-01T00:00:00Z","display_name":"x","source":{"type":"built_in"},"updated_at":"2026-01-01T00:00:00Z"}"#,
);
kinds!(
    rbac_role_source_kinds,
    anthropic::types::organization::rbac_roles::RbacRoleSource,
    "type",
    r#"{"type":"built_in"}"#,
    r#"{"type":"custom"}"#,
);
reply!(
    rbac_role_source_built_in_reply,
    anthropic::types::organization::rbac_roles::RbacRoleSourceBuiltIn,
    r#"{"type":"built_in"}"#,
);
reply!(
    rbac_role_source_custom_reply,
    anthropic::types::organization::rbac_roles::RbacRoleSourceCustom,
    r#"{"type":"custom"}"#,
);

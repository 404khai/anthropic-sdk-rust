// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

reply!(
    beta_rbac_role_reply,
    anthropic::types::beta::organization::rbac_roles::BetaRbacRole,
    r#"{"type":"rbac_role","id":"x","created_at":"2026-01-01T00:00:00Z","display_name":"x","source":{"type":"built_in"},"updated_at":"2026-01-01T00:00:00Z"}"#,
);
kinds!(
    beta_rbac_role_source_kinds,
    anthropic::types::beta::organization::rbac_roles::BetaRbacRoleSource,
    "type",
    r#"{"type":"built_in"}"#,
    r#"{"type":"custom"}"#,
);
reply!(
    beta_rbac_role_source_built_in_reply,
    anthropic::types::beta::organization::rbac_roles::BetaRbacRoleSourceBuiltIn,
    r#"{"type":"built_in"}"#,
);
reply!(
    beta_rbac_role_source_custom_reply,
    anthropic::types::beta::organization::rbac_roles::BetaRbacRoleSourceCustom,
    r#"{"type":"custom"}"#,
);

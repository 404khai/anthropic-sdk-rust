// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

reply!(
    beta_connector_rbac_role_reply,
    anthropic::types::beta::organization::connectors::rbac_roles::BetaConnectorRbacRole,
    r#"{"type":"connector_rbac_role","connector_id":"x","granted_via":"all_connectors","permission":"allow","rbac_role_id":"x"}"#,
);
words!(
    beta_connector_rbac_role_granted_via_words,
    anthropic::types::beta::organization::connectors::rbac_roles::BetaConnectorRbacRoleGrantedVia,
);
words!(
    beta_connector_rbac_role_permission_words,
    anthropic::types::beta::organization::connectors::rbac_roles::BetaConnectorRbacRolePermission,
);

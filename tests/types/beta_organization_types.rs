// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

reply!(
    beta_organization_reply,
    anthropic::types::beta::organization::BetaOrganization,
    r#"{"type":"organization","id":"x","name":"x"}"#,
);
words!(
    beta_organization_role_words,
    anthropic::types::beta::organization::BetaOrganizationRole
);

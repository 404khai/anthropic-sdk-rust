// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

reply!(
    organization_info_reply,
    anthropic::types::organization::OrganizationInfo,
    r#"{"type":"organization","id":"x","name":"x"}"#,
);
words!(
    organization_role_words,
    anthropic::types::organization::OrganizationRole
);

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

reply!(
    beta_deleted_skill_version_reply,
    anthropic::types::beta::skills::versions::BetaDeletedSkillVersion,
    r#"{"type":"skill_version_deleted","id":"x"}"#,
);
reply!(
    beta_skill_version_reply,
    anthropic::types::beta::skills::versions::BetaSkillVersion,
    r#"{"type":"skill_version","id":"x","created_at":"2026-01-01T00:00:00Z","description":"x","name":"x","skill_id":"x"}"#,
);

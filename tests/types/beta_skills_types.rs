// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

reply!(
    beta_deleted_skill_reply,
    anthropic::types::beta::skills::BetaDeletedSkill,
    r#"{"type":"skill_deleted","id":"x"}"#,
);
reply!(
    beta_skill_reply,
    anthropic::types::beta::skills::BetaSkill,
    r#"{"type":"skill","id":"x","created_at":"2026-01-01T00:00:00Z","display_name":"x","latest_version_id":"x","source":{"type":"custom"},"updated_at":"2026-01-01T00:00:00Z"}"#,
);
reply!(
    beta_skill_source_reply,
    anthropic::types::beta::skills::BetaSkillSource,
    r#"{"type":"custom"}"#,
);
words!(
    beta_skill_source_type_words,
    anthropic::types::beta::skills::BetaSkillSourceType
);

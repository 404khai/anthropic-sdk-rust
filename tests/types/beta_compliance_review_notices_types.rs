// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

reply!(
    beta_compliance_review_notice_reply,
    anthropic::types::beta::compliance::review::notices::BetaComplianceReviewNotice,
    r#"{"type":"compliance_review_notice","id":"x","case_ids":[],"created_at":"2026-01-01T00:00:00Z","kind":{"type":"response_requested"},"message":"x","organization_id":"x","respond_by":"2026-01-01T00:00:00Z"}"#,
);
reply!(
    beta_compliance_review_notice_kind_reply,
    anthropic::types::beta::compliance::review::notices::BetaComplianceReviewNoticeKind,
    r#"{"type":"response_requested"}"#,
);
words!(
    beta_compliance_review_notice_kind_type_words,
    anthropic::types::beta::compliance::review::notices::BetaComplianceReviewNoticeKindType,
);

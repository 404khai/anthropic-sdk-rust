// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

reply!(
    beta_eligibility_list_reply,
    anthropic::types::beta::user_profiles::eligibility_lists::BetaEligibilityList,
    r#"{"type":"eligibility_list","id":"x","created_at":"2026-01-01T00:00:00Z","file":{"sha256":"x","size_bytes":1},"policy":"x"}"#,
);
reply!(
    beta_eligibility_list_file_reply,
    anthropic::types::beta::user_profiles::eligibility_lists::BetaEligibilityListFile,
    r#"{"sha256":"x","size_bytes":1}"#,
);
reply!(
    beta_eligibility_list_file_retired_error_details_reply,
    anthropic::types::beta::user_profiles::eligibility_lists::BetaEligibilityListFileRetiredErrorDetails,
    r#"{"error_code":"eligibility_list_file_retired"}"#,
);
reply!(
    beta_eligibility_list_not_found_error_details_reply,
    anthropic::types::beta::user_profiles::eligibility_lists::BetaEligibilityListNotFoundErrorDetails,
    r#"{"error_code":"eligibility_list_not_found"}"#,
);

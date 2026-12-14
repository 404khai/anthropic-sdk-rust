// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

reply!(
    beta_connector_request_reply,
    anthropic::types::beta::organization::connector_requests::BetaConnectorRequest,
    r#"{"type":"connector_request","blocked":true,"connector_id":"x","created_at":"2026-01-01T00:00:00Z","directory_connector":{"type":"directory_connector","id":"x","description":"x","directory_url":"x","name":"x","url":"x"},"latest_requested_at":"2026-01-01T00:00:00Z","resolution_id":"x","resolved_at":"2026-01-01T00:00:00Z","resolved_by":{"type":"user_actor","email_address":"x","name":"x","user_id":"x"},"status":"approved"}"#,
);
kinds!(
    beta_connector_request_resolved_by_kinds,
    anthropic::types::beta::organization::connector_requests::BetaConnectorRequestResolvedBy,
    "type",
    r#"{"type":"user_actor","email_address":"x","name":"x","user_id":"x"}"#,
    r#"{"type":"api_actor","api_key_id":"x"}"#,
);
words!(
    beta_connector_request_status_words,
    anthropic::types::beta::organization::connector_requests::BetaConnectorRequestStatus,
);

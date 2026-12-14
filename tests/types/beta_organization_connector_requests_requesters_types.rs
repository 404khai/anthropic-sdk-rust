// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

reply!(
    beta_connector_request_requester_reply,
    anthropic::types::beta::organization::connector_requests::requesters::BetaConnectorRequestRequester,
    r#"{"type":"connector_request_requester","actor":{"type":"user_actor","email_address":"x","name":"x","user_id":"x"},"created_at":"2026-01-01T00:00:00Z","directory_connector_id":"x","resolution_id":"x","resolved_at":"2026-01-01T00:00:00Z","resolved_by":{"type":"user_actor","email_address":"x","name":"x","user_id":"x"},"status":"approved"}"#,
);
kinds!(
    beta_connector_request_requester_actor_kinds,
    anthropic::types::beta::organization::connector_requests::requesters::BetaConnectorRequestRequesterActor,
    "type",
    r#"{"type":"user_actor","email_address":"x","name":"x","user_id":"x"}"#,
    r#"{"type":"api_actor","api_key_id":"x"}"#,
);

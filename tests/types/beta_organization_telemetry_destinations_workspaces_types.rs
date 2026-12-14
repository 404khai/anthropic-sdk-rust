// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

reply!(
    beta_deleted_telemetry_destination_workspace_reply,
    anthropic::types::beta::organization::telemetry_destinations::workspaces::BetaDeletedTelemetryDestinationWorkspace,
    r#"{"type":"telemetry_destination_workspace_deleted","telemetry_destination_id":"x","workspace_id":"x"}"#,
);
reply!(
    beta_telemetry_destination_workspace_reply,
    anthropic::types::beta::organization::telemetry_destinations::workspaces::BetaTelemetryDestinationWorkspace,
    r#"{"type":"telemetry_destination_workspace","created_at":"2026-01-01T00:00:00Z","telemetry_destination_id":"x","workspace_id":"x"}"#,
);

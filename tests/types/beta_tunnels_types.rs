// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

request!(
    tunnel_create_params_request,
    anthropic::types::beta::tunnels::TunnelCreateParams,
    r#"{"display_name":"x"}"#,
);
reply!(
    beta_tunnel_reply,
    anthropic::types::beta::tunnels::BetaTunnel,
    r#"{"type":"tunnel","id":"x","archived_at":"2026-01-01T00:00:00Z","created_at":"2026-01-01T00:00:00Z","display_name":"x","domain":"x"}"#,
);
reply!(
    beta_tunnel_token_reply,
    anthropic::types::beta::tunnels::BetaTunnelToken,
    r#"{"type":"tunnel_token","id":"x","tunnel_token":"x"}"#,
);
secrets!(
    beta_tunnel_token_secrets,
    anthropic::types::beta::tunnels::BetaTunnelToken,
    r#"{"type":"tunnel_token","id":"x","tunnel_token":"hunter2"}"#,
);

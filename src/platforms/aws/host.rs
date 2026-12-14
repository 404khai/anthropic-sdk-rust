// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::{Aws, Client, ClientBuilder};
use crate::{
    ConfigError,
    client::env_var,
    host::{BuildContext, Host},
    hosts::aws::ROUTES,
    platforms::{
        aws_auth::{AwsPlatform, AwsService, Service},
        settings::blank,
    },
};

const WORKSPACE_HEADER: &str = "anthropic-workspace-id";

impl AwsService for Aws {
    const SERVICE: &'static Service = &Service {
        title: "Claude Platform on AWS",
        name: "aws",
        product: "AnthropicAws",
        signing_name: "aws-external-anthropic",
        key_variables: &["ANTHROPIC_AWS_API_KEY"],
        base_url_variable: "ANTHROPIC_AWS_BASE_URL",
        base_url: |region| format!("https://aws-external-anthropic.{region}.api.aws"),
        routes: &ROUTES,
        unsupported_hint: "it is available on the Claude API",
    };

    fn wrap(client: crate::Client) -> Client {
        Client(client)
    }

    fn read_env(builder: ClientBuilder) -> ClientBuilder {
        match env_var("ANTHROPIC_AWS_WORKSPACE_ID") {
            Some(workspace_id) => builder.default_header(WORKSPACE_HEADER, workspace_id),
            None => builder,
        }
    }

    fn host(platform: &AwsPlatform<Self>, context: &BuildContext<'_>) -> Result<Host, ConfigError> {
        let host = platform.resolve_with(context, platform.service.clone())?;
        match &platform.service.workspace_id {
            Some(id) if id.is_empty() => Err(blank("workspace_id")),
            Some(id) => Ok(host.header(WORKSPACE_HEADER, id)),
            None if context.without_auth || workspace_header(context.headers).is_some() => Ok(host),
            None => Err(ConfigError::missing_setting(
                "no workspace ID was found; call `workspace_id` on the builder, or set ANTHROPIC_AWS_WORKSPACE_ID and use `from_env`",
            )),
        }
    }
}

type Header = (String, Option<String>);

/// Returns the default header for the workspace, if it was set or removed.
pub(super) fn workspace_header(headers: &[Header]) -> Option<&Header> {
    let mut headers = headers.iter();
    headers.find(|(name, _)| name.eq_ignore_ascii_case(WORKSPACE_HEADER))
}

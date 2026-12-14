// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::{BedrockMantle, Client};
use crate::{
    CallError, ConfigError,
    host::{BuildContext, Host, Request},
    hosts::bedrock_mantle::ROUTES,
    platforms::{
        GenAiProvider,
        aws_auth::{AwsPlatform, AwsService, Service},
        settings::MessageEndpoint,
    },
};

impl AwsService for BedrockMantle {
    const SERVICE: &'static Service = &Service {
        title: "Bedrock Mantle",
        name: "bedrock",
        product: "AnthropicBedrockMantle",
        signing_name: "bedrock-mantle",
        key_variables: &["AWS_BEARER_TOKEN_BEDROCK", "ANTHROPIC_AWS_API_KEY"],
        base_url_variable: "ANTHROPIC_BEDROCK_MANTLE_BASE_URL",
        base_url: |region| format!("https://bedrock-mantle.{region}.api.aws/anthropic"),
        routes: &ROUTES,
        unsupported_hint: "it is available on the Claude API and Claude Platform on AWS",
    };

    /// Moves the user profile ID from its header into the body, where this API expects it.
    async fn rewrite(request: &mut Request) -> Result<(), CallError> {
        const HEADER: &str = "anthropic-user-profile-id";

        if MessageEndpoint::of(request).is_some() && request.headers().contains_key(HEADER) {
            request.bytes().await?;
            if let Some(mut body) = request.json()
                && let Some(profile) = request.take_header(HEADER)
            {
                body.set_default("user_profile_id", profile);
                request.set_json(&body);
            }
        }
        Ok(())
    }

    fn wrap(client: crate::Client) -> Client {
        Client(client)
    }

    fn host(platform: &AwsPlatform<Self>, context: &BuildContext<'_>) -> Result<Host, ConfigError> {
        let host = platform.resolve_with(context, Self)?;
        Ok(host.extension(GenAiProvider("aws.bedrock")))
    }
}

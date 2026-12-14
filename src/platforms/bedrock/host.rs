// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Translates requests and responses between the Claude API and the `InvokeModel` API.

use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};

use super::{Bedrock, Client, event_stream};
use crate::{
    ConfigError,
    error::{CallError, Detail, RequestError},
    host::{BuildContext, Host, JsonObject, Request},
    hosts::bedrock::ROUTES,
    platforms::{
        GenAiProvider,
        aws_auth::{AwsPlatform, AwsService, Service},
        settings::MessageEndpoint,
    },
    streaming::MaxEventSize,
    transport::{Body, BoxError},
};

impl AwsService for Bedrock {
    const SERVICE: &'static Service = &Service {
        title: "Amazon Bedrock",
        name: "bedrock",
        product: "AnthropicBedrock",
        signing_name: "bedrock",
        key_variables: &["AWS_BEARER_TOKEN_BEDROCK"],
        base_url_variable: "ANTHROPIC_BEDROCK_BASE_URL",
        base_url: |region| format!("https://bedrock-runtime.{region}.amazonaws.com"),
        routes: &ROUTES,
        unsupported_hint: "it is available on the Claude API and Claude Platform on AWS",
    };

    async fn rewrite(request: &mut Request) -> Result<(), CallError> {
        let endpoint = MessageEndpoint::of(request);
        if endpoint.is_some() {
            request.bytes().await?;
        }
        let version = request.take_header("anthropic-version");
        let Some(mut body) = request.json() else {
            return if endpoint.is_some() {
                let problem =
                    "the body of a message request for Amazon Bedrock must be a JSON object";
                let detail = Detail::new(problem);
                Err(RequestError::InvalidBody { detail }.into())
            } else {
                Ok(())
            };
        };
        if let Some(version) = version {
            body.set_default("anthropic_version", version);
        }
        add_betas(
            &mut body,
            &request.take_header("anthropic-beta").unwrap_or_default(),
        );
        let Some(endpoint) = endpoint else {
            request.set_json(&body);
            return Ok(());
        };
        let model = body.take::<String>("model").unwrap_or_default();
        let model = crate::dispatch::path_segment("model", &model)?;
        let stream = body.take("stream") == Some(true);
        let profile = request.take_header("anthropic-user-profile-id");
        let (action, body) = match endpoint {
            // A token count is sent without the user profile ID.
            MessageEndpoint::CountTokens => {
                request.extensions_mut().insert(CountTokens);
                ("count-tokens", count_tokens_input(body))
            }
            MessageEndpoint::Create => {
                if let Some(profile) = profile {
                    body.set_default("user_profile_id", profile);
                }
                let action = if stream {
                    "invoke-with-response-stream"
                } else {
                    "invoke"
                };
                (action, body)
            }
        };
        request.set_route(&format!("/model/{model}/{action}"));
        request.remove_query("beta");
        request.set_json(&body);
        Ok(())
    }

    fn wrap(client: crate::Client) -> Client {
        Client(client)
    }

    fn host(platform: &AwsPlatform<Self>, context: &BuildContext<'_>) -> Result<Host, ConfigError> {
        let host = platform.resolve_with(context, Self)?;
        Ok(host.extension(GenAiProvider("aws.bedrock")))
    }

    fn read(
        extensions: &http::Extensions,
        mut response: http::Response<Body>,
    ) -> http::Response<Body> {
        if !response.status().is_success() {
            return response;
        }
        if event_stream::is_event_stream(&response) {
            let secrets = extensions.get().cloned().unwrap_or_default();
            event_stream::into_sse(response, MaxEventSize::of(extensions), secrets)
        } else if extensions.get::<CountTokens>().is_some() {
            response.headers_mut().remove(http::header::CONTENT_LENGTH);
            response.map(|body| Body::from_stream(futures_util::stream::once(token_count(body))))
        } else {
            response
        }
    }
}

/// Marks a request whose response is a token count.
#[derive(Clone)]
struct CountTokens;

fn add_betas(body: &mut JsonObject, header: &str) {
    let mut betas: Vec<String> = body.get("anthropic_beta").unwrap_or_default();
    let known = betas.len();
    for beta in header.split(',').map(str::trim) {
        if !beta.is_empty() && !betas.iter().any(|known| known == beta) {
            betas.push(beta.to_owned());
        }
    }
    if betas.len() > known {
        body.set("anthropic_beta", betas);
    }
}

/// Builds the body of a token count request, which wraps an `InvokeModel` body. Token count params
/// have no `max_tokens`, so this adds one that is greater than `thinking.budget_tokens`, as the
/// wrapped body requires.
fn count_tokens_input(mut body: JsonObject) -> JsonObject {
    let budget = body
        .get::<Value>("thinking")
        .and_then(|thinking| thinking["budget_tokens"].as_u64());
    body.set_default(
        "max_tokens",
        budget.map_or(1024, |budget| budget.saturating_add(1)),
    );
    let mut input = JsonObject::default();
    input.set(
        "input",
        json!({ "invokeModel": { "body": STANDARD.encode(body.to_vec()) } }),
    );
    input
}

async fn token_count(body: Body) -> Result<bytes::Bytes, BoxError> {
    let body = body.collect_up_to(1 << 20).await?;
    let body = body.ok_or_else(|| CallError::other("the token count is larger than 1 MiB"))?;
    let Some(mut count) = JsonObject::parse(&body) else {
        return Ok(body);
    };
    if let Some(tokens) = count.take::<Value>("inputTokens") {
        count.set("input_tokens", tokens);
    }
    Ok(count.to_vec().into())
}

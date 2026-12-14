// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Amazon Bedrock, through its Messages API.

use anthropic::{
    CallError, Client, ConfigError,
    error::RequestError,
    platforms::bedrock_mantle::{self, Auth},
    transport::Body,
    types::{
        messages::{MessageCountTokensParams, MessageParam},
        organization::users::UserListParams,
    },
};
use aws_credential_types::provider::SharedCredentialsProvider;
use aws_types::{SdkConfig, region::Region};
use serde_json::{Value, json};

use crate::common::{aws::*, child::in_env, platforms::*};

pub fn mantle() -> bedrock_mantle::ClientBuilder {
    bedrock_mantle::ClientBuilder::from_env()
        .region("us-west-2")
        .auth(test_key())
}

#[tokio::test]
async fn a_message_is_the_request_of_the_claude_api() {
    let url = "https://bedrock-mantle.us-west-2.api.aws/anthropic/v1/messages";
    assert_host(
        any(mantle()),
        url,
        "bedrock-mantle",
        "AnthropicBedrockMantle",
    )
    .await;

    let first_party = sent(Client::builder().api_key("key"), hello(MODEL)).await;
    assert_eq!(sent(mantle(), hello(MODEL)).await.body, first_party.body);
}

#[tokio::test]
async fn the_user_profile_of_a_message_request_moves_to_the_body() {
    const HEADER: &str = "anthropic-user-profile-id";
    for value in ["uprof_1", "uprof_1,uprof_2", ""] {
        let (client, mock) = build(mantle().default_header(HEADER, "uprof_default"));
        mock.push_json(200, MESSAGE)
            .push_json(200, r#"{"input_tokens":1}"#);
        client
            .messages()
            .create(hello(MODEL).user_profile_id(value))
            .await
            .unwrap();
        let count = MessageCountTokensParams::builder()
            .model(MODEL)
            .messages([MessageParam::user("Hello")])
            .user_profile_id(value)
            .build();
        client.messages().count_tokens(count).await.unwrap();
        for request in mock.requests() {
            assert_eq!(request.json()["user_profile_id"], value);
            assert_eq!(request.header(HEADER), None);
            verify(&request, SECRET_KEY);
        }
    }

    let (client, mock) = build(mantle().default_header(HEADER, "uprof_default"));
    mock.push_json(200, MESSAGE);
    let params = hello(MODEL).extra_field("user_profile_id", json!("uprof_body"));
    client.messages().create(params).await.unwrap();
    assert_eq!(mock.last_request().json()["user_profile_id"], "uprof_body");
    assert_eq!(mock.last_request().header(HEADER), None);

    mock.push_json(200, "{}");
    let body = json!({ "requests": [] });
    let batch = client.post("/v1/messages/batches").json_body(&body);
    let _: Value = batch.await.unwrap();
    assert_eq!(mock.last_request().header(HEADER), Some("uprof_default"));
    assert_eq!(mock.last_request().json(), body);
    verify(&mock.last_request(), SECRET_KEY);

    mock.push_json(200, "{}");
    let _: Value = client
        .post("/v1/messages")
        .body("application/octet-stream", &b"[1]"[..])
        .await
        .unwrap();
    assert_eq!(mock.last_request().header(HEADER), Some("uprof_default"));
    assert_eq!(&mock.last_request().body[..], b"[1]");

    mock.push_json(200, "{}");
    let chunks = [r#"{"model""#, r#":"m"}"#].map(std::io::Result::Ok);
    let body = Body::from_stream(futures_util::stream::iter(chunks));
    let call = client.post::<Value>("/v1/messages");
    call.body("application/json", body).await.unwrap();
    let body = json!({ "model": "m", "user_profile_id": "uprof_default" });
    assert_eq!(mock.last_request().json(), body);
    assert_eq!(mock.last_request().header(HEADER), None);
}

#[tokio::test]
async fn a_method_that_the_platform_lacks_is_refused() {
    let (client, mock) = build(mantle());
    let error = client.models().retrieve("model").await.unwrap_err();
    assert!(
        matches!(error, CallError::Request(RequestError::Unsupported { .. })),
        "{error:?}"
    );
    assert_says(
        &error,
        &["Bedrock Mantle", "Claude API and Claude Platform on AWS"],
    );
    let users = client.organization().users().list(UserListParams::new());
    let said = users.await.map(drop).unwrap_err().to_string();
    assert!(
        said.ends_with("; it is available on the Claude API"),
        "{said}"
    );
    assert!(mock.requests().is_empty());
}

#[test]
fn a_config_that_asks_for_fips_is_refused() {
    let config = SdkConfig::builder().use_fips(true).build();
    let error = build_error(mantle().sdk_config(&config));
    assert!(
        matches!(error, ConfigError::MissingSetting { .. }),
        "{error:?}"
    );
    assert_says(&error, &["FIPS"]);
}

#[cfg(feature = "reqwest")]
#[test]
fn new_takes_the_region_and_credentials_of_a_config() {
    let config = SdkConfig::builder()
        .region(Region::new("eu-west-1"))
        .credentials_provider(SharedCredentialsProvider::new(test_key()));
    let client = bedrock_mantle::Client::new(&config.build()).unwrap();
    assert_eq!(client.region(), Some("eu-west-1"));
    let copy = client.to_builder().region("eu-north-1").build().unwrap();
    assert_eq!(copy.region(), Some("eu-north-1"));
}

#[test]
fn from_env_signs_with_aws_credentials_if_there_is_no_api_key() {
    let variables = [
        ("AWS_REGION", "env-region"),
        ("AWS_ACCESS_KEY_ID", ACCESS_KEY),
        ("AWS_SECRET_ACCESS_KEY", SECRET_KEY),
        ("AWS_EC2_METADATA_DISABLED", "true"),
    ];
    in_env(&variables, async || {
        let request = sent(bedrock_mantle::ClientBuilder::from_env(), hello(MODEL)).await;
        let signed = verify(&request, SECRET_KEY);
        assert_eq!(
            (&*signed.access_key, &*signed.region, &*signed.service),
            (ACCESS_KEY, "env-region", "bedrock-mantle")
        );
    });
}

#[test]
fn the_key_for_bedrock_outranks_the_one_for_aws() {
    let region = ("AWS_REGION", "env-region");
    let aws = ("ANTHROPIC_AWS_API_KEY", "aws-key");
    let bedrock = ("AWS_BEARER_TOKEN_BEDROCK", "bedrock-key");
    for (variables, expected) in [
        (&[region, aws][..], "Bearer aws-key"),
        (&[region, aws, bedrock], "Bearer bedrock-key"),
    ] {
        in_env(variables, async || {
            let request = sent(bedrock_mantle::ClientBuilder::from_env(), hello(MODEL)).await;
            assert_eq!(
                request.uri.host(),
                Some("bedrock-mantle.env-region.api.aws")
            );
            assert_eq!(request.header("authorization"), Some(expected));
        });
    }
}

#[test]
fn the_base_url_has_a_variable_of_its_own() {
    let base_url = ("ANTHROPIC_BEDROCK_MANTLE_BASE_URL", "https://env.test");
    in_env(&[base_url], async || {
        let builder = bedrock_mantle::ClientBuilder::from_env().auth(Auth::None);
        assert_eq!(build(builder).0.base_url(), "https://env.test");
    });
}

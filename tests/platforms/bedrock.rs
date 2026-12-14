// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Amazon Bedrock: its requests and responses.

use anthropic::{
    CallError, Client, ConfigError, Error,
    error::RequestError,
    middleware,
    platforms::bedrock::{self, Auth},
    transport::{Body, http},
    types::{
        messages::{MessageCountTokensParams, MessageParam},
        user_profiles::action_urls::{ActionUrlCreateParams, UserProfileAction},
    },
};
use aws_credential_types::provider::SharedCredentialsProvider;
use aws_types::{SdkConfig, region::Region};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};

use crate::common::{aws::*, child::in_env, platforms::*};

pub fn bedrock() -> bedrock::ClientBuilder {
    bedrock::ClientBuilder::from_env()
        .region("us-east-1")
        .auth(test_key())
}

fn config() -> SdkConfig {
    SdkConfig::builder()
        .region(Region::new("eu-west-1"))
        .credentials_provider(SharedCredentialsProvider::new(test_key()))
        .build()
}

fn to_count() -> MessageCountTokensParams {
    let params = MessageCountTokensParams::builder().model(MODEL);
    params.messages([MessageParam::user("Hello")]).build()
}

#[tokio::test]
async fn a_message_is_a_signed_invoke_model_request() {
    let request = sent(bedrock(), hello(MODEL)).await;
    assert_eq!(
        request.uri.to_string(),
        format!("https://bedrock-runtime.us-east-1.amazonaws.com/model/{MODEL}/invoke")
    );
    assert_eq!(
        request.json(),
        json!({
            "anthropic_version": Client::API_VERSION,
            "max_tokens": 1024,
            "messages": [{ "role": "user", "content": "Hello" }],
        })
    );
    assert_eq!(request.header("anthropic-version"), None);
    assert_eq!(request.header("x-api-key"), None);
    let user_agent = format!("AnthropicBedrock/Rust {}", anthropic::VERSION);
    assert_eq!(request.header("user-agent"), Some(&*user_agent));
    let signed = verify(&request, SECRET_KEY);
    assert_eq!(
        (&*signed.access_key, &*signed.region, &*signed.service),
        (ACCESS_KEY, "us-east-1", "bedrock")
    );
}

#[tokio::test]
async fn the_model_is_one_segment_of_the_path() {
    for (model, segment) in [
        (
            "arn:aws:bedrock:us-east-1:123456789012:inference-profile/us.anthropic.claude-v1:0",
            "arn:aws:bedrock:us-east-1:123456789012:inference-profile%2Fus.anthropic.claude-v1:0",
        ),
        ("a;b@c", "a;b@c"),
        ("a b?c#d", "a%20b%3Fc%23d"),
        ("%2e%2e", "%252e%252e"),
    ] {
        let (client, mock) = build(bedrock());
        mock.push_json(200, MESSAGE);
        client.messages().create(hello(model)).await.unwrap();
        let request = mock.last_request();
        assert_eq!(request.uri.path(), format!("/model/{segment}/invoke"));
        verify(&request, SECRET_KEY);
    }
}

#[tokio::test]
async fn a_model_that_would_change_the_path_is_refused() {
    for model in ["", ";x", ".", "..", ".;x", "..;x"] {
        let (client, mock) = build(bedrock());
        let error = client.messages().create(hello(model)).await.unwrap_err();
        let CallError::Request(refused) = error else {
            panic!("not refused: {error:?}");
        };
        assert!(
            matches!(refused, RequestError::InvalidPathParam { name, .. } if name == "model"),
            "{model}"
        );
        assert!(mock.requests().is_empty());
    }
}

#[tokio::test]
async fn the_query_and_the_values_in_the_body_stay_as_they_are() {
    let (client, mock) = build(bedrock().default_query("a b", "c&d/é"));
    mock.push_json(200, MESSAGE);
    let params = hello(MODEL)
        .extra_field("empty", json!({}))
        .extra_field("large", json!(u64::MAX));
    client.messages().create(params).await.unwrap();
    let request = mock.last_request();
    assert_eq!(
        request.query_pairs(),
        [("a b".to_owned(), "c&d/é".to_owned())]
    );
    assert_eq!(request.json()["empty"], json!({}));
    assert_eq!(request.json()["large"], json!(u64::MAX));
    verify(&request, SECRET_KEY);
}

#[tokio::test]
async fn betas_move_to_the_body() {
    let (client, mock) = build(bedrock());
    mock.push_json(200, MESSAGE);
    let params = beta_hello(MODEL).betas(["one", "two"]);
    client.beta().messages().create(params).await.unwrap();
    let request = mock.last_request();
    assert_eq!(request.uri.path(), format!("/model/{MODEL}/invoke"));
    assert_eq!(request.uri.query(), None);
    assert_eq!(request.json()["anthropic_beta"], json!(["one", "two"]));
    assert_eq!(request.header("anthropic-beta"), None);
    verify(&request, SECRET_KEY);

    let second = middleware::from_fn(|mut request: middleware::Request, next: middleware::Next| {
        let headers = request.headers_mut();
        headers.append("anthropic-beta", "two".parse().unwrap());
        next.run(request)
    });
    for builder in [
        bedrock().default_header("Anthropic-Beta", " one , two,,"),
        bedrock()
            .default_header("anthropic-beta", "one")
            .middleware(second),
    ] {
        let request = sent(builder, hello(MODEL)).await;
        assert_eq!(request.json()["anthropic_beta"], json!(["one", "two"]));
        assert_eq!(request.header("anthropic-beta"), None);
    }
}

#[tokio::test]
async fn version_and_betas_in_the_body_are_kept() {
    let (client, mock) = build(bedrock().default_header("anthropic-beta", "both,header"));
    mock.push_json(200, MESSAGE);
    let params = hello(MODEL)
        .extra_field("anthropic_version", json!("bedrock-2023-05-31"))
        .extra_field("anthropic_beta", json!(["body", "both"]));
    client.messages().create(params).await.unwrap();
    let body = mock.last_request().json();
    assert_eq!(body["anthropic_version"], "bedrock-2023-05-31");
    assert_eq!(body["anthropic_beta"], json!(["body", "both", "header"]));
}

#[tokio::test]
async fn the_version_header_moves_to_the_body() {
    let request = sent(
        bedrock().default_header("anthropic-version", "2099-01-01"),
        hello(MODEL),
    )
    .await;
    assert_eq!(request.json()["anthropic_version"], "2099-01-01");
    let request = sent(
        bedrock().remove_default_header("anthropic-version"),
        hello(MODEL),
    )
    .await;
    assert_eq!(request.json().get("anthropic_version"), None);
}

#[tokio::test]
async fn stream_false_is_removed_from_the_body() {
    let (client, mock) = build(bedrock());
    mock.push_json(200, MESSAGE);
    let params = hello(MODEL).extra_field("stream", json!(false));
    client.messages().create(params).await.unwrap();
    let request = mock.last_request();
    assert_eq!(request.uri.path(), format!("/model/{MODEL}/invoke"));
    assert_eq!(request.json().get("stream"), None);
}

#[tokio::test]
async fn a_user_profile_moves_to_the_body_and_a_workspace_stays_a_header() {
    let params = hello(MODEL)
        .user_profile_id("uprof_1")
        .workspace_id("wrkspc_1");
    let request = sent(bedrock(), params.clone()).await;
    assert_eq!(request.header("anthropic-user-profile-id"), None);
    assert_eq!(request.header("anthropic-workspace-id"), Some("wrkspc_1"));
    assert_eq!(request.json()["user_profile_id"], "uprof_1");
    verify(&request, SECRET_KEY);

    let request = sent(bedrock(), params.extra_field("user_profile_id", "body")).await;
    assert_eq!(request.header("anthropic-user-profile-id"), None);
    assert_eq!(request.json()["user_profile_id"], "body");
}

#[tokio::test]
async fn custom_requests_keep_their_path_and_are_signed() {
    let (client, mock) = build(bedrock());
    let png = b"\x89PNG\r\n\x1a\n\xff\xfe\x00";
    mock.push_json(200, "{}")
        .push_json(200, "{}")
        .push_json(200, "{}");

    let path = format!("/model/{MODEL}/invoke");
    let _: Value = client
        .post(path.to_owned())
        .body("application/octet-stream", png.to_vec())
        .await
        .unwrap();
    let request = mock.last_request();
    assert_eq!((request.uri.path(), &request.body[..]), (&*path, &png[..]));
    assert_eq!(request.header("anthropic-version"), None);
    verify(&request, SECRET_KEY);

    let body = json!({ "model": "m", "prompt": "p" });
    let _: Value = client.post("/v1/complete").json_body(&body).await.unwrap();
    let request = mock.last_request();
    assert_eq!(request.uri.path(), "/v1/complete");
    assert_eq!(
        request.json(),
        json!({ "model": "m", "prompt": "p", "anthropic_version": Client::API_VERSION })
    );

    let _: Value = client
        .get("/async-invoke")
        .query("maxResults", "1")
        .await
        .unwrap();
    let request = mock.last_request();
    assert!(request.body.is_empty());
    assert_eq!(request.header("content-type"), None);
    verify(&request, SECRET_KEY);
}

#[tokio::test]
async fn a_message_whose_body_is_not_a_json_object_is_refused() {
    let (client, mock) = build(bedrock());
    for path in ["/v1/messages", "/v1/messages/count_tokens"] {
        for body in ["[1]", "not JSON"] {
            let call = client.post::<Value>(path);
            let error = call.body("application/json", body).await.unwrap_err();
            assert!(
                matches!(error, CallError::Request(RequestError::InvalidBody { .. })),
                "{path} {body}: {error:?}"
            );
        }
    }
    assert!(mock.requests().is_empty());
}

#[tokio::test]
async fn a_streamed_message_body_is_rewritten_too() {
    let (client, mock) = build(bedrock());
    mock.push_json(200, "{}");
    let chunks = [r#"{"model""#, r#":"m"}"#].map(std::io::Result::Ok);
    let body = Body::from_stream(futures_util::stream::iter(chunks));

    let call = client.post::<Value>("/v1/messages");
    call.body("application/json", body).await.unwrap();

    assert_eq!(mock.last_request().uri.path(), "/model/m/invoke");
}

#[tokio::test]
async fn tokens_are_counted_with_the_count_tokens_api() {
    let (client, mock) = build(bedrock());
    mock.push_json(200, r#"{"inputTokens":10}"#);
    let params = to_count().user_profile_id("uprof_1");
    let count = client.messages().count_tokens(params).await.unwrap();
    assert_eq!(count.input_tokens, 10);

    let request = mock.last_request();
    assert_eq!(request.header("anthropic-user-profile-id"), None);
    assert_eq!(request.uri.path(), format!("/model/{MODEL}/count-tokens"));
    let body = request.json();
    let invoke = body["input"]["invokeModel"]["body"].as_str().unwrap();
    let invoke = STANDARD.decode(invoke).unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&invoke).unwrap(),
        json!({
            "anthropic_version": Client::API_VERSION,
            "max_tokens": 1024,
            "messages": [{ "role": "user", "content": "Hello" }],
        })
    );
    verify(&request, SECRET_KEY);
}

#[tokio::test]
async fn a_token_count_allows_for_thinking_and_drops_the_beta_query() {
    let (client, mock) = mocked(bedrock());
    mock.push_json(200, r#"{"inputTokens":10}"#);
    let body = json!({ "model": MODEL, "thinking": { "type": "enabled", "budget_tokens": 4096 } });
    let call = client
        .post("/v1/messages/count_tokens?beta=true&kept=1&also=2")
        .json_body(&body);
    let _: Value = call.await.unwrap();
    let request = mock.last_request();
    assert_eq!(request.uri.query(), Some("kept=1&also=2"));
    let invoke = request.json()["input"]["invokeModel"]["body"]
        .as_str()
        .unwrap()
        .to_owned();
    let invoke = STANDARD.decode(invoke).unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&invoke).unwrap()["max_tokens"],
        4097
    );
}

#[tokio::test]
async fn a_token_count_above_1_mib_fails_without_a_retry() {
    let (client, mock) = build(bedrock());
    mock.push_json(200, " ".repeat((1 << 20) + 1));

    let error = client
        .messages()
        .count_tokens(to_count())
        .await
        .unwrap_err();

    assert_says(&error, &["1 MiB"]);
    assert!(!error.is_retryable());
    assert_eq!(mock.requests().len(), 1);
}

#[tokio::test]
async fn a_token_count_does_not_keep_the_content_length_of_the_bedrock_body() {
    let (client, mock) = build(bedrock());
    let upstream = r#"{"inputTokens":10}"#;
    let response = anthropic::transport::http::Response::builder()
        .status(200)
        .header("content-type", "application/json")
        .header("content-length", upstream.len())
        .body(upstream.to_owned())
        .unwrap();
    mock.push_response(response);

    let response = client
        .messages()
        .count_tokens(to_count())
        .with_response()
        .await
        .unwrap();

    assert_eq!(response.body().input_tokens, 10);
    assert_eq!(response.headers().get("content-length"), None);
}

#[tokio::test]
async fn an_error_names_aws_only_for_what_it_serves() {
    let (client, _) = build(bedrock());
    let action = ActionUrlCreateParams::builder()
        .user_profile_id("uprof_1")
        .action(UserProfileAction::enroll_end_user())
        .build();

    let action_url = client.user_profiles().action_urls().create(action);
    let action_url = action_url.await.map(drop).map_err(<Error>::from);
    let users = client
        .organization()
        .users()
        .list(anthropic::types::organization::users::UserListParams::new());
    let users = users.await.map(drop).map_err(<Error>::from);

    for error in [action_url, users] {
        let said = error.unwrap_err().to_string();
        assert!(
            said.ends_with("; it is available on the Claude API"),
            "{said}"
        );
    }
}

#[tokio::test]
async fn unknown_error_bodies_are_kept() {
    for body in [
        r#"{"type":"error","error":{"type":"invalid_request_error","message":"m"},"message":"other"}"#,
        "<html>Forbidden</html>",
        "",
    ] {
        let (client, mock) = build(bedrock());
        let response = http::Response::builder()
            .status(400)
            .header("x-amzn-errortype", "ValidationException")
            .header("content-type", "application/vnd.amazon.eventstream");
        mock.push_response(response.body(body).unwrap());
        let Error::Api(error) = create(&client).await.unwrap_err() else {
            panic!("an API error");
        };
        assert_eq!(error.raw_body(), body);
    }
}

#[tokio::test]
async fn a_method_that_the_platform_lacks_is_refused() {
    let (client, mock) = build(bedrock());
    let error = client.models().retrieve("model").await.unwrap_err();
    assert!(
        matches!(error, CallError::Request(RequestError::Unsupported { .. })),
        "{error:?}"
    );
    assert_says(
        &error,
        &["Amazon Bedrock", "Claude API and Claude Platform on AWS"],
    );
    assert!(mock.requests().is_empty());
}

#[test]
fn a_config_that_asks_for_fips_needs_a_base_url() {
    let fips = SdkConfig::builder().use_fips(true).build();
    let error = build_error(bedrock().sdk_config(&fips));
    assert!(
        matches!(error, ConfigError::MissingSetting { .. }),
        "{error:?}"
    );
    assert_says(&error, &["FIPS", "base_url"]);
}

#[cfg(feature = "reqwest")]
#[test]
fn new_takes_the_region_and_credentials_of_a_config() {
    let client = bedrock::Client::new(&config()).unwrap();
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
        let request = sent(bedrock::ClientBuilder::from_env(), hello(MODEL)).await;
        let signed = verify(&request, SECRET_KEY);
        assert_eq!(
            (&*signed.access_key, &*signed.region, &*signed.service),
            (ACCESS_KEY, "env-region", "bedrock")
        );
    });
}

#[test]
fn bedrock_has_variables_of_its_own() {
    let variables = [
        ("AWS_REGION", "env-region"),
        ("AWS_BEARER_TOKEN_BEDROCK", "bedrock-key"),
        ("ANTHROPIC_AWS_API_KEY", "aws-key"),
        ("ANTHROPIC_AWS_BASE_URL", "https://aws.test"),
    ];
    in_env(&variables, async || {
        let request = sent(bedrock::ClientBuilder::from_env(), hello(MODEL)).await;
        let host = request.uri.host();
        assert_eq!(host, Some("bedrock-runtime.env-region.amazonaws.com"));
        assert_eq!(request.header("authorization"), Some("Bearer bedrock-key"));
    });
    let base_url = ("ANTHROPIC_BEDROCK_BASE_URL", "https://env.test");
    in_env(&[base_url], async || {
        let builder = bedrock::ClientBuilder::from_env().auth(Auth::None);
        assert_eq!(build(builder).0.base_url(), "https://env.test");
    });
}

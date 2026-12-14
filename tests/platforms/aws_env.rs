// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What the AWS clients read from environment variables.

use anthropic::{
    RequestOptions,
    platforms::aws::{Auth, ClientBuilder},
};
use aws_credential_types::provider::SharedCredentialsProvider;
use aws_types::{SdkConfig, region::Region};

use crate::common::{aws::*, child::in_env, platforms::*};

#[test]
fn from_env_reads_the_variables_of_the_platform() {
    let mut variables = FIRST_PARTY.to_vec();
    variables.extend([
        ("AWS_REGION", " "),
        ("AWS_DEFAULT_REGION", "env-region"),
        ("ANTHROPIC_AWS_API_KEY", "env-key"),
        ("ANTHROPIC_AWS_WORKSPACE_ID", "wrkspc_env"),
    ]);
    in_env(&variables, async || {
        let request = sent(ClientBuilder::from_env(), hello(MODEL)).await;
        let host = request.uri.host();
        assert_eq!(host, Some("aws-external-anthropic.env-region.api.aws"));
        assert_eq!(request.header("authorization"), Some("Bearer env-key"));
        assert_eq!(request.header("anthropic-workspace-id"), Some("wrkspc_env"));
        assert_nothing_first_party(&request);

        let in_code = sent(keyed(), hello(MODEL)).await;
        assert!(in_code.uri.host().unwrap().contains(".us-west-2."));
        assert_eq!(in_code.header("authorization"), Some("Bearer cloud-key"));
        assert_eq!(
            in_code.header("anthropic-workspace-id"),
            Some("wrkspc_test")
        );

        let (found, _) = mocked(ClientBuilder::from_env());
        let anonymous = sent(found.to_builder().auth(Auth::None), hello(MODEL)).await;
        assert_eq!(anonymous.header("authorization"), None);
    });
}

#[test]
fn builder_reads_no_variables() {
    let variables = [
        ("AWS_REGION", "env-region"),
        ("ANTHROPIC_AWS_API_KEY", "env-key"),
        ("ANTHROPIC_AWS_WORKSPACE_ID", "wrkspc_env"),
        ("ANTHROPIC_AWS_BASE_URL", "https://env.test"),
    ];
    in_env(&variables, async || {
        let key = || Auth::ApiKey("key".into());
        let builder = ClientBuilder::new;
        for (builder, missing) in [
            (builder().auth(key()).workspace_id("w"), "region"),
            (builder().region("r").workspace_id("w"), "credentials"),
            (builder().region("r").auth(key()), "workspace"),
        ] {
            assert_says(&build_error(builder), &[missing]);
        }
    });
}

#[test]
fn a_base_url_in_the_environment_stands_in_for_the_region() {
    let variables = [
        ("ANTHROPIC_AWS_BASE_URL", "https://env.test/x"),
        ("ANTHROPIC_AWS_WORKSPACE_ID", "w"),
    ];
    in_env(&variables, async || {
        let builder = || ClientBuilder::from_env().auth(Auth::None);
        assert_eq!(build(builder()).0.base_url(), "https://env.test/x");

        let in_code = builder().base_url("https://code.test");
        assert_eq!(build(in_code).0.base_url(), "https://code.test");
    });
}

#[test]
fn credentials_set_in_code_outrank_the_environment() {
    let variables = [
        ("AWS_REGION", "env-region"),
        ("AWS_SESSION_TOKEN", "env-token"),
        ("ANTHROPIC_AWS_API_KEY", "env-key"),
        ("ANTHROPIC_AWS_WORKSPACE_ID", "w"),
        ("ANTHROPIC_CUSTOM_HEADERS", "x-api-key: custom"),
    ];
    in_env(&variables, async || {
        let config = SdkConfig::builder()
            .region(Region::new("config-region"))
            .credentials_provider(SharedCredentialsProvider::new(test_key()))
            .build();
        let (found, _) = mocked(ClientBuilder::from_env());
        for (builder, region) in [
            (ClientBuilder::from_env().auth(test_key()), "env-region"),
            (found.to_builder().auth(test_key()), "env-region"),
            (
                ClientBuilder::from_env().sdk_config(&config),
                "config-region",
            ),
            (found.to_builder().sdk_config(&config), "config-region"),
        ] {
            let request = sent(builder, hello(MODEL)).await;
            assert_eq!(verify(&request, SECRET_KEY).region, region);
            assert_eq!(request.header("x-amz-security-token"), None);
            assert_eq!(request.header("x-api-key"), None);
        }
    });
}

#[test]
fn a_workspace_in_a_default_header_outranks_the_environment() {
    let variables = [
        ("AWS_REGION", "r"),
        ("ANTHROPIC_AWS_API_KEY", "key"),
        ("ANTHROPIC_AWS_WORKSPACE_ID", "wrkspc_env"),
    ];
    in_env(&variables, async || {
        let (found, mock) = mocked(ClientBuilder::from_env());
        assert_eq!(found.workspace_id(), Some("wrkspc_env"));
        let header = "anthropic-workspace-id";
        let options = RequestOptions::new().header(header, "wrkspc_code");
        for (client, mock) in [
            mocked(ClientBuilder::from_env().default_header(header, "wrkspc_code")),
            mocked(found.to_builder().default_header(header, "wrkspc_code")),
            (found.with_options(options), mock),
        ] {
            assert_eq!(client.workspace_id(), Some("wrkspc_code"));
            mock.push_json(200, MESSAGE);
            client.messages().create(hello(MODEL)).await.unwrap();
            let copy = sent(client.to_builder(), hello(MODEL)).await;
            for request in [mock.last_request(), copy] {
                assert_eq!(request.header(header), Some("wrkspc_code"));
            }
        }
    });
}

#[test]
fn an_invalid_variable_is_named() {
    for (name, value) in [
        ("ANTHROPIC_AWS_BASE_URL", "gateway.test"),
        ("AWS_REGION", "us-east-1.test"),
    ] {
        in_env(&[(name, value)], async || {
            let builder = ClientBuilder::from_env().auth(Auth::None);
            assert_says(&build_error(builder), &[name]);
        });
    }
}

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! `parse` on the client of each platform.

use std::fmt::Debug;

use anthropic::{
    Call,
    transport::mock::MockHttpClient,
    types::{
        beta::messages::ParsedBetaMessage,
        messages::{JsonOutputFormat, Message, OutputConfig, ParsedMessage},
    },
};

use super::{bedrock::bedrock, bedrock_mantle::mantle, foundry, google_cloud, vertex};
use crate::common::{aws::keyed, platforms::*};

async fn assert_parses(
    mock: MockHttpClient,
    stable: Call<ParsedMessage<Vec<u8>>>,
    beta: Call<ParsedBetaMessage<Vec<u8>>>,
    created: impl IntoFuture<Output = Result<Message, impl Debug>>,
) {
    let reply = Message::mock("[1]");
    mock.push_message(&reply)
        .push_message(&reply)
        .push_message(&reply);

    assert_eq!(stable.await.unwrap().parsed_output.unwrap(), [1]);
    assert_eq!(beta.await.unwrap().parsed_output.unwrap(), [1]);
    created.await.unwrap();

    let requests = mock.requests();
    let [stable, beta, created] = &requests[..] else {
        panic!("{} requests", requests.len());
    };
    assert_eq!(stable.uri, created.uri);
    assert_eq!(stable.json(), created.json());
    assert_eq!(
        beta.json()["output_config"],
        created.json()["output_config"]
    );
    for request in [stable, beta] {
        let format = &request.json()["output_config"]["format"];
        assert_eq!(format["type"], "json_schema", "{}", request.uri);
    }
    let helper = "x-stainless-helper";
    assert_eq!(stable.header(helper), Some("messages.parse"));
    assert_eq!(beta.header(helper), Some("beta.messages.parse"));
}

#[tokio::test]
async fn every_platform_parses_structured_outputs() {
    let (params, beta_params) = (hello("model"), beta_hello("model"));
    let format = JsonOutputFormat::for_type::<Vec<u8>>();
    let with_format = hello("model").output_config(OutputConfig::new().format(format));

    let (client, mock) = mocked(keyed());
    let beta = client.beta().messages().parse(&beta_params);
    let created = client.messages().create(&with_format);
    assert_parses(mock, client.messages().parse(&params), beta, created).await;

    let (client, mock) = mocked(bedrock());
    let beta = client.beta().messages().parse(&beta_params);
    let created = client.messages().create(&with_format);
    assert_parses(mock, client.messages().parse(&params), beta, created).await;

    let (client, mock) = mocked(mantle());
    let beta = client.beta().messages().parse(&beta_params);
    let created = client.messages().create(&with_format);
    assert_parses(mock, client.messages().parse(&params), beta, created).await;

    let (client, mock) = mocked(google_cloud::builder());
    let beta = client.beta().messages().parse(&beta_params);
    let created = client.messages().create(&with_format);
    assert_parses(mock, client.messages().parse(&params), beta, created).await;

    let (client, mock) = mocked(vertex::builder());
    let beta = client.beta().messages().parse(&beta_params);
    let created = client.messages().create(&with_format);
    assert_parses(mock, client.messages().parse(&params), beta, created).await;

    let (client, mock) = mocked(foundry::builder());
    let beta = client.beta().messages().parse(&beta_params);
    let created = client.messages().create(&with_format);
    assert_parses(mock, client.messages().parse(&params), beta, created).await;
}

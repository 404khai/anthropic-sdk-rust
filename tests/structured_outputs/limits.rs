// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The ranges and lengths that `messages().parse()` checks.

use std::fmt::{Debug, Display};

use anthropic::transport::mock::MockHttpClient;
use schemars::JsonSchema;
use serde::de::DeserializeOwned;

use super::*;

#[derive(Debug, PartialEq, Deserialize, JsonSchema)]
struct Trip {
    #[schemars(range(min = 1, max = 30))]
    nights: Option<u32>,
    #[schemars(length(min = 2, max = 4))]
    name: Option<String>,
    #[schemars(range(max = 9_007_199_254_740_992_u64))]
    id: Option<u64>,
    #[schemars(extend("exclusiveMinimum" = 0, "exclusiveMaximum" = 1))]
    rating: Option<f64>,
    #[schemars(length(min = 1, max = 2))]
    stops: Option<Vec<Stop>>,
    start: Option<(String, Stop)>,
}

#[derive(Debug, PartialEq, Deserialize, JsonSchema)]
#[serde(tag = "kind")]
enum Stop {
    Park {
        #[schemars(range(max = 5))]
        hours: u32,
    },
    City {
        hours: u32,
        trip: Option<Box<Trip>>,
    },
}

#[derive(Debug, PartialEq, Deserialize, JsonSchema)]
#[serde(untagged)]
enum Count {
    Few(#[schemars(range(max = 5))] u32),
    Many(u32),
    Named {
        #[schemars(range(max = 5))]
        count: u32,
    },
}

#[derive(Debug, PartialEq, Deserialize, JsonSchema)]
#[serde(untagged)]
enum Wrapped {
    Named {
        #[serde(alias = "old")]
        new: u32,
    },
    Wrapped(Box<Wrapped>),
}

/// Parses the output with the stable and the beta method, which have to agree.
async fn parse<T>(output: impl Display) -> Result<T, String>
where
    T: DeserializeOwned + JsonSchema + Debug + PartialEq,
{
    let mock = MockHttpClient::new();
    let reply = reply("msg_1", "end_turn", [text_block(&output.to_string())]);
    mock.push_json(200, reply.clone()).push_json(200, reply);
    let stable = mock.client().messages().parse::<T>(params()).await.unwrap();
    let beta = mock.client().beta().messages();
    let beta = beta.parse::<T>(beta_params()).await.unwrap();

    assert!(stable.message.parse_output::<T>().is_ok());
    let output = stable.parsed_output.map_err(|error| error.to_string());
    assert_eq!(
        beta.parsed_output.map_err(|error| error.to_string()),
        output
    );
    output
}

#[tokio::test]
async fn an_output_that_breaks_a_limit_is_an_error() {
    let park = json!({ "kind": "Park", "hours": 6 });
    let trip = json!({ "kind": "City", "hours": 6, "trip": { "nights": 31 } });
    for (output, error) in [
        (
            json!({ "nights": 31 }),
            "`nights` must be at most 30, not 31",
        ),
        (json!({ "nights": 0 }), "`nights` must be at least 1, not 0"),
        (
            json!({ "name": "\u{1f375}" }),
            "`name` must have a length of at least 2, not 1",
        ),
        (
            json!({ "name": "Paris" }),
            "`name` must have a length of at most 4, not 5",
        ),
        // As an `f64`, this number is equal to its limit.
        (
            json!({ "id": 9_007_199_254_740_993_u64 }),
            "`id` must be at most 9007199254740992, not 9007199254740993",
        ),
        (
            json!({ "rating": 0.0 }),
            "`rating` must be more than 0, not 0.0",
        ),
        (
            json!({ "rating": 1.0 }),
            "`rating` must be less than 1, not 1.0",
        ),
        (
            json!({ "stops": [] }),
            "`stops` must have a length of at least 1, not 0",
        ),
        (
            json!({ "stops": [trip, trip, trip] }),
            "`stops` must have a length of at most 2, not 3",
        ),
        (
            json!({ "stops": [trip] }),
            "`stops[0].trip.nights` must be at most 30, not 31",
        ),
        (
            json!({ "start": ["noon", park] }),
            "`start[1].hours` must be at most 5, not 6",
        ),
    ] {
        assert_eq!(
            parse::<Trip>(&output).await,
            Err(format!("could not parse the structured output: {error}"))
        );
    }
}

#[tokio::test]
async fn an_output_within_the_limits_is_accepted() {
    let city = json!({ "kind": "City", "hours": 99, "trip": { "nights": 1 } });
    for output in [
        json!({}),
        json!({ "nights": null, "name": null, "stops": null }),
        json!({ "nights": 30, "rating": 0.5 }),
        json!({ "name": "\u{1f375}\u{1f375}\u{1f375}\u{1f375}" }),
        json!({ "id": 9_007_199_254_740_992_u64 }),
        json!({ "stops": [city], "start": ["noon", city] }),
        json!({ "nights": 1, "unknown": { "nights": 31 } }),
    ] {
        let trip = parse::<Trip>(&output).await;
        assert!(trip.is_ok(), "{output}: {trip:?}");
    }
}

#[tokio::test]
async fn an_enum_is_checked_only_if_one_variant_may_fit() {
    assert_eq!(parse(99).await, Ok(Count::Few(99)));
    let named = parse::<Count>(json!({ "count": 99 })).await;
    assert!(named.unwrap_err().ends_with("at most 5, not 99"));
}

#[tokio::test]
async fn a_type_that_wraps_itself_does_not_overflow_the_stack() {
    let output = parse(json!({ "old": 1 })).await;
    assert_eq!(output, Ok(Wrapped::Named { new: 1 }));
}

#[tokio::test]
async fn a_field_that_the_type_does_not_have_is_skipped() {
    let trip = parse::<Trip>(r#"{"nights": 30, "unknown": 1e999}"#).await;
    assert_eq!(trip.unwrap().nights, Some(30));
}

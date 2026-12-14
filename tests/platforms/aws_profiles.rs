// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The credentials that `aws-config` finds.

use anthropic::{
    ConfigError, Error,
    error::RequestError,
    platforms::aws::{self, Auth},
};

use crate::common::{aws::*, platforms::*};

#[test]
fn credentials_to_look_up_need_a_region() {
    let builder = aws::Client::builder().workspace_id("w").auth(Auth::Default);

    let error = build_error(builder.base_url("https://gateway.test"));

    assert!(
        matches!(error, ConfigError::MissingSetting { .. }),
        "{error:?}"
    );
    assert_says(&error, &["no AWS region was found to sign", "`Auth::None`"]);
}

#[tokio::test]
async fn an_unknown_profile_fails_the_request() {
    let (client, mock) = build(aws_platform().auth(Auth::Profile("no-such-profile".into())));

    let error = create(&client).await.unwrap_err();

    assert!(
        matches!(error, Error::Request(RequestError::Credentials(_))),
        "{error:?}"
    );
    assert_says(
        &error,
        &["could not get AWS credentials", "no-such-profile"],
    );
    assert!(!error.is_retryable());
    assert!(mock.requests().is_empty());
}

#[test]
fn a_missing_region_names_the_profile() {
    let profile = Auth::Profile("no-such-profile".into());
    let builder = aws::Client::builder().workspace_id("w").auth(profile);

    for builder in [builder.clone(), builder.base_url("https://gateway.test")] {
        assert_says(&build_error(builder), &["no AWS region", "no-such-profile"]);
    }
}

#[test]
fn a_blank_profile_fails_the_build() {
    for name in ["", " "] {
        let error = build_error(aws_platform().auth(Auth::Profile(name.into())));
        assert!(
            matches!(error, ConfigError::InvalidSetting { .. }),
            "{error:?}"
        );
        assert_says(&error, &["AWS profile", "blank"]);
    }
}

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Clients and profiles from the environment. Each case runs in a child process, whose
//! environment holds what the test sets.

use std::time::{Duration, SystemTime};

use anthropic::{
    Client, ClientBuilder,
    credentials::{
        WorkloadIdentity,
        profiles::{ConfigDir, ProfileConfig, UserOAuth},
    },
    error::ConfigError,
    transport::mock::{InstantSleep, MockHttpClient, RecordedRequest},
};
use serde_json::{Value, json};
use tracing::Level;

use crate::{
    common::{
        child::{Child, in_env},
        logs,
    },
    profiles::fixtures::*,
};

/// The active profile `default`, a login that has no base URL, and `staging`, which has one.
fn profiles() -> Files {
    let files = Files::new();
    let dir = files.dir();
    let login = json!({ "type": "user_oauth" });
    let default =
        json!({ "authentication": login, "workspace_id": "wrkspc_file", "organization_id": "org" });
    dir.save("default", &default).expect("saved");
    let staging = json!({ "authentication": login, "base_url": "https://staging.test" });
    dir.save("staging", &staging).expect("saved");
    for name in ["default", "staging"] {
        let stored = Tokens::new(format!("token-of-{name}"))
            .expires_at(SystemTime::now() + Duration::from_secs(3600));
        stored.save(dir.tokens_path(name)).expect("saved");
    }
    dir.set_active_profile("default").expect("chosen");
    files
}

/// A child that finds the profiles in `files`.
fn child_with(files: &Files) -> Child {
    Child::new()
        .env("ANTHROPIC_CONFIG_DIR", files.path())
        .env("HOME", files.path().join("home"))
}

fn bearer(request: &RecordedRequest) -> Option<&str> {
    request.header("authorization")?.strip_prefix("Bearer ")
}

#[test]
fn the_loaded_profile_config_is_the_named_one_with_its_gaps_filled() {
    let files = profiles();
    let child = || {
        child_with(&files)
            .env("ANTHROPIC_WORKSPACE_ID", "wrkspc_env")
            .env("ANTHROPIC_BASE_URL", "https://env.test")
    };
    let loaded = || {
        let config = ProfileConfig::from_env().expect("a profile");
        (config.base_url, config.workspace_id)
    };
    child().run(async || {
        let expected = ("https://env.test".to_owned(), "wrkspc_file".to_owned());
        assert_eq!(loaded(), (Some(expected.0), Some(expected.1)));
    });
    child().env("ANTHROPIC_PROFILE", "staging").run(async || {
        let expected = ("https://staging.test".to_owned(), "wrkspc_env".to_owned());
        assert_eq!(loaded(), (Some(expected.0), Some(expected.1)));
    });
}

#[test]
fn a_missing_profile_is_reported_with_what_selected_it() {
    let files = profiles();
    files.dir().set_active_profile("gone").expect("chosen");
    let named = child_with(&files).env("ANTHROPIC_PROFILE", "missing");
    for (child, hint) in [
        (child_with(&files), "this is the active profile"),
        (named, "ANTHROPIC_PROFILE selects this profile"),
    ] {
        child.run(async || {
            let error = ProfileConfig::from_env().expect_err("no profile");
            assert!(error.to_string().ends_with(hint), "{error}");
        });
    }
}

#[test]
fn a_profile_in_code_wins_over_the_environment() {
    let files = profiles();
    let child = child_with(&files)
        .env("ANTHROPIC_API_KEY", "env-key")
        .env("ANTHROPIC_PROFILE", "staging");
    child.run(async || {
        let missing = ClientBuilder::from_env().profile("missing");
        let error = missing
            .http_client(MockHttpClient::new())
            .async_sleep(InstantSleep::new())
            .build()
            .expect_err("no such profile");
        assert!(
            matches!(error, ConfigError::Credentials { .. }),
            "{error:?}"
        );
        assert!(error.to_string().contains("missing.json"), "{error}");

        let request = sent(ClientBuilder::from_env().profile("default")).await;
        assert_eq!(bearer(&request), Some("token-of-default"));
    });
}

#[test]
fn a_base_url_in_code_wins_over_the_environment() {
    let files = profiles();
    let child = child_with(&files).env("ANTHROPIC_BASE_URL", "https://env.test");
    child.run(async || {
        let env = ClientBuilder::from_env;
        let login = || ProfileConfig::new(UserOAuth::new("/login.json"));
        let own = || login().base_url("https://own.test");
        let code = "https://code.test";
        let copy = build(env(), &MockHttpClient::new()).to_builder();
        for (builder, host) in [
            (env().profile_config(own()), "https://own.test"),
            (copy.profile_config(own()), "https://own.test"),
            (env().base_url(code).profile_config(own()), code),
            (env().profile_config(own()).base_url(code), code),
            (env().profile_config(login()), "https://env.test"),
            (env().profile("staging"), "https://env.test"),
        ] {
            assert_eq!(build(builder, &MockHttpClient::new()).base_url(), host);
        }
    });
}

#[test]
fn an_invalid_base_url_in_the_variable_names_it() {
    let files = profiles();
    let child = child_with(&files).env("ANTHROPIC_BASE_URL", "nonsense");
    child.run(async || {
        let profile = || Client::builder().profile("default");
        let error = profile()
            .http_client(MockHttpClient::new())
            .async_sleep(InstantSleep::new())
            .build()
            .expect_err("no URL");
        assert!(matches!(error, ConfigError::InvalidUrl { .. }), "{error:?}");
        assert!(error.to_string().contains("ANTHROPIC_BASE_URL"), "{error}");
        let in_code = profile().base_url("https://code.test");
        build(in_code, &MockHttpClient::new());
    });
}

#[test]
fn a_stored_login_is_sent_with_its_workspace() {
    child_with(&profiles()).run(async || {
        let request = sent(ClientBuilder::from_env()).await;
        assert_eq!(bearer(&request), Some("token-of-default"));
        assert_eq!(request.header("x-api-key"), None);
        let workspace = request.header("anthropic-workspace-id");
        assert_eq!(workspace, Some("wrkspc_file"));
        assert_eq!(request.header("anthropic-organization-id"), None);
        assert_eq!(request.uri.host(), Some("api.anthropic.com"));
    });
}

#[cfg(unix)]
#[test]
fn a_profile_in_the_working_directory_is_not_loaded() {
    let planted = Files::new();
    for dir in ["anthropic", ".config/anthropic"] {
        let dir = ConfigDir::new(planted.path().join(dir));
        let login = json!({ "authentication": { "type": "user_oauth" } });
        dir.save("default", &login).expect("saved");
        let stored = Tokens::new("planted");
        stored.save(dir.tokens_path("default")).expect("saved");
    }
    let relative = [
        ("XDG_CONFIG_HOME", "."),
        ("HOME", "."),
        ("ANTHROPIC_CONFIG_DIR", "anthropic"),
    ];
    for (variable, value) in relative {
        Child::new().env(variable, value).run(async || {
            std::env::set_current_dir(planted.path()).expect("a directory");
            let mock = MockHttpClient::new();
            let client = build(ClientBuilder::from_env(), &mock);
            ask(&client).await.expect_err("no credential");
            assert!(mock.requests().is_empty());
        });
    }
    let absolute = Child::new().env("XDG_CONFIG_HOME", planted.path());
    absolute.run(async || {
        let request = sent(ClientBuilder::from_env()).await;
        assert_eq!(bearer(&request), Some("planted"));
    });
}

#[test]
fn the_identity_token_variable_is_read_at_each_exchange() {
    let variables = [
        ("ANTHROPIC_FEDERATION_RULE_ID", "fdrl_1"),
        ("ANTHROPIC_ORGANIZATION_ID", "org"),
        ("ANTHROPIC_IDENTITY_TOKEN", "first"),
    ];
    in_env(&variables, async || {
        let mock = MockHttpClient::new();
        let workload = WorkloadIdentity::from_env().expect("a workload identity");
        let client = build(Client::builder().credentials(workload), &mock);
        for identity in ["first", "second"] {
            // SAFETY: no other thread of this child reads or writes the environment.
            unsafe { std::env::set_var("ANTHROPIC_IDENTITY_TOKEN", identity) };
            mock.push_json(200, r#"{"access_token":"brief","expires_in":0}"#);
            mock.push_json(200, "{}");
            ask(&client).await.expect("an answer");
            let requests = mock.requests();
            let exchange: Value = requests[requests.len() - 2].json();
            assert_eq!(exchange["assertion"], identity);
        }
    });
}

#[test]
fn a_default_header_that_holds_the_credential_stops_the_search_for_one() {
    let files = Files::new();
    let child = child_with(&files).env("ANTHROPIC_PROFILE", "missing");
    child.run(async || {
        let env = ClientBuilder::from_env;
        for (row, (builder, looks_up)) in [
            (env(), true),
            (env().default_header("x-team", "a"), true),
            (env().default_header("X-Api-Key", "fake-key"), false),
            (env().default_header("x-api-key", " "), true),
            (env().remove_default_header("x-api-key"), true),
            (env().default_header("Authorization", " "), false),
            (env().remove_default_header("authorization"), false),
        ]
        .into_iter()
        .enumerate()
        {
            let builder = builder.http_client(MockHttpClient::new());
            let failure = builder.async_sleep(InstantSleep::new()).build().err();
            let failure = failure.map(|error| matches!(error, ConfigError::Credentials { .. }));
            assert_eq!(failure, looks_up.then_some(true), "row {row}");
        }
    });
}

#[test]
fn a_key_that_hides_a_profile_is_warned_of_once() {
    let files = profiles();
    let child = |dir: &std::path::Path| {
        Child::new()
            .env("HOME", files.path().join("home"))
            .env("APPDATA", files.path().join("home"))
            .env("ANTHROPIC_CONFIG_DIR", dir)
            .env("ANTHROPIC_API_KEY", "env-key")
    };
    let warnings = || {
        logs::record();
        for _ in 0..2 {
            build(ClientBuilder::from_env(), &MockHttpClient::new());
        }
        logs::at(Level::WARN)
    };
    child(files.path()).run(async || {
        let warnings = warnings();
        let [warning] = &warnings[..] else {
            panic!("not one warning: {warnings:?}");
        };
        assert!(warning.contains("takes precedence over the profile"));
        assert!(warning.contains("ANTHROPIC_API_KEY"), "{warning}");
        assert!(!warning.contains("env-key"), "{warning}");
    });
    child("".as_ref()).run(async || assert!(warnings().is_empty()));
}

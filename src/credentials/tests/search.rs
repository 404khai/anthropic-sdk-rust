// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The search of `ClientBuilder::from_env` for a profile or a workload identity.

use super::*;
use crate::{
    ConfigError,
    credentials::{AccessToken, Lookup, ambient},
};

const FEDERATION: [(&str, &str); 3] = [
    ("ANTHROPIC_FEDERATION_RULE_ID", RULE),
    ("ANTHROPIC_ORGANIZATION_ID", ORGANIZATION),
    ("ANTHROPIC_IDENTITY_TOKEN", "identity"),
];

/// A builder that looks for credentials in `env`, as that of `ClientBuilder::from_env` does.
fn from_env(env: &Env) -> ClientBuilder {
    let env = env.clone();
    let mut builder = Client::builder();
    builder.tokens.lookup_from_env = Some(Lookup {
        setter: "from_env",
        find: Arc::new(move |base_url| ambient::find(&env, base_url)),
    });
    builder
}

/// The active login `default` with the token `stored`, and `other` with `of-other`.
fn two_logins() -> Store {
    let store = Store::new();
    store.login(3600);
    let config = json!({ "authentication": { "type": "user_oauth" } });
    store.write("configs/other.json", config);
    let credentials = json!({ "access_token": "of-other" });
    store.write("credentials/other.json", credentials);
    store
}

#[tokio::test]
async fn the_active_profile_is_used_unless_a_workload_is_complete() {
    for variables in [
        &FEDERATION[..2],
        &FEDERATION[2..],
        &[("ANTHROPIC_IDENTITY_TOKEN_FILE", "/token"), FEDERATION[2]],
        &[("ANTHROPIC_PROFILE", " ")],
        &[],
    ] {
        let store = two_logins();
        let mock = MockHttpClient::new();
        answer(&mock);
        let client = build(from_env(&store.env(variables)), &mock);
        ask(&client).await.expect("an answer");
        let token = last_token(&mock);
        assert_eq!(token.as_deref(), Some("stored"), "{variables:?}");
    }
}

#[tokio::test]
async fn the_active_profile_is_the_chosen_one_or_the_default() {
    for (chosen, token) in [("other\n", "of-other"), (" \n", "stored"), ("", "stored")] {
        let store = two_logins();
        store.write("active_config", chosen);
        let mock = MockHttpClient::new();
        answer(&mock);
        ask(&build(from_env(&store.env(&[])), &mock))
            .await
            .expect("an answer");
        assert_eq!(last_token(&mock).as_deref(), Some(token), "{chosen:?}");
    }
}

#[tokio::test]
async fn a_workload_in_variables_wins_over_the_active_profile() {
    let store = two_logins();
    let token_file = store.write("identity", "of the file").display().to_string();
    let mut variables = FEDERATION.to_vec();
    variables.push(("ANTHROPIC_IDENTITY_TOKEN_FILE", &token_file));
    let mock = MockHttpClient::new();
    issue(&mock, "issued");
    answer(&mock);
    let client = build(from_env(&store.env(&variables)), &mock);
    ask(&client).await.expect("an answer");
    assert_eq!(last_token(&mock).as_deref(), Some("issued"));
    assert_eq!(mock.requests()[0].json()["assertion"], "of the file");
}

#[tokio::test]
async fn a_named_profile_wins_over_a_workload_in_variables() {
    let store = two_logins();
    let mut variables = FEDERATION.to_vec();
    variables.push(("ANTHROPIC_PROFILE", "other"));
    let mock = MockHttpClient::new();
    answer(&mock);
    let client = build(from_env(&store.env(&variables)), &mock);
    ask(&client).await.expect("an answer");
    assert_eq!(last_token(&mock).as_deref(), Some("of-other"));
}

#[tokio::test]
async fn without_credentials_a_request_lists_the_ways_to_set_them() {
    let store = Store::new();
    let mock = MockHttpClient::new();
    for env in [store.env(&[]), Env::of(&[])] {
        let client = build(from_env(&env), &mock);
        let error = ask(&client).await.expect_err("no credential");
        assert!(
            matches!(
                &error,
                CallError::Request(RequestError::MissingCredentials { .. })
            ),
            "{error:?}"
        );
        for advice in [
            "ANTHROPIC_API_KEY",
            "ClientBuilder::api_key",
            "`ant auth login`",
        ] {
            assert!(error.to_string().contains(advice), "{error}");
        }
    }
}

#[tokio::test]
async fn an_incomplete_workload_names_the_missing_variables() {
    let store = Store::new();
    let token = "ANTHROPIC_IDENTITY_TOKEN_FILE (or ANTHROPIC_IDENTITY_TOKEN)";
    let [rule, organization, identity] = FEDERATION;
    for (variable, missing) in [
        (rule, ["ANTHROPIC_ORGANIZATION_ID", token]),
        (organization, ["ANTHROPIC_FEDERATION_RULE_ID", token]),
        (
            identity,
            ["ANTHROPIC_FEDERATION_RULE_ID", "ANTHROPIC_ORGANIZATION_ID"],
        ),
    ] {
        let client = build(from_env(&store.env(&[variable])), &MockHttpClient::new());
        let error = ask(&client).await.expect_err("incomplete");
        let cause = sign_in_error(&error).to_string();
        let advice = format!("set {}", missing.join(", "));
        assert!(cause.contains(&advice), "{cause}");
    }
}

#[test]
fn a_missing_named_profile_fails_the_build() {
    let store = Store::new();
    store.login(3600);
    let error = from_env(&store.env(&[("ANTHROPIC_PROFILE", "staging")]))
        .http_client(MockHttpClient::new())
        .async_sleep(InstantSleep::new())
        .build()
        .expect_err("no such profile");
    assert!(
        matches!(error, ConfigError::Credentials { .. }),
        "{error:?}"
    );
    let shown = error.to_string();
    assert!(<crate::Error>::from(error).is::<SignInError>(), "{shown}");
    let path = store.path("configs/staging.json").display().to_string();
    for part in [
        "there is no profile \"staging\": could not read ",
        &path,
        "; ANTHROPIC_PROFILE selects this profile; to use other credentials, change or unset it",
    ] {
        assert!(shown.contains(part), "{shown}");
    }
}

#[tokio::test]
async fn a_workload_in_variables_is_exchanged_with_its_ids() {
    for (workspace, sent) in [("wrkspc_1", Some("wrkspc_1")), (" ", None)] {
        let mut variables = FEDERATION.to_vec();
        variables.push(("ANTHROPIC_SERVICE_ACCOUNT_ID", "svac_1"));
        variables.push(("ANTHROPIC_WORKSPACE_ID", workspace));
        let mock = MockHttpClient::new();
        issue(&mock, "issued");
        answer(&mock);
        let client = build(from_env(&Env::of(&variables)), &mock);
        ask(&client).await.expect("an answer");
        let mut expected = json!({
            "grant_type": "urn:ietf:params:oauth:grant-type:jwt-bearer",
            "assertion": "identity",
            "federation_rule_id": RULE,
            "organization_id": ORGANIZATION,
            "service_account_id": "svac_1",
        });
        if let Some(sent) = sent {
            expected["workspace_id"] = sent.into();
        }
        assert_eq!(mock.requests()[0].json(), expected);
    }
}

#[tokio::test]
async fn a_broken_active_profile_fails_only_requests_that_need_a_token() {
    let store = Store::new();
    let mock = MockHttpClient::new();
    store.write("configs/default.json", "{");
    let client = build(from_env(&store.env(&[])), &mock);
    let error = ask(&client).await.expect_err("no token");
    let cause = sign_in_error(&error).to_string();
    assert!(cause.contains("could not read the profile"), "{cause}");
    assert!(cause.ends_with("set ANTHROPIC_API_KEY"), "{cause}");

    answer(&mock);
    let own = client
        .get::<Value>("/v1/models")
        .header("authorization", "Bearer own");
    own.await.expect("an answer");
    assert_eq!(last_token(&mock).as_deref(), Some("own"));
}

#[tokio::test]
async fn a_missing_active_profile_fails_a_request() {
    let store = Store::new();
    store.write("active_config", "gone");
    let client = build(from_env(&store.env(&[])), &MockHttpClient::new());
    let error = ask(&client).await.expect_err("no token");
    assert!(error.to_string().contains("no profile \"gone\""), "{error}");
    let cause = sign_in_error(&error);
    assert!(matches!(cause, SignInError::ProfileNotFound { name, .. } if name == "gone"));
}

#[tokio::test]
async fn credentials_in_code_hide_a_missing_profile() {
    let store = Store::new();
    let mock = MockHttpClient::new();
    let env = store.env(&[("ANTHROPIC_PROFILE", "missing")]);
    store.login(3600).tokens("mine", "refresh-1", 3600);
    for builder in [
        profile(from_env(&env), &env, "default"),
        from_env(&env).api_key("mine"),
        from_env(&env).auth_token("mine"),
        from_env(&env).credentials(AccessToken::new("mine")),
        from_env(&env).default_header("authorization", "Bearer mine"),
    ] {
        answer(&mock);
        ask(&build(builder, &mock)).await.expect("an answer");
        assert_eq!(last_token(&mock).as_deref(), Some("mine"));
    }
}

#[test]
fn a_key_in_a_variable_shadows_profiles_and_workloads() {
    let store = Store::new();
    let home = store.dir.display().to_string();
    let hiding = |variables: &[(&str, &str)]| ambient::shadowing_variable(&Env::of(variables));
    let (key, token) = (("ANTHROPIC_API_KEY", "k"), ("ANTHROPIC_AUTH_TOKEN", "t"));
    let profile = ("ANTHROPIC_PROFILE", "p");
    assert_eq!(hiding(&[key, token]), None);
    assert_eq!(hiding(&[profile]), None);
    assert_eq!(hiding(&[key, token, profile]), Some(key.0));
    assert_eq!(hiding(&[token, profile]), Some(token.0));
    assert_eq!(hiding(&[key, ("ANTHROPIC_CONFIG_DIR", "/a")]), Some(key.0));
    let workload = [
        key,
        ("ANTHROPIC_FEDERATION_RULE_ID", RULE),
        ("ANTHROPIC_ORGANIZATION_ID", ORGANIZATION),
        ("ANTHROPIC_IDENTITY_TOKEN", "identity"),
    ];
    assert_eq!(hiding(&workload), Some(key.0));
    assert_eq!(hiding(&workload[..3]), None);
    if cfg!(unix) {
        assert_eq!(hiding(&[key, ("XDG_CONFIG_HOME", &home)]), None);
        fs::create_dir_all(store.path("anthropic")).expect("a directory");
        store.write("anthropic/active_config", "p");
        assert_eq!(hiding(&[key, ("XDG_CONFIG_HOME", &home)]), Some(key.0));
    }
}

#[tokio::test]
async fn a_relative_config_dir_fails_a_request() {
    let env = Env::of(&[("ANTHROPIC_CONFIG_DIR", "profiles"), ("HOME", "/h")]);
    let client = build(from_env(&env), &MockHttpClient::new());
    let error = ask(&client).await.expect_err("no directory").to_string();
    assert!(error.contains("must be an absolute path"), "{error}");
}

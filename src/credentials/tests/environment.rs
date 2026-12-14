// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Profiles and the variables that locate and complete them.

use super::*;

#[test]
fn the_config_dir_follows_xdg_and_appdata() {
    let path = |variables: &[(&str, &str)]| {
        let dir = ConfigDir::from_vars(&Env::of(variables)).ok()?;
        dir.config_path("p").ok()
    };
    let expected = |dir: &str| Some(Path::new(dir).join("configs").join("p.json"));
    let chosen = if cfg!(windows) { "C:/c" } else { "/c" };
    assert_eq!(
        path(&[("ANTHROPIC_CONFIG_DIR", chosen), ("HOME", "/h")]),
        expected(chosen)
    );
    assert_eq!(path(&[]), None);
    if cfg!(windows) {
        assert_eq!(path(&[("APPDATA", "C:/a")]), expected("C:/a/Anthropic"));
        assert_eq!(
            path(&[("USERPROFILE", "C:/u")]),
            expected("C:/u/AppData/Roaming/Anthropic")
        );
    } else {
        assert_eq!(path(&[("HOME", "/h")]), expected("/h/.config/anthropic"));
        assert_eq!(
            path(&[("HOME", "/h"), ("XDG_CONFIG_HOME", "/x")]),
            expected("/x/anthropic")
        );
    }
}

#[test]
fn the_default_config_dir_ignores_relative_paths() {
    let path = |variables: &[(&str, &str)]| {
        let dir = ConfigDir::from_vars(&Env::of(variables)).ok()?;
        Some(dir.path().to_owned())
    };
    let (first, second, home, expected) = if cfg!(windows) {
        let expected = "C:/u/AppData/Roaming/Anthropic";
        ("APPDATA", "USERPROFILE", "C:/u", expected)
    } else {
        ("XDG_CONFIG_HOME", "HOME", "/h", "/h/.config/anthropic")
    };
    for relative in [".config", ".", "~/.config", "$HOME/.config", "C:a"] {
        let found = path(&[(first, relative), (second, home)]);
        assert_eq!(found, Some(PathBuf::from(expected)), "{relative}");
        assert_eq!(path(&[(first, relative)]), None, "{relative}");
        assert_eq!(path(&[(second, relative)]), None, "{relative}");
    }
}

#[test]
fn a_relative_config_dir_is_an_error() {
    for relative in ["profiles", ".", "~/.config/anthropic"] {
        let env = Env::of(&[("ANTHROPIC_CONFIG_DIR", relative), ("HOME", "/h")]);
        let error = ConfigDir::from_vars(&env).expect_err("no directory");
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
        assert!(error.to_string().contains("must be an absolute path"));
        let names_tilde = error.to_string().contains("`~` is not expanded");
        assert_eq!(names_tilde, relative.starts_with('~'), "{error}");
    }
}

#[test]
fn variables_fill_only_what_a_profile_leaves_out() {
    let env = Env::of(&[
        ("ANTHROPIC_BASE_URL", "https://env.test"),
        ("ANTHROPIC_ORGANIZATION_ID", "org_env"),
        ("ANTHROPIC_WORKSPACE_ID", " "),
        ("ANTHROPIC_SCOPE", "scope_env"),
        ("ANTHROPIC_FEDERATION_RULE_ID", "fdrl_env"),
        ("ANTHROPIC_SERVICE_ACCOUNT_ID", "svac_env"),
        ("ANTHROPIC_IDENTITY_TOKEN_FILE", "/env"),
    ]);
    let filled = |config: Value| {
        let config: ProfileConfig = serde_json::from_value(config).expect("a profile");
        let config = config.fill_from(&env);
        let ids = [config.base_url, config.organization_id, config.workspace_id];
        (config.authentication, json!(ids))
    };
    let read = |authentication| serde_json::from_value(authentication).expect("settings");
    assert_eq!(
        filled(json!({ "authentication": { "type": "oidc_federation" }, "organization_id": "" })),
        (
            read(json!({
                "type": "oidc_federation",
                "federation_rule_id": "fdrl_env",
                "service_account_id": "svac_env",
                "identity_token": { "source": "file", "path": "/env" },
                "scope": "scope_env",
            })),
            json!([null, "org_env", null]),
        )
    );
    let full = json!({
        "authentication": {
            "type": "oidc_federation",
            "federation_rule_id": "a",
            "service_account_id": "b",
            "identity_token": { "source": "file", "path": "/c" },
            "scope": "d",
        },
        "base_url": "https://e.test",
        "organization_id": " f ",
        "workspace_id": "g",
    });
    let same = read(full["authentication"].clone());
    assert_eq!(filled(full), (same, json!(["https://e.test", "f", "g"])));
    assert_eq!(
        filled(json!({ "authentication": { "type": "user_oauth" } })).0,
        read(json!({ "type": "user_oauth", "scope": "scope_env" }))
    );
}

#[test]
fn an_invalid_named_profile_fails_the_build() {
    let store = Store::new();
    for (config, why) in [
        ("[", "could not read the profile"),
        ("{}", "missing field `authentication`"),
        (
            r#"{"authentication": {"type": "magic"}}"#,
            "has the type \"magic\"",
        ),
        (
            r#"{"organization_id": "o", "authentication": {"type": "oidc_federation", "federation_rule_id": "r", "identity_token": {"source": "url"}}}"#,
            "has the source \"url\"",
        ),
        (
            r#"{"organization_id": "o", "authentication": {"type": "oidc_federation", "federation_rule_id": "r", "identity_token": {"source": "file"}}}"#,
            "its identity_token has no path",
        ),
        (
            r#"{"organization_id": "o", "authentication": {"type": "oidc_federation", "federation_rule_id": "r"}}"#,
            "it has no identity_token, and neither",
        ),
        (
            r#"{"authentication": {"type": "oidc_federation"}}"#,
            "it has no federation_rule_id; set it in the profile, or set ANTHROPIC_FEDERATION_RULE_ID",
        ),
    ] {
        store.write("configs/staging.json", config);
        let shown = resolve_named(&store.env(&[]), "staging", None);
        let shown = shown.err().expect("refused").to_string();
        assert!(shown.contains(why), "{shown}");
        assert!(shown.contains("staging.json"), "{shown}");
    }
}

#[test]
fn variables_do_not_replace_the_identity_token_of_a_profile() {
    let store = Store::new();
    let env = store.env(&[
        ("ANTHROPIC_IDENTITY_TOKEN_FILE", "/token"),
        ("ANTHROPIC_IDENTITY_TOKEN", "identity"),
    ]);
    for (source, why) in [
        (json!({ "source": "env" }), "has the source \"env\""),
        (json!({ "source": "file" }), "has no path"),
        (json!({ "source": "file", "path": "" }), "has no path"),
    ] {
        store.workload(json!({
            "authentication": {
                "type": "oidc_federation",
                "federation_rule_id": RULE,
                "identity_token": source,
            },
        }));
        let error = resolve_named(&env, "default", None).err().expect("refused");
        assert!(error.to_string().contains(why), "{error}");
    }
}

#[tokio::test]
async fn variables_complete_a_named_profile() {
    let store = Store::new();
    let mock = MockHttpClient::new();
    store.write(
        "configs/default.json",
        json!({
            "organization_id": ORGANIZATION,
            "workspace_id": "",
            "authentication": { "type": "oidc_federation", "service_account_id": "svac_file" },
        }),
    );
    let env = store.env(&[
        ("ANTHROPIC_FEDERATION_RULE_ID", RULE),
        ("ANTHROPIC_ORGANIZATION_ID", "not this one"),
        ("ANTHROPIC_SERVICE_ACCOUNT_ID", "not this one"),
        ("ANTHROPIC_WORKSPACE_ID", "wrkspc_env"),
        ("ANTHROPIC_IDENTITY_TOKEN", "identity"),
        ("ANTHROPIC_BASE_URL", "https://env.test/"),
    ]);
    issue(&mock, "issued");
    answer(&mock);
    let client = build(named(&env), &mock);
    assert_eq!(client.base_url(), "https://env.test");
    ask(&client).await.expect("an answer");
    assert_eq!(
        mock.requests()[0].json(),
        json!({
            "grant_type": "urn:ietf:params:oauth:grant-type:jwt-bearer",
            "assertion": "identity",
            "federation_rule_id": RULE,
            "organization_id": ORGANIZATION,
            "service_account_id": "svac_file",
            "workspace_id": "wrkspc_env",
        })
    );
}

#[tokio::test]
async fn the_base_url_of_a_named_profile_wins_over_the_variable() {
    let store = Store::new();
    let mock = MockHttpClient::new();
    store.write(
        "configs/default.json",
        json!({ "authentication": { "type": "user_oauth" }, "base_url": "https://own.test" }),
    );
    let env = store.env(&[("ANTHROPIC_BASE_URL", "http://env.test")]);
    let client = build(profile(Client::builder(), &env, "default"), &mock);
    assert_eq!(client.base_url(), "https://own.test");
}

#[test]
fn a_missing_profile_is_named() {
    let store = Store::new();
    let error = resolve_named(&store.env(&[]), "gone", None).err();
    let error = <crate::Error>::from(error.expect("no profile"));
    let cause = error.downcast_ref::<SignInError>();
    assert!(matches!(cause, Some(SignInError::ProfileNotFound { name, .. }) if name == "gone"));
    assert!(matches!(error, crate::Error::Config(_)), "{error:?}");
    let cause = error.downcast_ref().map(std::io::Error::kind);
    assert_eq!(cause, Some(std::io::ErrorKind::NotFound));
}

#[test]
fn a_path_at_home_needs_an_absolute_home() {
    let store = Store::new();
    let login = json!({ "type": "user_oauth", "credentials_path": "~/mine.json" });
    store.write("configs/default.json", json!({ "authentication": login }));
    for home in [&[][..], &[("HOME", "."), ("USERPROFILE", ".")]] {
        let error = resolve_named(&store.env(home), "default", None).err();
        let error = error.expect("no home").to_string();
        assert!(error.contains("is not set to an absolute path"), "{error}");
    }
}

#[tokio::test]
async fn a_credentials_path_may_start_at_home() {
    let store = Store::new();
    let mock = MockHttpClient::new();
    store.write(
        "configs/default.json",
        json!({ "authentication": { "type": "user_oauth", "credentials_path": "~/mine.json" } }),
    );
    store.write("mine.json", json!({ "access_token": "from home" }));
    let home = store.dir.display().to_string();
    answer(&mock);
    let env = store.env(&[("HOME", &home), ("USERPROFILE", &home)]);
    ask(&build(named(&env), &mock)).await.expect("an answer");
    assert_eq!(last_token(&mock).as_deref(), Some("from home"));
}

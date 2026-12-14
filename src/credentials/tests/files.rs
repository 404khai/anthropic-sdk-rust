// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Credentials files.

use std::{io::ErrorKind, time::Duration};

use super::*;
use crate::credentials::{AccessToken, profiles::StoredCredentials};

#[test]
fn an_unusable_file_is_refused_without_showing_its_contents() {
    let store = Store::new();
    let missing = StoredCredentials::load(&store.path("p.json")).expect_err("no file");
    assert_eq!(missing.kind(), ErrorKind::NotFound);

    let no_credentials = (ErrorKind::InvalidData, "is not a credentials file");
    for (text, (kind, why)) in [
        (r#""s3cret""#, no_credentials),
        (r#"["s3cret"]"#, no_credentials),
        (r#"{"refresh_token": ["s3cret"]}"#, no_credentials),
        (
            r#"{"type": "x509"}"#,
            (ErrorKind::Unsupported, "has the type \"x509\""),
        ),
        (
            r#"{"version": 2}"#,
            (ErrorKind::Unsupported, "format version is 2"),
        ),
        (
            r#"{"version": "2.0"}"#,
            (ErrorKind::Unsupported, "format version is 2.0"),
        ),
    ] {
        let path = store.write("p.json", text);
        let error = StoredCredentials::load(&path).expect_err("not credentials");
        assert_eq!(error.kind(), kind);
        let shown = format!("{error} {error:?}");
        assert!(shown.contains(why) && !shown.contains("s3cret"), "{shown}");
    }
}

#[cfg(unix)]
#[test]
fn a_fifo_is_refused_without_blocking() {
    let store = Store::new();
    let path = store.path("fifo");
    let made = std::process::Command::new("mkfifo").arg(&path).status();
    assert!(made.expect("mkfifo").success());
    let (sender, loaded) = std::sync::mpsc::channel();
    let fifo = path.clone();
    std::thread::spawn(move || sender.send(StoredCredentials::load(&fifo).map(drop)));
    let loaded = loaded.recv_timeout(std::time::Duration::from_secs(10));
    let error = loaded.expect("no wait").expect_err("no file");
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert!(
        error.to_string().contains(&path.display().to_string()),
        "{error}"
    );
}

#[cfg(unix)]
#[test]
fn the_mode_of_a_file_behind_a_link_is_checked() {
    let store = Store::new();
    let target = store.write("target", json!({ "access_token": "t" }));
    let link = store.path("link");
    std::os::unix::fs::symlink(&target, &link).expect("a link");
    StoredCredentials::load(&link).expect("credentials");
    set_mode(&target, 0o640);
    let error = StoredCredentials::load(&link).expect_err("open to others");
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);
}

fn json_in(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).expect("a file")).expect("JSON")
}

fn saved(token: &str) -> StoredCredentials {
    StoredCredentials::default().with_new_token(&AccessToken::new(token), None)
}

#[test]
fn a_token_is_saved_in_the_shared_format() {
    let store = Store::new();
    let path = store.path("new/p.json");
    let expiry = UNIX_EPOCH + Duration::from_secs(1_900_000_000);
    let token = AccessToken::new("s3cret").expires_at(expiry);
    let credentials = StoredCredentials::default().with_new_token(&token, None);
    assert!(!format!("{credentials:?}").contains("s3cret"));
    credentials.save(&path).expect("saved");
    assert_eq!(
        json_in(&path),
        json!({
            "version": "1.0",
            "type": "oauth_token",
            "access_token": "s3cret",
            "expires_at": 1_900_000_000,
        })
    );
    #[cfg(unix)]
    for (path, mode) in [(store.path("new"), 0o700), (path, 0o600)] {
        use std::os::unix::fs::PermissionsExt as _;

        let permissions = fs::metadata(path).expect("it").permissions();
        assert_eq!(permissions.mode() & 0o777, mode);
    }
}

#[test]
fn fields_that_the_client_does_not_read_are_kept_whatever_their_type() {
    let store = Store::new();
    let file = json!({
        "version": 1,
        "type": "oauth_token",
        "access_token": "t",
        "scope": ["user:inference"],
        "organization_name": 7,
        "later": { "s3cret": null },
    });
    let path = store.write("p.json", &file);
    let loaded = StoredCredentials::load(&path).expect("credentials");
    loaded.save(&path).expect("saved");
    assert_eq!(json_in(&path), file);
}

#[cfg(unix)]
#[test]
fn a_link_is_replaced_rather_than_written_through() {
    let store = Store::new();
    let keys = store.write("keys", "ssh-ed25519 AAAA");
    let link = store.path("cache.json");
    std::os::unix::fs::symlink(&keys, &link).expect("a link");
    saved("t").save(&link).expect("saved");
    assert_eq!(fs::read_to_string(&keys).expect("it"), "ssh-ed25519 AAAA");
    assert_eq!(json_in(&link)["access_token"], "t");
}

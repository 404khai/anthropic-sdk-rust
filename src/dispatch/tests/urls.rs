// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{
    dispatch::{urls::*, *},
    error::RequestError,
};

#[test]
fn resolve_url_joins_paths_as_text_and_vets_absolute_urls() {
    let base = "https://api.example.test";
    for (target, sent) in [
        ("/v1/x", "https://api.example.test/v1/x"),
        ("v1/x", "https://api.example.test/v1/x"),
        ("", "https://api.example.test/"),
        // Text, not reference resolution: no authority override.
        ("//evil.test/x", "https://api.example.test//evil.test/x"),
        (
            "https:evil.test",
            "https://api.example.test/https:evil.test",
        ),
        (
            "mailto:x@evil.test",
            "https://api.example.test/mailto:x@evil.test",
        ),
        (
            "/v1/http://evil.test/x",
            "https://api.example.test/v1/http://evil.test/x",
        ),
        // Same-origin absolute URLs pass whole; scheme and host
        // compare case-insensitively, the default port is implied.
        (
            "https://api.example.test/v1/r?sig=1",
            "https://api.example.test/v1/r?sig=1",
        ),
        (
            "HTTPS://API.EXAMPLE.TEST:443/v1/r",
            "https://api.example.test/v1/r",
        ),
    ] {
        let url = resolve_url(base, target).unwrap_or_else(|e| panic!("{target}: {e}"));
        assert_eq!(url.as_str(), sent, "{target}");
        assert_eq!(url.host_str(), Some("api.example.test"), "{target}");
    }
    // A backslash is a path character here, never an authority marker.
    assert_eq!(
        resolve_url(base, r"\\evil.test\x").unwrap().host_str(),
        Some("api.example.test")
    );
    for (base, target) in [
        ("http://[::1]:4010/proxy/upstream", "v1/x"),
        ("http://[::1]:4010/proxy/upstream", "/v1/x"),
        ("http://[::1]:4010/proxy/upstream/", "v1/x"),
        ("http://[::1]:4010/proxy/upstream/", "/v1/x"),
    ] {
        let prefixed = resolve_url(base, target).unwrap();
        assert_eq!(
            prefixed.as_str(),
            "http://[::1]:4010/proxy/upstream/v1/x",
            "{base} + {target}"
        );
    }
    assert!(resolve_url("http://[::1]:4010/p", "http://[::1]:4010/p/v1/x").is_ok());

    for (target, reason) in [
        ("https://evil.test/v1/x", "the same origin as the"),
        (
            "https://api.example.test.evil.test/x",
            "the same origin as the",
        ),
        ("http://api.example.test/x", "the same origin as the"),
        ("https://api.example.test:8443/x", "the same origin as the"),
        ("https://user:pw@api.example.test/x", "credentials embedded"),
        ("https://token@api.example.test/x", "credentials embedded"),
        ("ftp://api.example.test/x", "not an absolute http"),
        ("file:///etc/passwd", "not an absolute http"),
        ("https://", "not an absolute http"),
        ("https://exa mple.test/x", "not an absolute http"),
    ] {
        let refused = resolve_url(base, target).expect_err(target);
        assert!(
            matches!(refused, RequestError::InvalidUrl { .. }),
            "{target}"
        );
        let shown = refused.to_string();
        assert!(shown.contains(reason), "{target}: {shown}");
        assert!(
            !shown.contains("pw") && !shown.contains("token@"),
            "{shown}"
        );
    }
}

#[test]
fn a_target_above_the_length_limit_is_refused() {
    let base = "https://h.test";
    for start in ["/", "https://h.test/", "https://other.test/"] {
        let longest = format!("{start}{}", "a".repeat(MAX_SERVER_URL_LEN - start.len()));
        assert!(resolve_url(base, &longest).is_ok() || other_origin(base, &longest).is_some());
        let target = format!("{longest}a");
        assert_eq!(other_origin(base, &target), None, "{start}");
        let refused = resolve_url(base, &target).expect_err(start);
        assert!(
            matches!(refused, RequestError::InvalidUrl { .. }),
            "{start}"
        );
        let shown = refused.to_string();
        assert!(
            shown.contains("longer than") && shown.len() < 400,
            "{shown}"
        );
    }
}

#[test]
fn only_an_http_base_url_has_an_origin() {
    let origin = base_origin("https://h.test:443/v1").expect("an origin");
    assert_eq!(origin.ascii_serialization(), "https://h.test");
    for base in ["", "h.test", "https://", "ftp://h.test", "file:///x"] {
        assert_eq!(base_origin(base), None, "{base}");
        assert_eq!(other_origin(base, "https://h.test/x"), None, "{base}");
        assert!(resolve_url(base, "https://h.test/x").is_err(), "{base}");
        assert!(resolve_url(base, "/x").is_err(), "{base}");
    }
}

#[test]
fn a_base_url_is_absolute_http_without_credentials() {
    for (base, reason) in [
        ("api.example.test", "must be an absolute http"),
        ("", "must be an absolute http"),
        ("ftp://h.test", "must be an absolute http"),
        ("https://", "must be an absolute http"),
        (
            "https://key:hunter2@api.example.test",
            "must not embed credentials",
        ),
        (
            "https://hunter2@api.example.test/v1",
            "must not embed credentials",
        ),
    ] {
        let shown = validate_base_url(base, "the client's base URL")
            .expect_err(base)
            .to_string();
        assert!(
            shown.contains("the client's base URL") && shown.contains(reason),
            "{base}: {shown}"
        );
        assert!(!shown.contains("hunter2"), "{base}: {shown}");
    }
    // An empty userinfo (`https://@host`) names no credential.
    assert!(validate_base_url("https://@api.example.test", "the client's base URL").is_ok());
    let bare = validate_base_url(
        "https://api.example.test/v1?key=secret#f",
        "the client's base URL",
    )
    .expect("valid");
    assert_eq!(bare.as_str(), "https://api.example.test/v1");
}

#[test]
fn a_refused_target_is_shown_without_secrets_or_control_characters() {
    for (target, shown) in [
        ("users@example/v1/x?sig=1", "users@example/v1/x"),
        ("/v1/x#frag", "/v1/x"),
        ("https://u:p@h.test/x?q=1", "https://h.test/x"),
        (" https://u:p@h.test/x", "https://h.test/x"),
        ("//u:p@h.test/../x", "h.test/../x"),
        ("/v1/\nx\u{1b}[2J", "/v1/\\u{a}x\\u{1b}[2J"),
        (
            "https://exa mple.test/\r\nx-forged: 1",
            "https://exa mple.test/\\u{d}\\u{a}x-forged: 1",
        ),
        ("/v1/\u{202e}gnp.exe", "/v1/\\u{202e}gnp.exe"),
    ] {
        assert_eq!(redacted_target(target), shown, "{target:?}");
    }
    let shown = resolve_url("https://h.test", "https://exa mple.test/\r\nforged")
        .expect_err("a space")
        .to_string();
    assert!(!shown.contains(['\r', '\n']), "{shown:?}");
}

#[test]
fn a_scheme_starts_with_a_letter() {
    assert!(
        has_scheme_prefix("a+b-c.d9://x")
            && !has_scheme_prefix("9a://x")
            && !has_scheme_prefix("://x")
    );
}

#[test]
fn a_redacted_url_keeps_scheme_host_port_and_path_only() {
    for (given, shown) in [
        ("https://example.test/v1/", "https://example.test/v1/"),
        (
            "https://user:pass@example.test:8443/v1",
            "https://example.test:8443/v1",
        ),
        (
            "https://a:b@example.test/p?key=secret#f",
            "https://example.test/p",
        ),
        (
            "https://example.test/@me/keys?a@b",
            "https://example.test/@me/keys",
        ),
        ("http://u:p@ss@[::1]:4010/x", "http://[::1]:4010/x"),
        ("https:user:pw@example.test:/", "https://example.test/"),
        ("https:\\/\\/user:pw@example.test", "https://example.test/"),
        ("https://user:p#w@example.test", "…"),
        ("example.test/v1?user=a@b.test&key=secret", "…"),
        ("https://user:p/w@example.test?key=secret", "example.test"),
        ("https://example.test:hunter2/v1", "https://example.test:…"),
        ("//user:pw@example.test/x", "example.test/x"),
        ("user:pass@example.test/v1", "example.test/v1"),
        ("localhost:4010/v1", "localhost:4010/v1"),
        ("example.test/v1#secret", "example.test/v1"),
        ("?only=query", ""),
        ("", ""),
    ] {
        assert_eq!(redacted_url(given), shown, "{given}");
    }
}

#[test]
fn a_url_above_the_length_limit_is_shown_cut_and_without_secrets() {
    let long = "a".repeat(MAX_SERVER_URL_LEN);
    for (given, start) in [
        (format!("https://h.test/{long}"), "https://h.test/aaa"),
        (format!("https://user:secret@h.test/{long}"), "h.test/aaa"),
        (format!("https:user:secret@h.test/{long}"), "h.test/aaa"),
        (format!("https://h.test/{long}?a@secret"), "…"),
    ] {
        for shown in [redacted_url(&given), redacted_target(&given)] {
            assert!(shown.starts_with(start), "{shown}");
            assert!(!shown.contains("secret") && shown.len() < 400, "{shown}");
        }
    }
}

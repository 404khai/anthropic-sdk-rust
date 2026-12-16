// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

mod keys;
mod tokens;

use super::{
    env::parse_custom_headers,
    headers::{stainless_arch, stainless_os},
    *,
};
use crate::error::ConfigError;

impl ClientBuilder {
    pub(crate) fn for_tests() -> Self {
        Client::builder().api_key("k")
    }
}

#[test]
fn debug_redacts_credentials() {
    let builder = Client::builder();
    let builder = builder
        .api_key("option-secret")
        .auth_token("option-secret")
        .webhook_key("option-secret")
        // Userinfo and a gateway `?key=` pair in the base URL
        // are credentials too: only scheme, host, port and
        // path print.
        .base_url("https://url-user:url-pass@example.test/v1?key=url-key#url-frag")
        // Gateway credentials ride in default headers and
        // query pairs; their names print, their values never.
        .default_header("x-gateway-token", "gw-secret")
        .default_query("key", "query-secret");
    let builder_debug = format!("{builder:?}");
    let builder = builder.auth_token("");
    // The refusal of that base URL does not show its secrets either.
    let refused = builder
        .clone()
        .try_build_offline()
        .expect_err("userinfo and query in the base URL");
    assert!(
        matches!(refused, ConfigError::InvalidUrl { .. }),
        "{refused:?}"
    );
    let refusal = format!("{refused} {refused:?}");
    // The same secrets on a client that does build.
    let client = builder.base_url("https://example.test/v1").build_offline();
    let debug = format!("{client:?}");
    for output in [&debug, &builder_debug, &refusal] {
        for secret in [
            "option-secret",
            "gw-secret",
            "query-secret",
            "url-user",
            "url-pass",
            "url-key",
            "url-frag",
        ] {
            assert!(!output.contains(secret), "{secret} in {output}");
        }
    }
    for output in [&debug, &builder_debug] {
        assert!(
            output.contains(r#"("x-gateway-token", "REDACTED")"#)
                && output.contains(r#"("key", "REDACTED")"#),
            "{output}"
        );
        // The locating part of the base URL still prints.
        assert!(output.contains("\"https://example.test/v1\""), "{output}");
    }
    assert!(refusal.contains("https://example.test/v1"), "{refusal}");
    // An unset builder base URL prints as None, not as the default.
    assert!(format!("{:?}", Client::builder()).contains("base_url: None"));
}

#[test]
fn custom_headers_are_one_name_and_value_a_line() {
    assert_eq!(
        parse_custom_headers(
            "X-One: 1\n no colon here \n  X-Two :  two: with colon  \n: nameless\n"
        ),
        [
            ("X-One".to_owned(), "1".to_owned()),
            ("X-Two".to_owned(), "two: with colon".to_owned()),
        ]
    );
    assert!(parse_custom_headers("").is_empty());
}

#[test]
fn client_default_headers_replace_by_name_and_query_pairs_accumulate() {
    // A later header replaces an earlier one of its name; query pairs add up.
    let client = Client::builder()
        .default_header("a", "1")
        .default_header("b", "kept")
        .default_query("q", "x")
        .default_header("A", "2")
        .default_query("q", "y")
        .build_offline();
    assert_eq!(
        client.inner.config.extra_headers,
        [
            ("b".to_owned(), Some("kept".to_owned())),
            ("a".to_owned(), Some("2".to_owned()))
        ]
    );
    let removed = client
        .to_builder()
        .remove_default_header("B")
        .http_client(client.http_client())
        .async_sleep(client.async_sleep())
        .build()
        .expect("builds");
    assert_eq!(
        removed.inner.config.extra_headers,
        [
            ("a".to_owned(), Some("2".to_owned())),
            ("b".to_owned(), None)
        ]
    );
    assert_eq!(
        client.inner.config.extra_query,
        [
            ("q".to_owned(), "x".to_owned()),
            ("q".to_owned(), "y".to_owned())
        ]
    );
    assert!(
        ClientBuilder::for_tests()
            .build_offline()
            .inner
            .config
            .extra_headers
            .is_empty()
    );
}

#[test]
fn a_client_is_one_shared_pointer() {
    // A field beside `inner` would be copied by each clone.
    assert_eq!(
        std::mem::size_of::<Client>(),
        std::mem::size_of::<std::sync::Arc<()>>()
    );
}

#[test]
fn to_builder_keeps_the_settings_and_the_transport() {
    let client = ClientBuilder::for_tests()
        .base_url("https://gateway.example.test/api")
        .default_header("x-team", "a")
        .default_query("k", "v")
        .timeout(std::time::Duration::from_secs(7))
        .max_retries(5)
        .build_offline();
    let copy = client
        .to_builder()
        .max_retries(1)
        .http_client(client.http_client())
        .async_sleep(client.async_sleep())
        .build()
        .expect("builds");
    assert_eq!(copy.base_url(), client.base_url());
    assert_eq!(
        copy.inner.config.extra_headers,
        client.inner.config.extra_headers
    );
    assert_eq!(
        copy.inner.config.extra_query,
        client.inner.config.extra_query
    );
    assert_eq!(
        copy.inner.config.options.timeout,
        client.inner.config.options.timeout
    );
    assert_eq!((copy.max_retries(), client.max_retries()), (1, 5));
    assert!(copy.http_client().ptr_eq(&client.http_client()));
    assert_eq!(copy.default_headers(), client.default_headers());
}

#[cfg(feature = "reqwest")]
#[test]
fn a_copy_with_another_connect_timeout_gets_its_own_transport() {
    let client = ClientBuilder::for_tests().base_url("http://api.invalid");
    let client = client.build().expect("builds");
    let same = client.to_builder().build().expect("builds");
    let slower = client.to_builder().connect_timeout(None);
    let slower = slower.build().expect("builds");
    assert!(same.http_client().ptr_eq(&client.http_client()));
    assert!(!slower.http_client().ptr_eq(&client.http_client()));
}

#[test]
fn defaults_and_version_pin() {
    let client = ClientBuilder::for_tests().build_offline();
    assert_eq!(client.base_url(), Client::DEFAULT_BASE_URL);
    assert_eq!(client.max_retries(), Client::DEFAULT_MAX_RETRIES);
    assert_eq!(client.timeout(), Some(Client::DEFAULT_TIMEOUT));
    let unlimited = client.with_options(RequestOptions::new().timeout(None));
    assert_eq!(unlimited.timeout(), None);
    assert_eq!(client.inner.config.options.read_timeout, None);
    assert_eq!(client.inner.config.connect_timeout, None);
    assert!(
        client
            .default_headers()
            .contains(&("anthropic-version", Client::API_VERSION.to_owned()))
    );
    assert!(
        client
            .default_headers()
            .contains(&("authorization", "Bearer k".to_owned()))
    );
}

#[test]
fn a_blank_option_counts_as_unset_and_another_is_trimmed() {
    for blank in ["", " \t\n"] {
        let client = Client::builder()
            .api_key(blank)
            .auth_token(blank)
            .build_offline();
        let keys = &client.inner.keys;
        assert!(keys.api_key.is_none() && keys.auth_token.is_none());
    }
    let client = Client::builder().auth_token(" tok ").build_offline();
    assert_eq!(client.inner.keys.auth_token.as_deref(), Some("tok"));
}

#[test]
fn platform_headers_name_the_os_and_arch() {
    for (os, expected) in [
        ("macos", "MacOS"),
        ("linux", "Linux"),
        ("windows", "Windows"),
        ("freebsd", "FreeBSD"),
        ("openbsd", "OpenBSD"),
        ("ios", "iOS"),
        ("android", "Android"),
        ("netbsd", "Other:netbsd"),
        ("", "Unknown"),
    ] {
        assert_eq!(stainless_os(os), expected, "{os}");
    }
    for (arch, expected) in [
        ("x86", "x32"),
        ("x86_64", "x64"),
        ("arm", "arm"),
        ("aarch64", "arm64"),
        ("riscv64", "other:riscv64"),
    ] {
        assert_eq!(stainless_arch(arch), expected, "{arch}");
    }
    let headers = ClientBuilder::for_tests().build_offline().default_headers();
    let sent = |name: &str| {
        headers
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v.clone())
            .expect(name)
    };
    assert_eq!(sent("x-stainless-os"), stainless_os(std::env::consts::OS));
    assert_eq!(
        sent("x-stainless-arch"),
        stainless_arch(std::env::consts::ARCH)
    );
}

#[test]
fn builder_strips_trailing_slashes() {
    let client = Client::builder()
        .base_url("https://example.test///")
        .build_offline();
    assert_eq!(client.base_url(), "https://example.test");
}

#[test]
fn build_refuses_what_every_request_would_refuse_and_nothing_else() {
    let bad_url = |url: &str| {
        Client::builder()
            .base_url(url)
            .try_build_offline()
            .expect_err(url)
    };
    for url in [
        "api.example.test",
        "ftp://example.test",
        "https://u:p@example.test",
        "example.test#hunter2",
        "",
        "https://exa mple.test",
        "https://\x24{GATEWAY_HOST}/v1",
    ] {
        let refused = bad_url(url);
        assert!(matches!(refused, ConfigError::InvalidUrl { .. }), "{url}");
        assert!(!refused.to_string().contains("hunter2"), "{refused}");
    }
    for (given, kept) in [
        ("https://example.test ", "https://example.test"),
        ("https://example.test/v1\u{c}", "https://example.test/v1"),
        ("HTTPS://Example.TEST/v1/", "https://example.test/v1"),
        ("https://example.test/v1/?x=1#f", "https://example.test/v1"),
    ] {
        let client = Client::builder()
            .base_url(given)
            .try_build_offline()
            .expect(given);
        assert_eq!(client.base_url(), kept, "{given:?}");
    }
    let bad_header = |name: &str, value: &str| {
        Client::builder()
            .default_header(name, value)
            .try_build_offline()
            .expect_err(name)
    };
    assert!(matches!(
        bad_header("x-fine", "line\nbreak"),
        ConfigError::InvalidHeaderValue { name, .. } if name == "x-fine"
    ));
    assert!(matches!(
        bad_header("bad name", "v"),
        ConfigError::InvalidHeaderName { .. }
    ));
    assert!(Client::builder().try_build_offline().is_ok());
    assert!(
        Client::builder()
            .api_key("line\nbreak")
            .try_build_offline()
            .is_err()
    );
    assert!(
        Client::builder()
            .timeout(std::time::Duration::ZERO)
            .max_retries(0)
            .try_build_offline()
            .is_ok()
    );
}

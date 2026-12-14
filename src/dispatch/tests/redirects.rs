// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use http::{Method, StatusCode};

use crate::{
    Client,
    dispatch::{redirects::*, urls::MAX_SERVER_URL_LEN},
    error::RequestError,
};

const LIMIT: u32 = Client::DEFAULT_MAX_REDIRECTS;
const HERE: &str = "https://api.example.test/v1/items?beta=true";
const PLAIN: &str = "http://gateway.internal.test:8080/v1/items";

fn url(text: &str) -> url::Url {
    url::Url::parse(text).expect("a URL")
}

fn plan(
    status: u16,
    current: &str,
    location: Option<&str>,
    method: &Method,
    followed: u32,
) -> Result<Option<Redirect>, RequestError> {
    let status = StatusCode::from_u16(status).expect("a status");
    plan_redirect(status, &url(current), location, method, followed, LIMIT)
}

fn follow(status: u16, location: &str, method: &Method) -> Option<Redirect> {
    plan(status, HERE, Some(location), method, 0).expect("not refused")
}

#[test]
fn what_is_no_redirect_or_leads_nowhere_is_the_answer() {
    for status in [200, 300, 304] {
        assert_eq!(follow(status, "/x", &Method::POST), None, "{status}");
    }
    let without = plan(302, HERE, None, &Method::POST, 0).expect("not refused");
    assert_eq!(without, None);
    for location in [
        "",
        "   ",
        "ftp://files.example.test/x",
        "mailto:someone@example.test",
    ] {
        assert_eq!(follow(302, location, &Method::GET), None, "{location}");
    }
}

#[test]
fn a_location_above_the_length_limit_is_not_followed() {
    let origin = "https://api.example.test";
    let path = format!("/{}", "a".repeat(MAX_SERVER_URL_LEN - origin.len() - 1));
    for longest in [format!("{origin}{path}"), path] {
        assert!(follow(302, &longest, &Method::GET).is_some());
        assert_eq!(follow(302, &format!("{longest}a"), &Method::GET), None);
    }
}

#[test]
fn a_location_is_resolved_against_the_current_url_without_its_userinfo() {
    for (status, location, to, becomes_get, strip_credentials) in [
        (
            307,
            "/v2/items",
            "https://api.example.test/v2/items",
            false,
            false,
        ),
        (
            302,
            "elsewhere?x=1",
            "https://api.example.test/v1/elsewhere?x=1",
            true,
            false,
        ),
        (
            307,
            "#again",
            "https://api.example.test/v1/items?beta=true#again",
            false,
            false,
        ),
        (
            307,
            "https://user:pw@other.example.test/v1/x?sig=abc",
            "https://other.example.test/v1/x?sig=abc",
            false,
            true,
        ),
    ] {
        let expected = Redirect {
            url: url(to),
            becomes_get,
            strip_credentials,
        };
        assert_eq!(follow(status, location, &Method::POST), Some(expected));
    }
}

#[test]
fn a_303_becomes_a_get_and_a_post_does_after_301_and_302() {
    for (status, method, becomes_get) in [
        (303, Method::POST, true),
        (303, Method::DELETE, true),
        (303, Method::HEAD, false),
        (301, Method::POST, true),
        (302, Method::POST, true),
        (301, Method::PUT, false),
        (302, Method::DELETE, false),
        (307, Method::POST, false),
        (308, Method::POST, false),
    ] {
        let redirect = follow(status, "/n", &method).expect("followed");
        assert_eq!(redirect.becomes_get, becomes_get, "{status} {method}");
    }
}

#[test]
fn credentials_go_no_further_than_the_origin() {
    for (current, location, strip) in [
        (HERE, "https://api.example.test:443/v1/x", false),
        (HERE, "https://API.EXAMPLE.TEST/v1/x", false),
        (HERE, "//api.example.test/v1/x", false),
        (HERE, "https://api.example.test:8443/v1/x", true),
        (HERE, "https://other.example.test/v1/x", true),
        (HERE, "//other.example.test/v1/x", true),
        (HERE, "https://api.example.test./v1/x", true),
        (
            "https://api.example.test:443/v1/m",
            "https://api.example.test/x",
            false,
        ),
        (
            "http://[::1]:8080/v1/m",
            "http://[0:0:0:0:0:0:0:1]:8080/x",
            false,
        ),
        ("http://[::1]:8080/v1/m", "http://127.0.0.1:8080/x", true),
        (
            "http://api.example.test/v1/m",
            "https://api.example.test/v1/m",
            true,
        ),
    ] {
        let redirect = plan(307, current, Some(location), &Method::POST, 0);
        let redirect = redirect.expect("not refused").expect("followed");
        assert_eq!(redirect.strip_credentials, strip, "{current} {location}");
    }
}

#[test]
fn cleartext_after_https_and_one_redirect_too_many_are_refused() {
    let refused = |current: &str, location: &str, followed: u32| {
        let error = plan(302, current, Some(location), &Method::POST, followed).err();
        error.map(|error| (error.variant(), error.to_string()))
    };
    assert_eq!(
        refused(HERE, "HTTP://u:p@api.example.test/v1/items?sig=abc#f", 0),
        Some((
            "InsecureRedirect",
            "refused to follow a redirect from https to insecure http://api.example.test/v1/items"
                .to_owned()
        ))
    );
    let both = refused(HERE, "http://api.example.test/x", LIMIT);
    assert!(both.is_some_and(|(kind, _)| kind == "InsecureRedirect"));
    assert_eq!(refused(PLAIN, "http://elsewhere.test/x", 0), None);
    assert_eq!(refused(PLAIN, "/again?sig=abc", LIMIT - 1), None);
    assert_eq!(
        refused(PLAIN, "/again?sig=abc", LIMIT),
        Some((
            "TooManyRedirects",
            "too many redirects: gave up after 10 redirects; did not follow the one to http://gateway.internal.test:8080/again".to_owned()
        ))
    );
}

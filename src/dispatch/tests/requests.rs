// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Cow;

use crate::{
    RequestOptions,
    dispatch::{
        body::PreparedBody,
        outgoing::*,
        params::{list_header, scalar_string},
        redirects::CROSS_ORIGIN_STRIPPED,
        *,
    },
    error::RequestError,
};

#[test]
fn a_json_body_is_replayed() {
    let mut json = PreparedBody::new(RequestBody::json(br#"{"a":1}"#.into())).expect("valid");
    assert!(json.is_replayable());
    assert_eq!(json.content_type(), "application/json");
    assert_eq!(json.declared_length(), None);
    for _ in 0..2 {
        let body = json.next_attempt().expect("it can be sent again");
        assert_eq!(body.as_bytes().expect("bytes"), "{\"a\":1}");
    }
}

#[test]
fn a_form_is_replayed_unless_a_part_streams() {
    let mut form = crate::multipart::Form::with_boundary("B");
    form.file("file", crate::Upload::from_bytes("xyz", "f.bin"));
    let mut buffered = PreparedBody::new(RequestBody::Multipart(form)).expect("valid");
    assert!(buffered.is_replayable());
    assert_eq!(buffered.content_type(), "multipart/form-data; boundary=B");
    assert_eq!(buffered.declared_length(), None);
    let mut sent = || {
        let body = buffered.next_attempt().expect("it can be sent again");
        body.try_into_bytes().expect("bytes")
    };
    let (first, second) = (sent(), sent());
    assert_eq!(first, second);
    assert!(first.ends_with(b"xyz\r\n--B--\r\n"));

    let source = futures_util::stream::iter(vec![Ok::<_, std::io::Error>("xyz")]);
    let mut form = crate::multipart::Form::with_boundary("B");
    form.file(
        "file",
        crate::Upload::from_stream_with_length(source, 3, "f.bin"),
    );
    let mut streamed = PreparedBody::new(RequestBody::Multipart(form)).expect("valid");
    assert!(!streamed.is_replayable());
    assert_eq!(streamed.content_type(), "multipart/form-data; boundary=B");
    assert_eq!(streamed.declared_length(), Some(first.len() as u64));
    assert!(streamed.next_attempt().is_some());
    assert!(streamed.next_attempt().is_none());
}

#[test]
fn credential_headers_are_marked_sensitive_and_others_are_not() {
    let mut map = http::HeaderMap::new();
    for name in CROSS_ORIGIN_STRIPPED {
        set_header(&mut map, &name.to_uppercase(), "secret", false).expect("allowed");
        assert!(map[*name].is_sensitive(), "{name}");
    }
    set_header(&mut map, "x-custom-version", "7", false).expect("allowed");
    set_header(&mut map, "x-gateway-token", "opaque", true).expect("allowed");
    assert!(map["x-gateway-token"].is_sensitive());
    assert!(!map["x-custom-version"].is_sensitive());
    set_header(&mut map, "x-custom-version", "2099-01-01", false).expect("allowed");
    assert_eq!(map.get_all("x-custom-version").iter().count(), 1);
    assert!(set_header(&mut map, "authorization", "line\nbreak", false).is_err());
}

#[test]
fn later_options_replace_earlier_ones() {
    let timeout = std::time::Duration::from_secs(3);
    let older = RequestOptions::new()
        .header("x-a", "1")
        .header("x-b", "1")
        .query("q", "1")
        .query("q", "2")
        .query("p", "1")
        .timeout(timeout)
        .max_retries(5);
    let newer = RequestOptions::new()
        .header("X-B", "2")
        .remove_query("q")
        .max_retries(0);
    let both = older.then(newer);
    let query: Vec<_> = both
        .query
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_deref()))
        .collect();
    assert_eq!(query, [("p", Some("1")), ("q", None)]);
    assert_eq!((both.timeout, both.max_retries), (Some(timeout), Some(0)));
}

#[test]
fn a_param_that_is_empty_zero_false_a_time_or_text_with_a_plus_is_sent() {
    let time = std::time::UNIX_EPOCH + std::time::Duration::from_millis(1_250);
    let request = RequestParts::new(http::Method::GET, "/x")
        .query("empty", "")
        .query("zero", &0)
        .query("no", &false)
        .query("since", &crate::Timestamp::from(time))
        .query("text", &"a+b".to_owned());

    let pairs = request.query.iter();
    let query = encode_query(pairs.map(|(name, value)| (&**name, value.as_str())));

    assert_eq!(
        query,
        "empty=&zero=0&no=false&since=1970-01-01T00%3A00%3A01.250Z&text=a%2Bb"
    );
}

#[test]
fn params_become_query_pairs_headers_and_a_body() {
    let request = RequestParts::new(http::Method::POST, "/x")
        .query("unset", &None::<i64>)
        .query("whole", &5.0)
        .header("x-empty", &Vec::<i64>::new())
        .header("X-Text", "replaced")
        .header("x-text", "t")
        .list_header("x-list", &None::<i64>, "own");
    let query: Vec<_> = request
        .query
        .iter()
        .map(|(name, value)| format!("{name}={value}"))
        .collect();
    assert_eq!(query, ["whole=5"]);
    assert_eq!(
        request.headers,
        [
            ("x-text".into(), "t".to_owned()),
            ("x-list".into(), "own".to_owned())
        ]
    );

    let on = serde_json::json!({ "stream": true });
    let request = request.enable_stream_field("stream");
    assert_eq!(request.json_object().as_ref(), on.as_object());
    assert_eq!(request.stream_field, Some("stream"));
    let request = request
        .json(&serde_json::json!({ "stream": false }))
        .enable_stream_field("stream");
    assert_eq!(request.json_object().as_ref(), on.as_object());
    let request = request.json(&None::<u8>).enable_stream_field("stream");
    assert_eq!(request.json_object().as_ref(), on.as_object());
    assert_eq!(
        request
            .json(&[1])
            .enable_stream_field("stream")
            .json_object(),
        None
    );
    let reserved = serde_json::json!({ "a": { "$serde_json::private::RawValue": "1" } });
    let request = RequestParts::new(http::Method::POST, "/x").json(&reserved);
    assert_eq!(request.json_object().as_ref(), reserved.as_object());
}

#[test]
fn a_header_param_replaces_every_value_of_the_default_header() {
    let mut defaults = http::HeaderMap::new();
    for (name, value) in [("x-a", "1"), ("x-a", "2"), ("x-b", "1"), ("x-b", "2")] {
        defaults.append(name, http::HeaderValue::from_static(value));
    }
    let client = crate::ClientBuilder::for_tests()
        .default_headers(defaults)
        .build_offline();
    let request = RequestParts::new(http::Method::GET, "/x").header("X-A", "param");
    let call = crate::Call::new_unit(&client, request).append_header("x-a", "call");
    let _ = call.with_request(|request| {
        let sent = client.build_request(request, None, client.inner.config.timeout(), 0);
        let headers = sent.expect("valid").headers;
        let lines = |name| headers.get_all(name).iter().collect::<Vec<_>>();
        assert_eq!(lines("x-a"), ["param", "call"]);
        assert_eq!(lines("x-b"), ["1", "2"]);
    });
}

#[test]
fn a_stream_accepts_its_own_type_whatever_the_default_header_lists() {
    let mut defaults = http::HeaderMap::new();
    for value in ["text/plain", "text/csv"] {
        defaults.append("accept", http::HeaderValue::from_static(value));
    }
    let client = crate::ClientBuilder::for_tests()
        .default_headers(defaults)
        .build_offline();
    let call = crate::Call::new_download(&client, RequestParts::new(http::Method::GET, "/x"));
    let _ = call.with_request(|request| {
        let sent = client.build_request(request, None, client.inner.config.timeout(), 0);
        let headers = sent.expect("valid").headers;
        let accepted: Vec<_> = headers.get_all("accept").iter().collect();
        assert_eq!(accepted, ["application/binary"]);
    });
}

#[test]
fn each_value_of_a_header_param_replaces_the_default_header() {
    let client = crate::ClientBuilder::for_tests()
        .default_header("x-a", "client")
        .default_header("x-b", "client")
        .build_offline();
    let mut request = RequestParts::new(http::Method::GET, "/x");
    for (name, value) in [
        ("x-a", "1"),
        ("x-b", "1"),
        ("X-B", "2"),
        ("cookie", "a=1"),
        ("cookie", "b=2"),
    ] {
        request.headers.push((name.into(), value.to_owned()));
    }
    let sent = client.build_request(&request, None, client.inner.config.timeout(), 0);
    let headers = sent.expect("valid").headers;
    let lines = |name| headers.get_all(name).iter().collect::<Vec<_>>();
    assert_eq!(lines("x-a"), ["1"]);
    assert_eq!(lines("x-b"), ["1", "2"]);
    let secret: Vec<_> = lines("cookie").iter().map(|v| v.is_sensitive()).collect();
    assert_eq!(secret, [true, true]);
}

#[test]
fn an_appended_cookie_keeps_every_value_of_a_header_param() {
    let client = crate::ClientBuilder::for_tests().build_offline();
    let mut request = RequestParts::new(http::Method::GET, "/x");
    for value in ["a=1", "b=2"] {
        request.headers.push(("cookie".into(), value.to_owned()));
    }
    request.options = crate::RequestOptions::new().append_header("cookie", "c=3");
    let sent = client.build_request(&request, None, client.inner.config.timeout(), 0);
    let headers = sent.expect("valid").headers;
    let lines: Vec<_> = headers.get_all("cookie").iter().collect();
    assert_eq!(lines, ["a=1; b=2; c=3"]);
}

#[test]
fn query_layers_merge_lowest_first_by_name() {
    let pairs = |items: &[(&str, &str)]| -> Vec<(String, String)> {
        items
            .iter()
            .map(|(n, v)| (n.to_string(), v.to_string()))
            .collect()
    };
    let client = pairs(&[("key", "gw"), ("limit", "50"), ("beta", "client")]);
    let generated = [
        ("beta", "true"),
        ("statuses[]", "running"),
        ("statuses[]", "idle"),
        ("limit", "10"),
    ]
    .map(|(name, value)| (Cow::from(name), value.to_owned()));
    let user: Vec<_> = pairs(&[("statuses[]", "errored"), ("statuses[]", "expired")])
        .into_iter()
        .map(|(name, value)| (name, Some(value)))
        .collect();
    assert_eq!(
        layer_query(&client, &generated, &user),
        [
            // client default survives only where nobody above names it
            ("key", "gw"),
            // the method's own limit beats the client-wide default
            ("beta", "true"),
            ("limit", "10"),
            // every user pair of one name survives; generated ones drop
            ("statuses[]", "errored"),
            ("statuses[]", "expired"),
        ]
    );
    // A name without a value removes, and a later value of that name
    // is sent after all.
    let changes = [
        ("limit".to_string(), None),
        ("key".to_string(), None),
        ("key".to_string(), Some("mine".to_string())),
        ("tag".to_string(), Some("dropped".to_string())),
        ("tag".to_string(), None),
    ];
    assert_eq!(
        layer_query(&client, &generated[..1], &changes),
        [("beta", "true"), ("key", "mine")]
    );
    assert!(layer_query(&[], &[], &[]).is_empty());
}

#[test]
fn an_appended_query_follows_the_existing_one_and_writes_a_space_as_percent_20() {
    for (url, expected) in [
        ("https://host.test/x", "a%20b=c%20d%2Be"),
        ("https://host.test/x?", "a%20b=c%20d%2Be"),
        ("https://host.test/x?own=1+2", "own=1+2&a%20b=c%20d%2Be"),
    ] {
        let mut url = url::Url::parse(url).unwrap();
        append_to_query(&mut url, &encode_query([("a b", "c d+e")]));
        assert_eq!(url.query(), Some(expected));
    }
}

#[test]
fn path_segment_percent_encodes_all_but_pchar() {
    let cases: &[(&str, &str)] = &[
        ("plain-id_1.2~x", "plain-id_1.2~x"),
        ("with space", "with%20space"),
        ("a/b", "a%2Fb"),
        ("q?x=1&y=2", "q%3Fx=1&y=2"),
        ("frag#ment", "frag%23ment"),
        ("100%", "100%25"),
        ("a+b", "a+b"),
        ("semi;colon", "semi;colon"),
        ("user@host:80", "user@host:80"),
        ("!$&'()*+,;=:@", "!$&'()*+,;=:@"),
        ("[a]", "%5Ba%5D"),
        ("\"<>^`{|}\\", "%22%3C%3E%5E%60%7B%7C%7D%5C"),
        ("%2e%2e", "%252e%252e"),
        ("../x", "..%2Fx"),
        ("a;..", "a;.."),
        ("日本", "%E6%97%A5%E6%9C%AC"),
        ("é", "%C3%A9"),
        ("...", "..."),
        (".hidden", ".hidden"),
        ("..x", "..x"),
        ("\n", "%0A"),
    ];
    for (input, encoded) in cases {
        assert_eq!(
            path_segment("id", input).expect("fills the slot").as_str(),
            *encoded,
            "{input:?}"
        );
    }
    for rejected in [
        "", ".", "..", ";", ";x", ".;", ".;x", "..;", "..;x", "..;a;b",
    ] {
        let refused = path_segment("thing_id", rejected).expect_err(rejected);
        assert!(
            matches!(&refused, RequestError::InvalidPathParam { name, .. } if name == "thing_id"),
            "{rejected:?}"
        );
    }
}

#[test]
fn list_header_sends_each_entry_once() {
    assert_eq!(list_header("", "own"), "own");
    assert_eq!(list_header("own", "own"), "own");
    assert_eq!(list_header("b,own,a", "own"), "b,own,a");
    assert_eq!(list_header("b, a,,b", "own,a"), "b,a,own");
}

#[test]
fn scalars_and_lists_are_written_as_strings() {
    assert_eq!(scalar_string("already a string"), "already a string");
    assert_eq!(scalar_string(&String::from("owned")), "owned");
    assert_eq!(
        scalar_string("needs encoding? not here/&"),
        "needs encoding? not here/&"
    );
    assert_eq!(scalar_string(&true), "true");
    assert_eq!(scalar_string(&false), "false");
    assert_eq!(scalar_string(&0_i64), "0");
    assert_eq!(scalar_string(&-12_i64), "-12");
    assert_eq!(scalar_string(&1.5_f64), "1.5");
    assert_eq!(scalar_string(&4.4_f32), "4.4");
    assert_eq!(scalar_string(&f64::NAN), "");
    assert_eq!(scalar_string(&serde_json::json!(["a", "b,c"])), "a,b,c");
    assert_eq!(scalar_string(&vec![1, 2, 3]), "1,2,3");
    assert_eq!(scalar_string(&Vec::<String>::new()), "");
    assert_eq!(scalar_string(&vec![Some(1), None]), "1,null");
    assert_eq!(scalar_string(&serde_json::json!({ "a": 1 })), r#"{"a":1}"#);
    let choice = crate::wire::View::Enum {
        value: "a",
        is_known: true,
    };
    assert_eq!(scalar_string(choice), "a");
}

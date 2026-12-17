// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;
use crate::{
    Nullable,
    dispatch::{ListStyle, ParamStyle},
};

pub(super) fn params_of(name: &str) -> Params {
    serde_json::from_value(json!({ "kind": "params", "name": name })).unwrap()
}

#[test]
fn an_extra_field_wins_until_it_is_removed() {
    let params = || params_of("a");
    let sent = |params: Params| written(&params);
    assert_eq!(sent(params().extra_field("name", "b"))["name"], "b");
    let odd = params().extra_field("name", 5);
    assert_eq!((&odd.name[..], &written(&odd)["name"]), ("a", &json!(5)));
    let mut set_again = odd.remove_field("name");
    assert_eq!(written(&set_again).get("name"), None);
    set_again.name = "c".to_owned();
    assert_eq!(written(&set_again)["name"], "c");
    let other_kind = params().extra_field("kind", "later");
    assert_eq!(written(&other_kind)["kind"], "later");
    let no_kind = other_kind.remove_field("kind");
    assert_eq!(written(&no_kind).get("kind"), None);
    assert_eq!(
        written(&no_kind.extra_field("kind", "params"))["kind"],
        "params"
    );
    let mut nothing = params().extra_field("limit", Value::Null);
    assert_ne!(nothing, params());
    assert_eq!(field(&nothing, "limit"), Some(Value::Null));
    nothing = nothing.remove_field("limit");
    assert_eq!(nothing, params());
    let mut unset = params().extra_field("limit", 1);
    for limit in [Nullable::Unset, Nullable::Null, Nullable::Some(2)] {
        unset.limit = limit;
        assert_eq!(written(&unset)["limit"], 1);
    }
    assert_eq!(unset.rest.unknown_fields()["limit"], 1);
}

#[test]
fn an_extra_field_is_sent_as_it_was_given() {
    #[derive(Clone)]
    struct Noted {
        note: Option<String>,
        circle: Option<Circle>,
        at: Option<Timestamp>,
        rest: Rest,
    }
    object! { request Noted { note: nullable, circle: optional, at: optional } }

    let limit = params_of("a").extra_field("limit", 3.0);
    assert_eq!(written(&limit)["limit"].to_string(), "3.0");
    let noted = read::<Noted>(&json!({}))
        .extra_field("note", Value::Null)
        .extra_field("circle", json!({ "radius": 1.5 }))
        .extra_field("at", "2026-11-01T12:00:00+00:00");
    assert_eq!(
        written(&noted),
        json!({
            "note": null,
            "circle": { "radius": 1.5 },
            "at": "2026-11-01T12:00:00+00:00",
        })
    );
    let at = crate::wire::promote_unknown_fields(noted).at;
    assert_eq!(at, Timestamp::try_from("2026-11-01T12:00:00Z").ok());
}

#[test]
fn an_optional_constant_is_set_and_removed() {
    #[derive(Clone)]
    struct Spot {
        size: Option<i32>,
        rest: Rest,
    }
    object! { request Spot ["sub" = "spot", "extra": optional = "x"] { size: optional } }

    for extra in [json!("x"), json!("y"), json!(5)] {
        let spot = read::<Spot>(&json!({})).extra_field("extra", extra.clone());
        assert_eq!(written(&spot), json!({ "sub": "spot", "extra": extra }));
        assert_eq!(
            written(&spot.remove_field("extra")),
            json!({ "sub": "spot" })
        );
    }
}

#[test]
fn the_order_of_extra_fields_makes_no_difference() {
    let params = || params_of("a");
    assert_eq!(
        params().extra_field("b", 1).extra_field("c", 2),
        params().extra_field("c", 2).extra_field("b", 1)
    );
}

#[test]
fn a_default_reply_is_complete() {
    let mut reply = Reply::default();
    assert_eq!(written(&reply)["count"], 0);
    (reply.light, reply.speed) = (Light::Red, Light::Red);
    crate::wire::validate(reply.view()).unwrap();
}

#[test]
fn a_nullable_field_holds_its_three_states() {
    let read = |json| serde_json::from_str::<Params>(json).unwrap();
    assert_eq!(read(r#"{"name":"a"}"#).limit, Nullable::Unset);
    assert_eq!(read(r#"{"name":"a","limit":1}"#).limit, Nullable::Some(1));
    let mut params = read(r#"{"name":"a","limit":null}"#);
    assert_eq!(params.limit, Nullable::Null);
    assert_eq!(field(&params, "limit"), Some(Value::Null));
    assert_ne!(params, read(r#"{"name":"a"}"#));
    let removed = params.clone().remove_field("limit");
    assert_eq!(removed.limit, Nullable::Unset);
    let null = removed.extra_field("limit", Value::Null);
    assert_eq!(field(&null, "limit"), Some(Value::Null));
    params.limit = Nullable::Unset;
    assert_eq!(field(&params, "limit"), None);
}

#[test]
fn a_conversion_moves_a_null_into_a_nullable_field() {
    #[derive(Clone)]
    struct Reply {
        name: String,
        limit: Option<i64>,
        rest: Rest,
    }
    object! { reply Reply { name: required => String, limit: optional => Option<i64> } }

    let converted = |json| {
        let reply: Reply = read(&json);
        let mut params = params_of(&reply.name);
        params.limit = Nullable::some_or_unset(reply.limit);
        params.rest = reply.rest.convert(Reply::SHAPE, Params::SHAPE);
        let mut params = crate::wire::promote_unknown_fields(params);
        let limit = std::mem::take(&mut params.limit);
        assert_eq!(field(&params, "limit"), None);
        limit
    };
    assert_eq!(converted(json!({ "name": "a" })), Nullable::Unset);
    assert_eq!(
        converted(json!({ "name": "a", "limit": null })),
        Nullable::Null
    );
    assert_eq!(
        converted(json!({ "name": "a", "limit": 1 })),
        Nullable::Some(1)
    );
}

#[test]
fn an_extra_field_takes_the_place_of_a_field_and_a_field_can_be_left_out() {
    let params: Params = serde_json::from_str(r#"{"name":"a"}"#).unwrap();
    let params = params
        .extra_field("name", 5)
        .extra_field("kind", "other")
        .extra_field("b", true);
    assert_eq!(
        written(&params),
        json!({ "kind": "other", "name": 5, "b": true })
    );
    assert_eq!(field(&params, "name"), Some(json!(5)));
    let params = params
        .remove_field("name")
        .remove_field("b")
        .remove_field("kind");
    assert_eq!(written(&params), json!({}));
    assert_eq!(written(&params.extra_field("b", 1)), json!({ "b": 1 }));
    let params: Params = serde_json::from_str(r#"{"name":"a"}"#).unwrap();
    assert_eq!(
        params.clone().remove_field("b").extra_field("b", 1),
        params.extra_field("b", 1)
    );
}

#[test]
fn a_conversion_keeps_received_fields() {
    for (json, expected) in [
        (json!({ "n": 1, "m": 2 }), json!({ "n": 1 })),
        (
            json!({ "n": "x", "m": "y", "later": 1 }),
            json!({ "n": "x", "later": 1 }),
        ),
        (json!({ "m": null }), json!({})),
    ] {
        let pair: Pair = lenient(&json);
        let inner = Inner {
            n: pair.n,
            rest: pair.rest.convert(Pair::SHAPE, Inner::SHAPE),
        };
        assert_eq!(written(&inner), expected);
        assert_eq!(inner, lenient(&expected));
    }
    let pair = read::<Pair>(&json!({ "n": 1 })).remove_field("n");
    let rest = pair.rest.convert(Pair::SHAPE, Inner::SHAPE);
    assert_eq!(written(&Inner { n: pair.n, rest }), json!({}));
}

#[test]
fn a_conversion_keeps_a_received_null_and_drops_an_unset_value() {
    #[derive(Clone)]
    struct Came {
        note: Option<String>,
        rest: Rest,
    }
    object! { reply Came { note: nullable } }
    #[derive(Clone)]
    struct Sent {
        note: Option<String>,
        rest: Rest,
    }
    object! { sent Sent { note: optional.or_null() } }

    for (json, once_unset) in [
        (json!({ "note": null }), json!({ "note": null })),
        (json!({ "note": "x" }), json!({})),
        (json!({}), json!({})),
    ] {
        let came: Came = read(&json);
        let mut sent = crate::wire::promote_unknown_fields(Sent {
            note: came.note,
            rest: came.rest.convert(Came::SHAPE, Sent::SHAPE),
        });
        assert_eq!(written(&sent), json);
        sent.note = None;
        assert_eq!(written(&sent), once_unset);

        let mut changed: Came = read(&json);
        changed.note = Some("y".to_owned());
        let rest = changed.rest.convert(Came::SHAPE, Sent::SHAPE);
        let note = changed.note;
        assert_eq!(written(&Sent { note, rest }), json!({ "note": "y" }));
    }
}

#[test]
fn a_conversion_drops_a_null_that_the_target_does_not_accept() {
    #[derive(Clone)]
    struct Came {
        lit: bool,
        rest: Rest,
    }
    object! { reply Came { lit: required.or("false") } }
    #[derive(Clone)]
    struct Sent {
        lit: Option<bool>,
        rest: Rest,
    }
    object! { sent Sent { lit: optional } }

    let came: Came = read(&json!({ "lit": null }));
    let sent = Sent {
        lit: None,
        rest: came.rest.convert(Came::SHAPE, Sent::SHAPE),
    };
    assert_eq!(written(&sent), json!({}));
}

#[test]
fn a_conversion_keeps_a_null_that_the_target_accepts_or_has_no_value_for() {
    #[derive(Clone)]
    struct Came {
        lit: bool,
        name: String,
        rest: Rest,
    }
    object! { reply Came { lit: required.or("false"), name: required } }
    #[derive(Clone)]
    struct Sent {
        lit: Option<bool>,
        name: String,
        rest: Rest,
    }
    object! { sent Sent { lit: optional.or_null(), name: required } }

    let json = json!({ "lit": null, "name": null });
    let came: Came = crate::wire::from_value(json.clone());
    let sent = Sent {
        lit: None,
        name: came.name,
        rest: came.rest.convert(Came::SHAPE, Sent::SHAPE),
    };
    assert_eq!(written(&sent), json);
}

#[test]
fn a_conversion_to_another_kind_keeps_only_shared_fields() {
    #[derive(Clone)]
    struct Ring {
        radius: f64,
        rest: Rest,
    }
    object! { sent Ring ["type" = "ring"] { radius: required } }

    let circle: Circle = lenient(&json!({ "type": "star", "radius": "x", "later": 1 }));
    let ring = Ring {
        radius: circle.radius,
        rest: circle.rest.convert_known(Circle::SHAPE, Ring::SHAPE),
    };
    assert_eq!(written(&ring), json!({ "type": "ring", "radius": "x" }));
}

#[test]
fn a_conversion_keeps_a_received_optional_constant() {
    #[derive(Clone)]
    struct Spot {
        size: Option<i32>,
        rest: Rest,
    }
    object! { sent Spot ["sub" = "spot", "extra": optional = "x"] { size: optional } }

    for (json, expected) in [
        (
            json!({ "extra": "x" }),
            json!({ "sub": "spot", "extra": "x" }),
        ),
        (json!({}), json!({ "sub": "spot" })),
    ] {
        let rest = read::<Dot>(&json).rest.convert(Dot::SHAPE, Spot::SHAPE);
        assert_eq!(written(&Spot { size: None, rest }), expected);
    }
}

#[test]
fn a_conversion_keeps_a_constant_that_only_the_source_requires() {
    #[derive(Clone)]
    struct Spot {
        rest: Rest,
    }
    object! { sent Spot ["type": optional = "nested"] {} }

    let dot = read::<Dot>(&json!({ "type": "nested", "sub": "dot" }));
    let rest = dot.rest.convert(Dot::SHAPE, Spot::SHAPE);
    assert_eq!(written(&Spot { rest }), json!({ "type": "nested" }));
}

#[test]
fn an_optional_reply_records_its_response_ids() {
    let ids = || crate::call::ResponseIds::of(&http::HeaderMap::new());
    let inner: Inner = read(&json!({ "n": 1 }));
    let mut some = Some(inner);
    crate::wire::set_response_ids(&mut some, ids);
    assert!(some.unwrap().rest.response_ids().is_some());
}

#[test]
fn a_union_reply_records_its_response_ids() {
    let ids = || crate::call::ResponseIds::of(&http::HeaderMap::new());
    for (json, is_noted) in [
        (json!({ "type": "circle", "radius": 1.0 }), true),
        (json!({ "type": "nested", "sub": "dot" }), true),
        (json!({ "type": "star" }), false),
    ] {
        let mut shape: Shape = read(&json);
        crate::wire::set_response_ids(&mut shape, ids);
        assert_eq!(
            crate::wire::response_ids(&shape).is_some(),
            is_noted,
            "{json}"
        );
    }
}

#[test]
fn a_failure_to_write_a_field_is_reported() {
    struct RefusesSevens;
    impl std::io::Write for RefusesSevens {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            if bytes.contains(&b'7') {
                return Err(std::io::ErrorKind::BrokenPipe.into());
            }
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let write = |n: i32| serde_json::to_writer(RefusesSevens, &read::<Inner>(&json!({ "n": n })));
    assert!(write(6).is_ok());
    assert!(write(7).unwrap_err().is_io());
}

#[test]
fn debug_hides_secrets_in_free_form_settings_but_not_in_input() {
    #[derive(Clone)]
    struct Free {
        settings: Value,
        input: Value,
        schema: Map<String, Value>,
        env: Map<String, Value>,
        rest: Rest,
    }
    object! { reply Free { settings: required, input: required, schema: required, env: required } }

    let free: Free = read(&json!({
        "settings": {"env": {"API_KEY": "k1"}},
        "input": {"token": "t1"},
        "schema": {"token": "t2"},
        "env": {"API_KEY": "k2"},
    }));
    let text = format!("{free:?}");
    let shown = ["k1", "k2", "t1", "t2"].map(|value| text.contains(value));
    assert_eq!(shown, [false, false, true, true], "{text}");
}

#[test]
fn debug_shows_what_is_set_and_hides_secrets() {
    let mut json = with("count", None);
    json["later"] = json!(1);
    let text = format!("{:?}", lenient::<Reply>(&json));
    assert!(
        text.starts_with("Reply { count: 0, note: None, inner: Inner { n: 1 }, light: Red"),
        "{text}"
    );
    assert!(text.contains(r#"at: 2026-01-01T00:00:00Z, token: REDACTED, invalid_fields: ["count"], extra_fields: {"later": Number(1)} }"#), "{text}");
    let mut params: Params = serde_json::from_str(r#"{"name":"a","limit":null}"#).unwrap();
    params.header = Some("h".to_owned());
    assert_eq!(
        format!("{params:?}"),
        r#"Params { name: "a", limit: Null, header: Some("h") }"#
    );
}

#[test]
fn an_enum_compares_with_its_string() {
    assert!(Light::Red == "red" && Light::Red != *"green" && Light::Red != "green".to_owned());
    let blue = read::<Light>(&json!("blue"));
    assert!(blue == "blue" && blue == "blue".to_owned());
    assert_eq!(format!("{blue:?}"), r#"Unknown("blue")"#);
    assert_eq!(written(&blue), "blue");
    assert!(serde_json::from_str::<Light>("5").is_err());
    assert_eq!(size_of::<Option<Light>>(), 2 * size_of::<usize>());
}

#[test]
fn any_string_is_valid_in_an_open_enum() {
    #[derive(Clone, Debug, PartialEq)]
    enum Engine {
        Small,
        Other(crate::types::OtherValue),
    }
    impl Engine {
        fn as_str(&self) -> &str {
            match self {
                Self::Small => "small",
                Self::Other(value) => value.0.as_str(),
            }
        }

        fn known(text: &str) -> Option<Self> {
            (text == "small").then_some(Self::Small)
        }
    }
    crate::wire::string_enum!(open Engine);

    assert_eq!(read::<Engine>(&json!("small")), Engine::Small);
    let next = read::<Engine>(&json!("next"));
    assert_eq!(format!("{next:?}"), r#"Other("next")"#);
    assert!(faulty_field_names(next.view()).is_empty());
}

#[test]
fn a_parse_error_lists_the_first_few_values() {
    let listed = &["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l"];
    let text = crate::error::ParseEnumError::new("z", listed).to_string();
    assert!(text.ends_with(r#""j" and 2 more"#), "{text}");
    let text = crate::error::ParseEnumError::new("b\"lue", &["red", "green"]).to_string();
    assert_eq!(text, r#""b\"lue" is not one of "red", "green""#);
}

#[test]
fn a_whole_number_is_an_integer_however_it_is_written() {
    let exact = read::<Reply>(&with("count", Some(json!(9_007_199_254_740_992.0))));
    assert_eq!(exact.count, 1 << 53);
    let rounded = lenient::<Reply>(&with("count", Some(json!(9_007_199_254_740_994.0))));
    assert_eq!(faulty_field_names(rounded.view()), ["count"]);
    assert_eq!(read::<Reply>(&with("count", Some(json!(-3.0)))).count, -3);
    assert_eq!(
        refusal::<Reply>(&with("count", Some(json!(1e300)))),
        "count: expected an integer, got a number"
    );
    assert_eq!(
        refusal::<Inner>(&json!({ "n": 3_000_000_000_i64 })),
        "n: expected a 32-bit integer, got a number"
    );
}

#[test]
fn a_number_is_read_under_arbitrary_precision_too() {
    let text = r#"{"n":{"$serde_json::private::Number":"7"}}"#;
    assert_eq!(serde_json::from_str::<Inner>(text).unwrap().n, 7);
    assert!(matches!(
        serde_json::from_str(text).unwrap(),
        Loose::Inner(Inner { n: 7, .. })
    ));
    let object = r#"{"$serde_json::private::Number":"7","n":1}"#;
    let read: Inner = serde_json::from_str(object).unwrap();
    assert_eq!((read.n, read.rest.unknown_fields().len()), (1, 1));
}

#[test]
fn a_struct_made_from_a_number_in_object_form_is_empty() {
    let number = json!({ "$serde_json::private::Number": "7" });
    let read: Inner = crate::wire::from_value(number);
    assert_eq!((read.n, read.rest.unknown_fields().len()), (0, 0));
}

#[test]
fn half_of_a_surrogate_pair_is_replaced() {
    for (json, text) in [
        (r#""a\ud83d""#, "a\u{fffd}"),
        (r#""\uDE00b""#, "\u{fffd}b"),
        (r#""\ud83d\ud83d\ude00""#, "\u{fffd}\u{1f600}"),
        (r#""\ud83d\n\ude00é""#, "\u{fffd}\n\u{fffd}é"),
        (r#""\\ud83d \ud83d""#, "\\ud83d \u{fffd}"),
    ] {
        assert_eq!(crate::wire::from_str::<Value>(json).unwrap(), text);
        assert_eq!(crate::wire::parse::<String>(json).unwrap(), text);
    }
    for broken in [
        r#""\ud83d"#,
        r#""\ud83""#,
        r#""\u+83d""#,
        r#""\é""#,
        r#"{"a":"\ud83d""#,
    ] {
        crate::wire::parse::<Value>(broken).unwrap_err();
    }
}

#[test]
fn text_before_a_lone_surrogate_is_read_once() {
    let mut value = <Plain as Wire>::empty();
    crate::wire::fill_from_str(&mut value, r#"{"numbers":[1],"any":"\ud83d"}"#).unwrap();
    assert_eq!(
        written(&value),
        json!({ "numbers": [1], "any": "\u{fffd}" })
    );
}

#[test]
fn the_key_that_serde_json_reserves_is_kept_or_refused() {
    for json in [
        r#"[{"$serde_json::private::RawValue":"1"}]"#,
        r#"[{"$serde_json::private::\u0052awValue":"1"}]"#,
    ] {
        let kept = json!([{ "$serde_json::private::RawValue": "1" }]);
        assert_eq!(crate::wire::from_str::<Value>(json).unwrap(), kept);
        crate::wire::parse::<Value>(json).unwrap_err();
    }
    let replaced = r#"{"a":{"$serde_json::private::RawValue":"1"},"a":1}"#;
    crate::wire::parse::<Value>(replaced).unwrap_err();
    let mentioned = r#"{"RawValue":"$serde_json::private::RawValue \u00e9"}"#;
    crate::wire::parse::<Value>(mentioned).unwrap();
}

#[test]
fn free_json_is_kept_whatever_its_keys() {
    for any in [
        json!({ "$serde_json::private::Number": "x" }),
        json!({ "$serde_json::private::Number": "7", "a": 1 }),
    ] {
        let mut json = plain();
        json["any"] = any;
        assert_eq!(written(&read::<Plain>(&json)), json);
    }
}

#[test]
fn a_type_keeps_the_key_that_serde_json_reserves() {
    let odd = r#"[{"$serde_json::private::RawValue":"1"}]"#;
    for shape in [
        format!(r#"{{"type":"circle","radius":1.5,"later":{odd}}}"#),
        format!(r#"{{"type":"later","later":{odd}}}"#),
    ] {
        let read: Shape = serde_json::from_str(&shape).unwrap();
        let written = serde_json::to_string(&read).unwrap();
        assert!(written.contains(odd), "{written}");
    }
    let text = plain().to_string().replace(r#"[{"c":1}]"#, odd);
    let read: Plain = serde_json::from_str(&text).unwrap();
    assert_eq!(read.any.to_string(), odd);
}

#[test]
fn an_object_may_hold_its_own_type_in_a_box() {
    #[derive(Clone)]
    struct Link {
        n: i32,
        next: Option<Box<Link>>,
        rest: Rest,
    }
    object! { reply Link { n: required, next: optional } }

    let json = json!({ "n": 1, "next": { "n": 2, "later": true } });
    let link: Link = read(&json);
    assert_eq!(written(&link), json);
    assert_eq!(link.next.unwrap().n, 2);
    assert_eq!(
        refusal::<Link>(&json!({ "n": 1, "next": {} })),
        "next.n: missing"
    );
}

#[test]
fn an_object_of_many_fields_remembers_all_of_them() {
    macro_rules! wide {
        ($($field:ident)*) => {
            #[derive(Clone)]
            struct Wide {
                $($field: i64,)*
                last: Option<i64>,
                rest: Rest,
            }

            object! { reply Wide ["type" = "wide"] { $($field: required,)* last: optional } }
        };
    }
    wide! {
        a0 a1 a2 a3 a4 a5 a6 a7 a8 a9 b0 b1 b2 b3 b4 b5 b6 b7 b8 b9 c0 c1 c2 c3 c4 c5 c6 c7 c8 c9
        d0 d1 d2 d3 d4 d5 d6 d7 d8 d9 e0 e1 e2 e3 e4 e5 e6 e7 e8 e9 f0 f1 f2 f3 f4 f5 f6 f7 f8 f9
        g0 g1 g2 g3 g4 g5
    }
    let json = json!({ "type": "wide", "a0": 1, "g3": 2, "g4": 0, "last": null });
    let wide: Wide = lenient(&json);
    assert_eq!(written(&wide), json);
    let invalid = crate::wire::invalid_fields(wide.view());
    assert_eq!((invalid.len(), invalid[62].path()), (63, "g5"));
    assert!(refusal::<Wide>(&json).ends_with("a5: missing; and 58 more"));

    let mut json = written(&Wide::default());
    read::<Wide>(&json);
    json.as_object_mut().unwrap().remove("g5");
    assert_eq!(refusal::<Wide>(&json), "g5: missing");
    let twice: Wide = crate::wire::from_str(r#"{"g3":2,"g3":"x","g4":2,"g4":"x"}"#).unwrap();
    assert_eq!((twice.g3, twice.g4), (0, 0));
}

#[test]
fn a_conversion_drops_the_key_that_the_target_ignores() {
    let inner: Inner = read(&json!({ "n": 1, "stream": true, "later": 1 }));
    let params = Params {
        rest: inner.rest.convert(Inner::SHAPE, Params::SHAPE),
        ..params_of("a")
    };
    assert_eq!(
        written(&params),
        json!({ "kind": "params", "name": "a", "later": 1 })
    );
}

#[test]
fn a_struct_becomes_pairs_in_the_order_of_its_fields() {
    let inside = Shape::Unknown(UnknownVariant::new(json!({ "type": "star" })));
    let circle = Circle {
        radius: 2.0,
        inside: Some(Box::new(inside)),
        rest: Rest::NONE,
    };
    let style = ParamStyle {
        lists: ListStyle::Brackets,
        dots: false,
    };
    let encoded = |circle: &Circle| {
        let mut pairs = Vec::new();
        style.encode("c".into(), circle.view(), &mut pairs);
        let pairs = pairs.iter().map(|(name, text)| format!("{name}={text}"));
        pairs.collect::<Vec<_>>().join("&")
    };
    assert_eq!(
        encoded(&circle),
        "c[type]=circle&c[radius]=2&c[inside][type]=star"
    );
    let circle = circle
        .extra_field("lights", json!(["red", null, true]))
        .extra_field("radius", u64::MAX)
        .remove_field("inside");
    assert_eq!(
        encoded(&circle),
        "c[type]=circle&c[radius]=18446744073709551615&c[lights][]=red&c[lights][]=true"
    );
}

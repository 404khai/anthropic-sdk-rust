// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use wire_derive::{Object, Union};

use super::*;

#[derive(Clone, Object)]
#[wire(both, optional_tag = "pen", constant("kind" = "tool"), optional_constant("shop" = "x"))]
struct Pen {
    #[wire(rename = "Name")]
    name: String,
    #[wire(required)]
    owner: Option<String>,
    note: crate::Nullable<String>,
    #[wire(nullable, lazy)]
    caps: Option<Vec<Inner>>,
    #[wire(default = "2", getter_name = "r#box")]
    size: i64,
    #[wire(only = "1")]
    version: i64,
    #[wire(secret, no_getter)]
    pin: Option<String>,
    #[wire(getter(Unvalidated<Inner>))]
    inner: Inner,
    rest: Rest,
}

#[derive(Clone, Object)]
#[wire(request, ignore = "stream")]
struct Order {
    #[wire(beside, secret)]
    key: Option<String>,
    count: i64,
    rest: Rest,
}

#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, order(Day, Text))]
enum When {
    Text(String),
    Day(Date),
    #[wire("never")]
    Never,
    Unknown(UnknownVariant),
}

#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "kind")]
enum Tool {
    #[wire("tool", "old_tool", getter_name = "pen")]
    Pen(Box<Pen>),
    Unknown(UnknownVariant),
}

impl Tool {
    fn kind(&self) -> &str {
        match self {
            Self::Pen(_) => "tool",
            Self::Unknown(_) => "",
        }
    }
}

#[test]
fn a_struct_has_what_its_attributes_say() {
    let json = json!({
        "kind": "tool",
        "Name": "a",
        "owner": null,
        "caps": [{ "n": 1 }],
        "version": 1,
        "pin": "1234",
        "inner": { "n": 2 },
    });
    let pen: Pen = serde_json::from_value(json.clone()).unwrap();
    assert_eq!((pen.name.as_str(), pen.size), ("a", 2));
    assert!(!format!("{pen:?}").contains("1234"));
    let raw: Unvalidated<Tool> = serde_json::from_value(json.clone()).unwrap();
    let raw = raw.pen().unwrap();
    assert_eq!(raw.caps().unwrap().unwrap()[0].n().unwrap(), 1);
    assert_eq!(raw.r#box().unwrap(), 2);
    assert_eq!(raw.inner().unwrap().n().unwrap(), 2);
    assert_eq!(raw.note().unwrap(), crate::Nullable::Unset);
}

#[test]
fn what_is_beside_or_ignored_is_not_sent() {
    let mut order: Order = serde_json::from_value(json!({ "count": 1, "stream": true })).unwrap();
    order.key = Some("hidden".into());
    assert_eq!(json!(order), json!({ "count": 1 }));
    assert!(!format!("{order:?}").contains("hidden"));
}

#[test]
fn debug_shows_the_size_of_base64_data() {
    #[derive(Clone)]
    struct Image {
        data: String,
        rest: Rest,
    }
    object! { both Image { data: required.base64() => String } }

    let image: Image = serde_json::from_value(json!({ "data": "AAAA" })).unwrap();
    assert_eq!(format!("{image:?}"), "Image { data: <4 bytes of base64> }");
}

#[test]
fn variants_are_tried_in_the_given_order() {
    let read = |text: &str| serde_json::from_value::<When>(json!(text)).unwrap();
    assert!(matches!(read("2026-01-02"), When::Day(_)));
    assert!(matches!(read("soon"), When::Text(_)));
    assert_eq!(read("never"), When::Never);
}

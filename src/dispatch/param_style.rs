// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Cow;

use serde_json::{Number, Value};

use crate::wire::{List, View, widen};

/// How lists and objects are encoded as name-value pairs.
#[derive(Clone, Copy)]
pub(crate) struct ParamStyle {
    pub(crate) lists: ListStyle,
    /// Whether nested names are `a.b` rather than `a[b]`.
    pub(crate) dots: bool,
}

#[derive(Clone, Copy)]
#[allow(dead_code, reason = "the API uses only some of the styles")]
pub(crate) enum ListStyle {
    /// `a=1,2`. Nested lists and objects are encoded as in `Repeat`.
    Comma,
    /// `a=1` and `a=2`.
    Repeat,
    /// `a[]=1` and `a[]=2`.
    Brackets,
    /// `a[0]=1` and `a[1]=2`.
    Indices,
}

pub(super) const QUERY_STYLE: ParamStyle = ParamStyle {
    lists: ListStyle::Brackets,
    dots: false,
};

pub(super) const HEADER_STYLE: ParamStyle = ParamStyle {
    lists: ListStyle::Comma,
    dots: true,
};

pub(crate) const FORM_STYLE: ParamStyle = ParamStyle {
    lists: ListStyle::Brackets,
    dots: false,
};

/// A value as a query, header, path or form holds it.
pub(super) enum Param<'a> {
    Null,
    Text(String),
    List(&'a dyn List),
    Object(View<'a>),
}

impl<'a> From<View<'a>> for Param<'a> {
    fn from(value: View<'a>) -> Self {
        match value {
            View::Unset | View::Null => Self::Null,
            View::Bool(value) => Self::Text(value.to_string()),
            View::Integer(number) => Self::Text(number.to_string()),
            View::F32(number) => widen(number).into(),
            View::F64(number) => number.into(),
            View::Str(text) | View::Enum { value: text, .. } => Self::Text(text.to_owned()),
            View::Timestamp(time) => Self::Text(time.to_string()),
            View::Date(date) => Self::Text(date.to_string()),
            View::Json(json) | View::InvalidEnum(json) | View::Unknown { json, .. } => json.into(),
            View::List(list) => Self::List(list),
            View::JsonObject(_) | View::Map(_) | View::Object(_) => Self::Object(value),
        }
    }
}

/// JSON that the caller gave, for example to `extra_field`.
impl<'a> From<&'a Value> for Param<'a> {
    fn from(json: &'a Value) -> Self {
        match json {
            Value::Null => Self::Null,
            Value::Bool(value) => Self::Text(value.to_string()),
            Value::Number(number) => Self::Text(number_text(number)),
            Value::String(text) => Self::Text(text.clone()),
            Value::Array(items) => Self::List(items),
            Value::Object(members) => Self::Object(View::JsonObject(members)),
        }
    }
}

/// NaN and infinity are null, as in a JSON body.
impl From<f64> for Param<'_> {
    fn from(number: f64) -> Self {
        match Number::from_f64(number) {
            Some(number) => Self::Text(number_text(&number)),
            None => Self::Null,
        }
    }
}

impl ParamStyle {
    /// Appends the pairs for `value` to `to`. A null value adds no pairs.
    pub(crate) fn encode(
        self,
        name: Cow<'static, str>,
        value: View<'_>,
        to: &mut impl Extend<(Cow<'static, str>, String)>,
    ) {
        match value.into() {
            Param::Null => {}
            Param::Text(text) => to.extend([(name, text)]),
            Param::List(list) => self.encode_list(&name, list, to),
            Param::Object(object) => object.for_each_entry(|key, member| {
                let name = if self.dots {
                    format!("{name}.{key}")
                } else {
                    format!("{name}[{key}]")
                };
                self.encode(name.into(), member, to);
            }),
        }
    }

    fn encode_list(
        self,
        name: &str,
        list: &dyn List,
        to: &mut impl Extend<(Cow<'static, str>, String)>,
    ) {
        let (mut joined, mut apart) = (Vec::new(), Vec::new());
        for index in 0..list.len() {
            let item = list.item(index);
            if let ListStyle::Comma = self.lists
                && let Param::Text(text) = item.into()
            {
                joined.push(text);
            } else {
                apart.push((index, item));
            }
        }
        if !joined.is_empty() {
            to.extend([(name.to_owned().into(), joined.join(","))]);
        }
        for (index, item) in apart {
            self.encode(self.item_name(name, index).into(), item, to);
        }
    }

    pub(crate) fn item_name(self, name: &str, index: usize) -> String {
        match self.lists {
            ListStyle::Comma | ListStyle::Repeat => name.to_owned(),
            ListStyle::Brackets => format!("{name}[]"),
            ListStyle::Indices => format!("{name}[{index}]"),
        }
    }
}

/// Formats numbers as JavaScript does: `5` rather than `5.0`, and with an exponent only for
/// magnitudes of 1e21 and above, or below 1e-6.
fn number_text(number: &Number) -> String {
    let text = number.to_string();
    if text.contains('e')
        && let Ok(number) = text.parse::<f64>()
        && (1e-6..1e21).contains(&number.abs())
    {
        return number.to_string();
    }
    text.trim_end_matches(".0").to_owned()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn lists_and_objects_are_encoded_as_pairs() {
        let encoded = |lists, dots, value: Value| {
            let mut pairs = Vec::new();
            ParamStyle { lists, dots }.encode("a".into(), View::Json(&value), &mut pairs);
            pairs
                .into_iter()
                .map(|(name, value)| format!("{name}={value}"))
                .collect::<Vec<_>>()
                .join("&")
        };
        for (lists, list, nested) in [
            (ListStyle::Comma, "a=1,x", "a=1&a[b]=2"),
            (ListStyle::Repeat, "a=1&a=x", "a=1&a[b]=2"),
            (ListStyle::Brackets, "a[]=1&a[]=x", "a[]=1&a[][b]=2"),
            (ListStyle::Indices, "a[0]=1&a[1]=x", "a[0]=1&a[2][b]=2"),
        ] {
            assert_eq!(encoded(lists, false, json!([1, "x"])), list);
            assert_eq!(encoded(lists, false, json!([1, null, { "b": 2 }])), nested);
            assert_eq!(encoded(lists, false, json!([])), "");
        }
        let nested = json!({ "b": { "c": "" }, "d": null });
        assert_eq!(encoded(ListStyle::Repeat, true, nested.clone()), "a.b.c=");
        assert_eq!(encoded(ListStyle::Repeat, false, nested), "a[b][c]=");
        assert_eq!(encoded(ListStyle::Repeat, false, json!(2.0)), "a=2");
        for (number, text) in [
            (1e300, "a=1e+300"),
            (1.7e18, "a=1700000000000000000"),
            (-1e-6, "a=-0.000001"),
            (1e-7, "a=1e-7"),
        ] {
            assert_eq!(encoded(ListStyle::Repeat, false, json!(number)), text);
        }
        assert_eq!(encoded(ListStyle::Repeat, false, json!(true)), "a=true");
    }
}

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Picks the member of a union that a JSON value belongs to.

use std::borrow::Cow;

use serde_json::{Map, Value};

use super::{
    Slot, Union, View, Wire, check,
    fill::{Entries, Fit, ReadResult, fill_entries, rest_of_object},
    node::{JsonType, Node, Scalar},
    shape::{Field, Key, Shape},
    source::{Entry, Replay, fill_node},
};

pub(super) fn fill_union(union: &mut dyn Union, entries: &mut dyn Entries<'_>) -> ReadResult<Fit> {
    match union.shape().tag {
        Some(tag) => fill_tagged(union, tag, entries),
        None => fill_untagged(union, entries),
    }
}

fn fill_untagged(union: &mut dyn Union, entries: &mut dyn Entries<'_>) -> ReadResult<Fit> {
    if let Some(member) = sole_member(union, JsonType::Object)
        && let Some(slot) = union.start(member)
    {
        let fit = fill_entries(slot, entries)?.of_union(union);
        if check::fitness(union.view()).is_none() {
            union.set_unknown(union.view().to_value());
        }
        return Ok(fit);
    }
    let mut buffered = Vec::new();
    while let Some(key) = entries.key()? {
        buffered.push((key, entries.node()?));
    }
    Ok(fill_by_shape(union, Node::Object(buffered)))
}

fn fill_tagged<'de>(
    union: &mut dyn Union,
    tag: &str,
    entries: &mut dyn Entries<'de>,
) -> ReadResult<Fit> {
    // Entries before the tag are buffered. The API tends to write the tag first, so there are few.
    let mut early: Vec<Entry<'de>> = Vec::new();
    while let Some(key) = entries.key()? {
        let node = entries.node()?;
        let is_tag = key == tag;
        if is_tag && let Some(slot) = node.as_str().and_then(|kind| union.start(kind)) {
            let first = node.clone();
            let read = early.into_iter().chain(Some((key, node)));
            let fit = fill_entries(slot, &mut Replay::new(read, Some(entries)))?.of_union(union);
            // If the tag appears more than once, the last value wins.
            if let View::Object(object) = union.view()
                && let Some(last) = object.rest().mismatch(tag)
                && last.json.as_str() != first.as_str()
            {
                let json = union.view().to_value();
                return refill(union, json);
            }
            return Ok(fit);
        }
        early.push((key, node));
        if is_tag {
            break;
        }
    }
    let is_untagged = early.last().is_none_or(|(key, _)| key != tag);
    if is_untagged && let Some(member) = member_without_tag(union, tag, &early) {
        let slot = union
            .start(member)
            .expect("member_without_tag returns a member of the union");
        return fill_entries(slot, &mut Replay::new(early.into_iter(), None));
    }
    let unread = if is_untagged { None } else { Some(entries) };
    let json = rest_of_object(Map::new(), &mut Replay::new(early.into_iter(), unread))?;
    let last = json.get(tag).and_then(Value::as_str);
    // The case where the first tag names no member, but a later duplicate of the tag does.
    if !is_untagged && last.is_some_and(|kind| union.start(kind).is_some()) {
        return refill(union, json.into());
    }
    let is_tagged = last.is_some();
    union.set_unknown(json.into());
    Ok(Fit::partial_if(!is_tagged))
}

/// Fills the union again from a `Value`, which has no duplicate keys.
fn refill(union: &mut dyn Union, json: Value) -> ReadResult<Fit> {
    let fields = match json {
        Value::Object(fields) => fields,
        _ => Map::new(),
    };
    let entries = fields
        .into_iter()
        .map(|(key, value)| (Cow::Owned(key), Node::of(value)));
    fill_union(union, &mut Replay::new(entries, None))
}

/// Finds the member whose tag is optional and whose other constants all match.
fn member_without_tag(
    union: &mut dyn Union,
    tag: &str,
    entries: &[Entry<'_>],
) -> Option<&'static str> {
    let has = |name: &str, value: &str| {
        let found = entries.iter().rfind(|(key, _)| key == name);
        found.is_some_and(|(_, node)| node.as_str() == Some(value))
    };
    union.shape().members.iter().copied().find(|member| {
        let Some(Slot::Object(object)) = union.start(member) else {
            return false;
        };
        let constants = object.shape().constants;
        // Without the tag, only another constant can identify the member.
        constants.len() > 1
            && constants.iter().all(|constant| {
                if constant.name == tag {
                    !constant.required
                } else {
                    has(constant.name, constant.value)
                }
            })
    })
}

pub(crate) fn accepts_array<T: Union + Wire>() -> bool {
    let mut union = T::empty();
    members(&mut union, JsonType::Array).next().is_some()
}

fn accepts(slot: Slot<'_>, kind: JsonType) -> bool {
    match slot {
        Slot::Json(_) => true,
        Slot::Bool(_) => kind == JsonType::Bool,
        Slot::I32(_) | Slot::I64(_) | Slot::F32(_) | Slot::F64(_) => kind == JsonType::Number,
        Slot::String(_)
        | Slot::StringLike(_)
        | Slot::Timestamp(_)
        | Slot::Date(_)
        | Slot::Constant(_) => kind == JsonType::String,
        Slot::List(_) => kind == JsonType::Array,
        Slot::JsonObject(_) | Slot::Map(_) | Slot::Object(_) => kind == JsonType::Object,
        Slot::Option(slot) => kind == JsonType::Null || accepts(slot.start(), kind),
        Slot::Union(union) => match union.shape().tag {
            Some(_) => kind == JsonType::Object,
            None => members(union, kind).next().is_some(),
        },
    }
}

pub(super) fn members(union: &mut dyn Union, kind: JsonType) -> impl Iterator<Item = &'static str> {
    let all = union.shape().members.iter().copied();
    all.filter(move |member| union.start(member).is_some_and(|slot| accepts(slot, kind)))
}

pub(super) fn sole_member(union: &mut dyn Union, kind: JsonType) -> Option<&'static str> {
    let mut members = members(union, kind);
    members.next().filter(|_| members.next().is_none())
}

/// How well an object's constants match a member.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Likelihood {
    Excluded,
    Possible,
    /// All of the member's constants match.
    Certain,
}

fn likelihood(slot: Slot<'_>, entries: &[Entry<'_>]) -> Likelihood {
    let find = |name: &str| {
        entries
            .iter()
            .rfind(|(key, _)| key == name)
            .map(|(_, node)| node)
    };
    match slot {
        Slot::Object(object) => {
            let Shape {
                constants, fields, ..
            } = object.shape();
            let differs = |field: &Field| {
                field.only.is_some_and(|only| match find(field.name) {
                    Some(Node::Scalar(Scalar::Bool(given))) => only.parse() != Ok(*given),
                    Some(Node::Scalar(Scalar::Number(given))) => {
                        only.parse().ok() != given.as_f64()
                    }
                    Some(Node::Scalar(Scalar::String(given))) => {
                        serde_json::from_str(only).is_ok_and(|only: String| only != *given)
                    }
                    _ => false,
                })
            };
            if fields.iter().any(differs) {
                return Likelihood::Excluded;
            }
            let mut likelihood = if constants.is_empty() {
                Likelihood::Possible
            } else {
                Likelihood::Certain
            };
            for constant in *constants {
                match find(constant.name) {
                    Some(node) if node.as_str() == Some(constant.value) => {}
                    None | Some(Node::Scalar(Scalar::Null)) if !constant.required => {
                        likelihood = Likelihood::Possible;
                    }
                    _ => return Likelihood::Excluded,
                }
            }
            likelihood
        }
        Slot::Union(union) => {
            let shape = union.shape();
            if let Some(tag) = shape.tag {
                let kind = find(tag).and_then(Node::as_str);
                let is_known = kind.is_some_and(|kind| union.start(kind).is_some());
                return if is_known {
                    Likelihood::Certain
                } else {
                    Likelihood::Excluded
                };
            }
            let mut best = Likelihood::Excluded;
            for member in shape.members {
                if union
                    .start(member)
                    .is_some_and(|slot| accepts(slot, JsonType::Object))
                    && let Some(slot) = union.start(member)
                {
                    best = best.max(likelihood(slot, entries));
                }
            }
            best
        }
        Slot::Option(slot) => likelihood(slot.start(), entries),
        _ => Likelihood::Possible,
    }
}

/// Returns a key of the object that could be another member's tag. The key has a string value, is
/// a constant or tag of another member, and is not a constant of `member`.
fn foreign_tag(union: &mut dyn Union, member: &str, entries: &[Entry<'_>]) -> Option<&'static str> {
    let Some(Slot::Object(object)) = union.start(member) else {
        return None;
    };
    let own = object.shape();
    let is_foreign = |name: &&str| {
        !matches!(own.find(name, 0), Key::Constant(_))
            && entries
                .iter()
                .any(|(key, node)| key == name && node.as_str().is_some())
    };
    let members = union.shape().members;
    members.iter().find_map(|other| match union.start(other)? {
        Slot::Object(object) => {
            let constants = object.shape().constants.iter();
            constants.map(|constant| constant.name).find(is_foreign)
        }
        Slot::Union(inner) => inner.shape().tag.filter(is_foreign),
        _ => None,
    })
}

/// Whether the object is invalid as the chosen member, and its value for the key `tag` is not one
/// that the member lists. Such an object is treated as a variant that the API added later.
fn is_newer_kind(view: View<'_>, tag: &str) -> bool {
    let View::Object(object) = view else {
        return false;
    };
    let is_listed = match object.shape().find(tag, 0) {
        Key::Field(index) => {
            object.with_fields(|fields, _| check::validate_known(fields[index].view()).is_ok())
        }
        _ => false,
    };
    !is_listed && !check::faulty_field_names(view).is_empty()
}

/// Picks the member by its constants, then by [`Fitness`](check::Fitness), then by
/// declaration order.
pub(super) fn fill_by_shape(union: &mut dyn Union, node: Node<'_>) -> Fit {
    let shape = union.shape();
    let kind = node.json_type();
    let likelihood_of = |union: &mut dyn Union, member: &str| {
        if shape.tag.is_some() || !union.start(member).is_some_and(|slot| accepts(slot, kind)) {
            return Likelihood::Excluded;
        }
        match (&node, union.start(member)) {
            (Node::Object(entries), Some(slot)) => likelihood(slot, entries),
            _ => Likelihood::Possible,
        }
    };
    let mut strongest = Likelihood::Excluded;
    let mut first = "";
    let mut count = 0;
    for member in shape.members {
        let likelihood = likelihood_of(union, member);
        if likelihood > strongest {
            (strongest, first, count) = (likelihood, member, 1);
        } else if likelihood == strongest {
            count += 1;
        }
    }
    let chosen = match (strongest, count) {
        (Likelihood::Excluded, _) => None,
        (_, 1) => Some(first),
        _ => {
            let mut best = None;
            for member in shape.members {
                if likelihood_of(union, member) == strongest
                    && let Some(slot) = union.start(member)
                    && !matches!(fill_node(slot, node.clone()), Fit::Mismatch(_))
                    && let Some(fitness) = check::fitness(union.view())
                    && (strongest == Likelihood::Certain || fitness.is_enough())
                    && best.is_none_or(|(other, _)| fitness > other)
                {
                    best = Some((fitness, *member));
                }
            }
            best.map(|(_, member)| member)
        }
    };
    let tagged = match (&node, chosen) {
        (Node::Object(entries), Some(member)) if strongest == Likelihood::Possible => {
            foreign_tag(union, member, entries).map(|tag| (tag, node.clone()))
        }
        _ => None,
    };
    let Some(slot) = chosen.and_then(|member| union.start(member)) else {
        union.set_unknown(node.into_value());
        return Fit::partial_if(kind != JsonType::Object);
    };
    let fit = fill_node(slot, node).of_union(union);
    if let Some((tag, node)) = tagged
        && is_newer_kind(union.view(), tag)
    {
        union.set_unknown(node.into_value());
        return Fit::Exact;
    }
    // If a nested union is `Unknown`, this union becomes `Unknown`.
    if let View::Unknown { json, .. } = union.view() {
        union.set_unknown(json.clone());
    }
    fit
}

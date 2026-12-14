// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The inputs that a [`Slot`] is filled from: a serde deserializer, or a buffered [`Node`].

use std::{borrow::Cow, fmt};

use serde::de::{Deserialize, DeserializeSeed, Deserializer, Error, MapAccess, SeqAccess, Visitor};
use serde_json::Value;

use super::{
    List, Slot,
    fill::{Aborted, Entries, Fit, Items, ReadResult, fill_array, fill_entries, fill_scalar},
    node::{self, NUMBER_KEY, Node, Scalar},
};

pub(super) fn fill_node(slot: Slot<'_>, node: Node<'_>) -> Fit {
    let read = match node {
        Node::Scalar(value) => Ok(fill_scalar(slot, value)),
        Node::Array(items) => fill_array(slot, &mut items.into_iter()),
        Node::Object(entries) => fill_entries(slot, &mut Replay::new(entries.into_iter(), None)),
    };
    read.unwrap_or_else(|Aborted| unreachable!("a buffered node cannot fail to read"))
}

impl<'de> Items<'de> for std::vec::IntoIter<Node<'de>> {
    fn fill(&mut self, list: &mut dyn List) -> ReadResult<Option<Fit>> {
        Ok(self.next().map(|node| fill_node(list.push_empty(), node)))
    }

    fn node(&mut self) -> ReadResult<Option<Node<'de>>> {
        Ok(self.next())
    }

    fn value(&mut self) -> ReadResult<Option<Value>> {
        Ok(self.next().map(Node::into_value))
    }
}

pub(super) type Entry<'de> = (Cow<'de, str>, Node<'de>);

/// An object's buffered entries, followed by its unread ones.
pub(super) struct Replay<'a, 'de, I> {
    read: I,
    value: Option<Node<'de>>,
    unread: Option<&'a mut dyn Entries<'de>>,
}

impl<'a, 'de, I> Replay<'a, 'de, I> {
    pub(super) fn new(read: I, unread: Option<&'a mut dyn Entries<'de>>) -> Self {
        Self {
            read,
            value: None,
            unread,
        }
    }

    fn take<T>(
        &mut self,
        read: impl FnOnce(Node<'de>) -> T,
        unread: impl FnOnce(&mut dyn Entries<'de>) -> ReadResult<T>,
    ) -> ReadResult<T> {
        match (self.value.take(), &mut self.unread) {
            (Some(node), _) => Ok(read(node)),
            (None, Some(entries)) => unread(*entries),
            (None, None) => unreachable!("a value was read before its key"),
        }
    }
}

impl<'de, I: Iterator<Item = Entry<'de>>> Entries<'de> for Replay<'_, 'de, I> {
    fn key(&mut self) -> ReadResult<Option<Cow<'de, str>>> {
        match (self.read.next(), &mut self.unread) {
            (Some((key, node)), _) => {
                self.value = Some(node);
                Ok(Some(key))
            }
            (None, Some(entries)) => entries.key(),
            (None, None) => Ok(None),
        }
    }

    fn fill(&mut self, slot: Slot<'_>) -> ReadResult<Fit> {
        match (self.value.take(), &mut self.unread) {
            (Some(node), _) => Ok(fill_node(slot, node)),
            (None, Some(entries)) => entries.fill(slot),
            (None, None) => unreachable!("a value was read before its key"),
        }
    }

    fn node(&mut self) -> ReadResult<Node<'de>> {
        self.take(|node| node, |entries| entries.node())
    }

    fn value(&mut self) -> ReadResult<Value> {
        self.take(Node::into_value, |entries| entries.value())
    }
}

/// One serde seed and visitor for all types, so that the code is compiled once per data format
/// instead of once per type.
pub(super) struct Fill<'a>(pub(super) Slot<'a>);

impl<'de> DeserializeSeed<'de> for Fill<'_> {
    type Value = Fit;

    fn deserialize<D: Deserializer<'de>>(self, from: D) -> Result<Fit, D::Error> {
        match self.0 {
            Slot::Json(slot) => *slot = Node::deserialize(from)?.into_value(),
            slot => return from.deserialize_any(Fill(slot)),
        }
        Ok(Fit::Exact)
    }
}

struct Push<'a>(&'a mut dyn List);

impl<'de> DeserializeSeed<'de> for Push<'_> {
    type Value = Fit;

    fn deserialize<D: Deserializer<'de>>(self, from: D) -> Result<Fit, D::Error> {
        Fill(self.0.push_empty()).deserialize(from)
    }
}

impl<'de> Visitor<'de> for Fill<'_> {
    type Value = Fit;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a JSON value")
    }

    fn visit_unit<E>(self) -> Result<Fit, E> {
        Ok(fill_scalar(self.0, Scalar::Null))
    }

    fn visit_none<E>(self) -> Result<Fit, E> {
        Ok(fill_scalar(self.0, Scalar::Null))
    }

    fn visit_some<D: Deserializer<'de>>(self, from: D) -> Result<Fit, D::Error> {
        self.deserialize(from)
    }

    fn visit_bool<E>(self, value: bool) -> Result<Fit, E> {
        Ok(fill_scalar(self.0, Scalar::Bool(value)))
    }

    fn visit_i64<E>(self, value: i64) -> Result<Fit, E> {
        Ok(fill_scalar(self.0, Scalar::Number(value.into())))
    }

    fn visit_u64<E>(self, value: u64) -> Result<Fit, E> {
        Ok(fill_scalar(self.0, Scalar::Number(value.into())))
    }

    fn visit_i128<E: Error>(self, value: i128) -> Result<Fit, E> {
        Ok(fill_scalar(self.0, Scalar::wide(value)))
    }

    fn visit_u128<E: Error>(self, value: u128) -> Result<Fit, E> {
        Ok(fill_scalar(self.0, Scalar::wide(value)))
    }

    fn visit_f64<E>(self, value: f64) -> Result<Fit, E> {
        Ok(fill_scalar(self.0, Scalar::float(value)))
    }

    fn visit_str<E>(self, value: &str) -> Result<Fit, E> {
        Ok(fill_scalar(self.0, Scalar::String(value.into())))
    }

    fn visit_string<E>(self, value: String) -> Result<Fit, E> {
        Ok(fill_scalar(self.0, Scalar::String(value.into())))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, access: A) -> Result<Fit, A::Error> {
        let mut items = Source {
            access,
            first_key: None,
            error: None,
        };
        let read = fill_array(self.0, &mut items);
        items.finish(read)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut access: A) -> Result<Fit, A::Error> {
        let first_key = access.next_key()?.map(|node::Key(key)| key);
        if first_key.as_deref() == Some(NUMBER_KEY) {
            let value: Node<'de> = access.next_value()?;
            let second_key = access.next_key()?.map(|node::Key(key)| key);
            if second_key.is_none()
                && let Some(number) = value.as_str().and_then(|text| text.parse().ok())
            {
                return Ok(fill_scalar(self.0, Scalar::Number(number)));
            }
            let mut rest = Source {
                access,
                first_key: Some(second_key),
                error: None,
            };
            let first = first_key.map(|key| (key, value));
            let read = fill_entries(self.0, &mut Replay::new(first.into_iter(), Some(&mut rest)));
            return rest.finish(read);
        }
        let mut entries = Source {
            access,
            first_key: Some(first_key),
            error: None,
        };
        let read = fill_entries(self.0, &mut entries);
        entries.finish(read)
    }
}

struct Source<'de, A, E> {
    access: A,
    /// A key that was read ahead, which the first call to `key` returns.
    #[allow(
        clippy::option_option,
        reason = "three states: not read ahead, the end of the map, a key"
    )]
    first_key: Option<Option<Cow<'de, str>>>,
    error: Option<E>,
}

impl<A, E: Error> Source<'_, A, E> {
    fn keep<T>(&mut self, read: Result<T, E>) -> ReadResult<T> {
        read.map_err(|error| {
            self.error = Some(error);
            Aborted
        })
    }

    fn finish(self, read: ReadResult<Fit>) -> Result<Fit, E> {
        read.map_err(|Aborted| {
            self.error
                .unwrap_or_else(|| E::custom("the value was not read"))
        })
    }
}

impl<'de, A: SeqAccess<'de>> Items<'de> for Source<'de, A, A::Error> {
    fn fill(&mut self, list: &mut dyn List) -> ReadResult<Option<Fit>> {
        let read = self.access.next_element_seed(Push(list));
        self.keep(read)
    }

    fn node(&mut self) -> ReadResult<Option<Node<'de>>> {
        let read = self.access.next_element();
        self.keep(read)
    }

    fn value(&mut self) -> ReadResult<Option<Value>> {
        Ok(Items::node(self)?.map(Node::into_value))
    }
}

impl<'de, A: MapAccess<'de>> Entries<'de> for Source<'de, A, A::Error> {
    fn key(&mut self) -> ReadResult<Option<Cow<'de, str>>> {
        if let Some(key) = self.first_key.take() {
            return Ok(key);
        }
        let read = self
            .access
            .next_key()
            .map(|key| key.map(|node::Key(key)| key));
        self.keep(read)
    }

    fn fill(&mut self, slot: Slot<'_>) -> ReadResult<Fit> {
        let read = self.access.next_value_seed(Fill(slot));
        self.keep(read)
    }

    fn node(&mut self) -> ReadResult<Node<'de>> {
        let read = self.access.next_value();
        self.keep(read)
    }

    fn value(&mut self) -> ReadResult<Value> {
        Entries::node(self).map(Node::into_value)
    }
}

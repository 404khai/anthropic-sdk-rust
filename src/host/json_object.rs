// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use serde::de::DeserializeOwned;

use crate::transport::Bytes;

/// A JSON object whose members keep their order and their raw text. A parsed value shares the
/// memory of the text that it came from.
#[derive(Default)]
pub(crate) struct JsonObject(Vec<(String, Bytes)>);

impl JsonObject {
    pub(crate) fn parse(json: &Bytes) -> Option<Self> {
        let members = crate::wire::members(std::str::from_utf8(json).ok()?).ok()?;
        let shared = |(name, value): (_, &str)| (name, json.slice_ref(value.as_bytes()));
        Some(Self(members.into_iter().map(shared).collect()))
    }

    pub(crate) fn contains(&self, name: &str) -> bool {
        self.0.iter().any(|(key, _)| key == name)
    }

    /// Returns the member if it exists and deserializes as `T`.
    pub(crate) fn get<T: DeserializeOwned>(&self, name: &str) -> Option<T> {
        let (_, value) = self.0.iter().rfind(|(key, _)| key == name)?;
        crate::wire::parse(std::str::from_utf8(value).ok()?).ok()
    }

    /// Removes the member, and returns it if it deserializes as `T`.
    pub(crate) fn take<T: DeserializeOwned>(&mut self, name: &str) -> Option<T> {
        let value = self.get(name);
        self.0.retain(|(key, _)| key != name);
        value
    }

    /// Appends the member, removing any earlier member with that name.
    pub(crate) fn set(&mut self, name: &str, value: impl Into<serde_json::Value>) {
        self.0.retain(|(key, _)| key != name);
        let value = value.into().to_string();
        self.0.push((name.to_owned(), value.into()));
    }

    /// Appends the member, unless a member with that name exists.
    pub(crate) fn set_default(&mut self, name: &str, value: impl Into<serde_json::Value>) {
        if !self.contains(name) {
            self.set(name, value);
        }
    }

    pub(crate) fn to_vec(&self) -> Vec<u8> {
        let members = self.0.iter();
        let len: usize = members
            .map(|(name, value)| name.len() + value.len() + 4)
            .sum();
        let mut json = Vec::with_capacity(len + 2);
        json.push(b'{');
        for (name, value) in &self.0 {
            if json.len() > 1 {
                json.push(b',');
            }
            serde_json::to_writer(&mut json, name).expect("a string always serializes");
            json.push(b':');
            json.extend_from_slice(value);
        }
        json.push(b'}');
        json
    }
}

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What the tests of messages share.

use serde::de::DeserializeOwned;
use serde_json::Value;

pub use crate::common::{events::*, messages::*};

#[track_caller]
pub fn read<T: DeserializeOwned>(json: &Value) -> T {
    T::deserialize(json).unwrap()
}

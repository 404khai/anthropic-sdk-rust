// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! JSON utilities.

use serde::de::{Deserialize, Deserializer, Error};

use crate::wire::{Wire, from_value};

/// Like `T::deserialize`, but the error names the path of the invalid value.
pub(crate) fn from_json<'de, T, D>(json: D) -> Result<T, D::Error>
where
    T: Deserialize<'de>,
    D: Deserializer<'de>,
{
    serde_path_to_error::deserialize(json).map_err(|error| match error.path().iter().len() {
        0 => error.into_inner(),
        _ => D::Error::custom(error),
    })
}

/// Reads the JSON of one type as another type, so that new fields and kinds carry over.
pub(crate) fn retype<T: Wire>(value: &impl Wire) -> T {
    from_value(value.view().to_value())
}

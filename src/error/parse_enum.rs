// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::fmt;

/// The error returned by an enum's `try_from` for a string that the enum does not list.
///
/// To accept any string, such as a value that is newer than this version of the SDK, call the
/// enum's `from_raw` instead.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub struct ParseEnumError {
    text: String,
    known: &'static [&'static str],
}

impl ParseEnumError {
    pub(crate) fn new(text: &str, known: &'static [&'static str]) -> Self {
        Self {
            text: text.to_owned(),
            known,
        }
    }
}

impl fmt::Display for ParseEnumError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const SHOWN: usize = 10;
        write!(f, "{:?} is not one of ", self.text)?;
        for (index, value) in self.known.iter().take(SHOWN).enumerate() {
            let separator = if index == 0 { "" } else { ", " };
            write!(f, "{separator}{value:?}")?;
        }
        match self.known.len().saturating_sub(SHOWN) {
            0 => Ok(()),
            more => write!(f, " and {more} more"),
        }
    }
}

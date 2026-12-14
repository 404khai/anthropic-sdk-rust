// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{fmt, sync::Arc};

use super::repr::{Detail, SharedError};
use crate::dispatch::{CREDENTIAL_HEADERS, escape_controls};

/// A header name or value that cannot be sent.
#[derive(Clone, Debug)]
pub(crate) struct InvalidHeader {
    name: Option<String>,
    problem: Problem,
    source: Option<SharedError>,
}

#[derive(Clone, Copy, Debug)]
enum Problem {
    Name,
    Value,
    NotUtf8,
}

impl InvalidHeader {
    pub(crate) fn name(name: Option<&str>, source: http::Error) -> Self {
        Self::new(name, Problem::Name).with_source(source)
    }

    pub(crate) fn value(name: &str) -> Self {
        Self::new(Some(name), Problem::Value)
    }

    pub(crate) fn not_utf8(name: &str) -> Self {
        Self::new(Some(name), Problem::NotUtf8)
    }

    pub(crate) fn with_source(mut self, source: http::Error) -> Self {
        self.source = Some(Arc::new(source));
        self
    }

    /// The name is returned only if it is valid, and the value is at fault.
    pub(super) fn into_parts(self) -> (Option<String>, Detail) {
        let mut detail = Detail::new(self.to_string());
        if let Some(source) = self.source {
            detail = detail.caused_by(source);
        }
        let is_valid = !matches!(self.problem, Problem::Name);
        (self.name.filter(|_| is_valid), detail)
    }

    fn new(name: Option<&str>, problem: Problem) -> Self {
        Self {
            name: name.map(str::to_owned),
            problem,
            source: None,
        }
    }
}

impl fmt::Display for InvalidHeader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Some(name) = &self.name else {
            return f.write_str("a header name has a character that HTTP does not allow");
        };
        let is_credential = CREDENTIAL_HEADERS
            .iter()
            .any(|header| header.eq_ignore_ascii_case(name));
        let value = if is_credential {
            "the credential for"
        } else {
            "the value of"
        };
        let name = escape_controls(name.clone());
        match self.problem {
            Problem::Name => write!(f, "`{name}` is not a valid header name"),
            Problem::Value => write!(
                f,
                "{value} the header `{name}` has a character that HTTP does not allow, such as a line break"
            ),
            Problem::NotUtf8 => write!(f, "{value} the header `{name}` is not valid UTF-8"),
        }
    }
}

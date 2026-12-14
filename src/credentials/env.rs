// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The environment variables that authentication reads.

#[cfg(all(test, feature = "test-util"))]
use std::{collections::HashMap, sync::Arc};
use std::{convert::Infallible, ffi::OsString, path::PathBuf};

use super::IdentityToken;
use crate::client::non_blank;

/// Where variables are read from.
#[derive(Clone)]
pub(super) enum Env {
    Process,
    #[cfg(all(test, feature = "test-util"))]
    Fixed(Arc<HashMap<String, String>>),
}

impl Env {
    fn variable(&self, name: &str) -> Option<OsString> {
        match self {
            Self::Process => std::env::var_os(name),
            #[cfg(all(test, feature = "test-util"))]
            Self::Fixed(variables) => variables.get(name).map(Into::into),
        }
    }

    /// Returns the trimmed value. A blank variable counts as unset.
    pub(super) fn text(&self, name: &str) -> Option<String> {
        non_blank(self.variable(name)?.into_string().ok()?)
    }

    /// Returns the value as a path, which need not be valid Unicode.
    pub(super) fn path(&self, name: &str) -> Option<PathBuf> {
        match self.variable(name)?.into_string() {
            Ok(value) => non_blank(value).map(PathBuf::from),
            Err(value) => Some(PathBuf::from(value)),
        }
    }

    /// Returns the source of the identity token that the variables name.
    pub(super) fn identity_token(&self) -> Option<IdentityToken> {
        const VARIABLE: &str = "ANTHROPIC_IDENTITY_TOKEN";

        if let Some(path) = self.path("ANTHROPIC_IDENTITY_TOKEN_FILE") {
            return Some(IdentityToken::file(path));
        }
        self.text(VARIABLE)?;
        let env = self.clone();
        Some(IdentityToken::from_fn(|| async move {
            Ok::<_, Infallible>(env.text(VARIABLE).unwrap_or_default())
        }))
    }
}

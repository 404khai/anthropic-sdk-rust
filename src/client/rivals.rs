// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Precedence among mutually exclusive credentials.

use super::{Builder, Keys, Platform};

impl<P: Platform> Builder<P> {
    pub(super) fn drop_credentials(&mut self) {
        self.drop_found_credentials();
        self.tokens.drop_all();
        self.platform.drop_credentials();
    }

    /// Drops the credentials read by `from_env` or copied by `to_builder`.
    pub(super) fn drop_found_credentials(&mut self) {
        self.found_keys = Keys::default();
        self.tokens.drop_found();
    }

    /// Drops credential headers that were copied or read from the environment. They would otherwise
    /// be sent alongside the credential set in code, or replace it if the header name is the same.
    pub(super) fn drop_copied_credential_header(&mut self) {
        if self.platform.settings().is_none() {
            self.copied_headers.append(&mut self.headers_from_env);
        }
        let is_credential = |name: &str| {
            crate::dispatch::CREDENTIAL_HEADERS
                .iter()
                .any(|credential| credential.eq_ignore_ascii_case(name))
        };
        let copied = &self.copied_headers;
        let appended = &mut self.config.options.appended;
        appended.retain(|(name, value)| {
            !(is_credential(name) && copied.contains(&(name.clone(), Some(value.clone()))))
        });
        let headers = &mut self.config.extra_headers;
        headers.retain(|header| !(is_credential(&header.0) && copied.contains(header)));
    }

    /// Returns the name of the method that set a credential in code, or `None` if no method did.
    /// Fails if several did.
    pub(super) fn credential_in_code(&self) -> Result<Option<&'static str>, crate::ConfigError> {
        let mut setters = self.keys.credentials_set();
        setters.extend(self.tokens.setters());
        if setters.len() > 1 {
            return Err(crate::ConfigError::conflicting_credentials(&setters));
        }
        Ok(setters.pop())
    }

    /// Uses the preferred credential of those that `from_env` read or `to_builder` copied as the
    /// client's credential. Returns `false` if there is none.
    pub(super) fn take_found_credential(&mut self) -> bool {
        if self.found_keys.api_key.is_some() && self.found_keys.auth_token.is_some() {
            static WARNING: std::sync::Once = std::sync::Once::new();
            WARNING.call_once(|| {
                tracing::warn!(
                    target: "anthropic::credentials",
                    "ANTHROPIC_API_KEY and ANTHROPIC_AUTH_TOKEN are both set. Using ANTHROPIC_API_KEY."
                );
            });
        }
        self.tokens.take_found() || self.keys.take_first_credential(&mut self.found_keys)
    }
}

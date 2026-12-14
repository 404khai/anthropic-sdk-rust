// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

/// The headers that can carry a credential.
pub(crate) const CREDENTIAL_HEADERS: &[&str] = &["authorization", "api-key", "x-api-key"];

pub(crate) fn carries_credentials(headers: &http::HeaderMap) -> bool {
    carries(headers, CREDENTIAL_HEADERS)
}

/// Returns `true` if a header listed in `names` has a non-blank value.
pub(super) fn carries(headers: &http::HeaderMap, names: &[&str]) -> bool {
    names
        .iter()
        .filter_map(|name| headers.get(*name))
        .any(|value| !value.as_bytes().trim_ascii().is_empty())
}

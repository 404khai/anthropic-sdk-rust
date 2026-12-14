// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::{CREDENTIAL_HEADERS, carries_credentials};
use crate::client::Client;

impl Client {
    /// Returns `true` if the headers have no credential and the request needs one: the caller did
    /// not call `without_auth` or remove a credential header, and the client is not for a cloud
    /// platform.
    pub(super) fn lacks_credential(
        &self,
        headers: &http::HeaderMap,
        is_removed: impl Fn(&str) -> bool,
    ) -> bool {
        !self.inner.config.auth_omitted
            && !self.has_platform()
            && !carries_credentials(headers)
            && !CREDENTIAL_HEADERS.iter().any(|name| is_removed(name))
    }
}

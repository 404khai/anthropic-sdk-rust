// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{
    client::Client,
    resources::organization::federation::{issuers::Issuers, rules::Rules},
};

/// The `organization.federation.issuers` resource.
pub mod issuers;
/// The `organization.federation.rules` resource.
pub mod rules;

/// The `organization.federation` resource.
///
/// This handle is returned by `client.organization().federation()`.
#[derive(Clone, Debug)]
pub struct Federation {
    pub(crate) client: Client,
}

impl Federation {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `organization.federation.issuers` resource.
    #[must_use]
    #[inline]
    pub fn issuers(&self) -> Issuers {
        Issuers::new(self.client.clone())
    }

    /// Returns a handle to the `organization.federation.rules` resource.
    #[must_use]
    #[inline]
    pub fn rules(&self) -> Rules {
        Rules::new(self.client.clone())
    }
}

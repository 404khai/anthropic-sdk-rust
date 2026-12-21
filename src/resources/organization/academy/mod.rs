// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{client::Client, resources::organization::academy::enrollments::Enrollments};

/// The `organization.academy.enrollments` resource.
pub mod enrollments;

/// The `organization.academy` resource.
///
/// This handle is returned by `client.organization().academy()`.
#[derive(Clone, Debug)]
pub struct Academy {
    pub(crate) client: Client,
}

impl Academy {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `organization.academy.enrollments` resource.
    #[must_use]
    #[inline]
    pub fn enrollments(&self) -> Enrollments {
        Enrollments::new(self.client.clone())
    }
}

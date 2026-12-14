// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{
    client::Client,
    resources::beta::compliance::review::{cases::Cases, items::Items, notices::Notices},
};

/// The `beta.compliance.review.cases` resource.
pub mod cases;
/// The `beta.compliance.review.items` resource.
pub mod items;
/// The `beta.compliance.review.notices` resource.
pub mod notices;

/// The `beta.compliance.review` resource.
///
/// This handle is returned by `client.beta().compliance().review()`.
#[derive(Clone, Debug)]
pub struct Review {
    pub(crate) client: Client,
}

impl Review {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.compliance.review.cases` resource.
    #[must_use]
    #[inline]
    pub fn cases(&self) -> Cases {
        Cases::new(self.client.clone())
    }

    /// Returns a handle to the `beta.compliance.review.notices` resource.
    #[must_use]
    #[inline]
    pub fn notices(&self) -> Notices {
        Notices::new(self.client.clone())
    }

    /// Returns a handle to the `beta.compliance.review.items` resource.
    #[must_use]
    #[inline]
    pub fn items(&self) -> Items {
        Items::new(self.client.clone())
    }
}

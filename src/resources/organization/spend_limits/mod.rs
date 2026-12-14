// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{
    client::Client,
    resources::organization::spend_limits::{
        effective::Effective, increase_requests::IncreaseRequests,
    },
};

/// The `organization.spend_limits.effective` resource.
pub mod effective;
/// The `organization.spend_limits.increase_requests` resource.
pub mod increase_requests;

/// The `organization.spend_limits` resource.
///
/// This handle is returned by `client.organization().spend_limits()`.
#[derive(Clone, Debug)]
pub struct SpendLimits {
    pub(crate) client: Client,
}

impl SpendLimits {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `organization.spend_limits.effective` resource.
    #[must_use]
    #[inline]
    pub fn effective(&self) -> Effective {
        Effective::new(self.client.clone())
    }

    /// Returns a handle to the `organization.spend_limits.increase_requests` resource.
    #[must_use]
    #[inline]
    pub fn increase_requests(&self) -> IncreaseRequests {
        IncreaseRequests::new(self.client.clone())
    }
}

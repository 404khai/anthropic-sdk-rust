// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{
    client::Client,
    resources::beta::bedrock::{agents::Agents, memory_stores::MemoryStores, sessions::Sessions},
};

/// The `beta.bedrock.agents` resource.
#[doc(hidden)]
pub mod agents;
/// The `beta.bedrock.memory_stores` resource.
#[doc(hidden)]
pub mod memory_stores;
/// The `beta.bedrock.sessions` resource.
#[doc(hidden)]
pub mod sessions;

/// The `beta.bedrock` resource.
#[derive(Clone, Debug)]
pub struct Bedrock {
    pub(crate) client: Client,
}

impl Bedrock {
    /// Creates a handle that sends its requests through `client`.
    #[must_use]
    #[inline]
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.bedrock.agents` resource.
    #[must_use]
    #[inline]
    pub fn agents(&self) -> Agents {
        Agents::new(self.client.clone())
    }

    /// Returns a handle to the `beta.bedrock.sessions` resource.
    #[must_use]
    #[inline]
    pub fn sessions(&self) -> Sessions {
        Sessions::new(self.client.clone())
    }

    /// Returns a handle to the `beta.bedrock.memory_stores` resource.
    #[must_use]
    #[inline]
    pub fn memory_stores(&self) -> MemoryStores {
        MemoryStores::new(self.client.clone())
    }
}

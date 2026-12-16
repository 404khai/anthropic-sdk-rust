// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{
    client::Client,
    resources::{
        beta::Beta, files::Files, messages::Messages, models::Models, skills::Skills,
        user_profiles::UserProfiles,
    },
};

impl Client {
    /// Returns a handle to the `messages` resource.
    #[must_use]
    pub fn messages(&self) -> Messages {
        Messages::new(self.clone())
    }

    /// Returns a handle to the `models` resource.
    #[must_use]
    pub fn models(&self) -> Models {
        Models::new(self.clone())
    }

    /// Returns a handle to the `files` resource.
    #[must_use]
    pub fn files(&self) -> Files {
        Files::new(self.clone())
    }

    /// Returns a handle to the `skills` resource.
    #[must_use]
    pub fn skills(&self) -> Skills {
        Skills::new(self.clone())
    }

    /// Returns a handle to the `user_profiles` resource.
    ///
    /// Register the end customers that your platform serves, so each request can name who it's for.
    /// To get started, see the [User profiles guide](https://platform.claude.com/docs/en/manage-claude/user-profiles).
    #[must_use]
    pub fn user_profiles(&self) -> UserProfiles {
        UserProfiles::new(self.clone())
    }

    /// Returns a handle to the `organization` resource.
    #[cfg(feature = "admin")]
    #[must_use]
    pub fn organization(&self) -> crate::resources::organization::Organization {
        crate::resources::organization::Organization::new(self.clone())
    }

    /// Returns a handle to the `beta` resource.
    ///
    /// **Beta:** this covers Anthropic beta features, and may change in a minor release. See the [versioning policy](crate#versioning-and-stability).
    #[must_use]
    pub fn beta(&self) -> Beta {
        Beta::new(self.clone())
    }
}

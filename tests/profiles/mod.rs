// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Profiles, and the logins and workload identities that they describe.

mod environment;
#[cfg(unix)]
mod files;
mod loading;
mod login;
mod workload;

mod fixtures {
    pub use crate::common::{credentials::*, profiles::*};
}

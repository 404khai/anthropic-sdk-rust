// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Fakes and fixtures that several subjects share.
#![allow(
    dead_code,
    reason = "until every set of features uses all of these helpers"
)]

#[cfg(all(feature = "aws", feature = "bedrock"))]
pub mod aws;
pub mod child;
pub mod credentials;
pub mod events;
#[cfg(all(feature = "vertex", feature = "reqwest"))]
pub mod google;
pub mod logs;
pub mod messages;
pub mod mocked;
pub mod platforms;
pub mod profiles;

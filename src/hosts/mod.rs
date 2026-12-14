// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The `Client` type and the API resources of each platform that offers the API.

#![allow(unreachable_pub)]
#![allow(deprecated)] // the API deprecates some of these; the warning is for callers, not for this crate's own uses

pub(crate) mod aws;
pub(crate) mod bedrock;
pub(crate) mod bedrock_mantle;
pub(crate) mod foundry;
pub(crate) mod google_cloud;
pub(crate) mod vertex;

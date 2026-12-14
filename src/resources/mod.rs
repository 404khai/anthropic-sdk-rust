// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The API's methods, one module for each resource.
//!
//! The methods of a resource are on a handle, which you get from the client with a method such as `client.messages()`.
//! Params and response types are in [`crate::types`].
//!
//! Methods accept their params by value or by reference, through [`IntoParams`](crate::IntoParams). Methods
//! whose request body is not JSON, such as uploads, take them only by value.

#![allow(deprecated)] // the API deprecates some of these; the warning is for callers, not for this crate's own uses

/// The `beta` resource.
///
/// **Beta:** this covers Anthropic beta features, and may change in a minor release. See the [versioning policy](crate#versioning-and-stability).
pub mod beta;
/// The `files` resource.
pub mod files;
/// The `messages` resource.
pub mod messages;
/// The `models` resource.
pub mod models;
/// The `organization` resource.
#[cfg(feature = "admin")]
pub mod organization;
/// The `skills` resource.
pub mod skills;
/// Register the end customers that your platform serves, so each request can name who it's for. To get
/// started, see the [User profiles guide](https://platform.claude.com/docs/en/manage-claude/user-profiles).
pub mod user_profiles;

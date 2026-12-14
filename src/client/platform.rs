// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::fmt;

use super::{Client, HostSettings};

/// A service that a client can be built for: the API itself, or a cloud platform that offers it.
///
/// This trait is sealed: it cannot be implemented outside this crate.
#[allow(private_bounds, reason = "sealed")]
pub trait Platform: Sealed + Send + Sync + 'static {
    /// The type of client that the builder's `build` method returns for this platform.
    type Client: Into<Client> + AsRef<Client> + Clone + fmt::Debug + Send + Sync + 'static;
}

/// The [`Platform`] for the API itself. [`ClientBuilder`](crate::ClientBuilder) builds clients for
/// this platform.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct ClaudeApi;

impl Platform for ClaudeApi {
    type Client = Client;
}

pub(crate) trait Sealed: Clone {
    fn settings(&self) -> Option<HostSettings>;

    /// Drops the credentials that were set with the platform's own builder methods.
    #[allow(dead_code, reason = "only `omit_auth` uses it")]
    fn drop_credentials(&mut self) {}

    fn wrap(client: Client) -> Self::Client
    where
        Self: Platform;
}

impl Sealed for ClaudeApi {
    fn settings(&self) -> Option<HostSettings> {
        None
    }

    fn wrap(client: Client) -> Client {
        client
    }
}

impl AsRef<Client> for Client {
    fn as_ref(&self) -> &Client {
        self
    }
}

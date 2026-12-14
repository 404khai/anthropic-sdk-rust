// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Claude Platform on AWS: the Claude API, managed by Anthropic, with AWS authentication and
//! billing.
//!
//! ```no_run
//! use anthropic::platforms::aws::ClientBuilder;
//! use anthropic::types::messages::{MessageCreateParams, MessageParam, Model};
//!
//! # #[cfg(feature = "reqwest")]
//! # async fn run() -> anthropic::Result<()> {
//! let client = ClientBuilder::from_env()
//!     .region("us-east-1")
//!     .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
//!     .build()?;
//!
//! let params = MessageCreateParams::builder()
//!     .model(Model::ClaudeOpus5_5)
//!     .messages([MessageParam::user("Hello, Claude")])
//!     .max_tokens(1024)
//!     .build();
//! let message = client.messages().create(params).await?;
//! # Ok(())
//! # }
//! ```
//!
//! [`Auth`] describes how the client authenticates.
//!
//! The platform supports part of the Admin API, such as workspaces. Call those methods on the
//! underlying `anthropic::Client`, as in `client.as_ref().organization()` (feature `admin`).
//!
//! `Client::from_env` and `ClientBuilder::from_env` read these environment variables for the
//! settings that you do not set on the builder:
//!
//! | Variable | Sets |
//! |---|---|
//! | `AWS_REGION`, `AWS_DEFAULT_REGION` | The region, which can also be set in the AWS profile |
//! | `ANTHROPIC_AWS_WORKSPACE_ID` | The workspace ID |
//! | `ANTHROPIC_AWS_API_KEY` | An API key for Claude Platform on AWS |
//! | `ANTHROPIC_AWS_BASE_URL` | The base URL |

mod host;

use host::workspace_header;

pub use super::aws_auth::Auth;
use super::{Builder, Platform, aws_auth::AwsPlatform};
#[cfg(feature = "reqwest")]
use crate::ConfigError;
pub use crate::hosts::aws::*;

/// Marks the builder for Claude Platform on AWS: [`ClientBuilder`] is `Builder<AwsPlatform<Aws>>`.
#[derive(Clone, Debug, Default)]
pub struct Aws {
    workspace_id: Option<String>,
}

/// A builder for [`Client`].
///
/// It has this platform's own builder methods, and the methods of [`Builder`] that all platforms
/// share, such as `base_url`, `timeout` and `build`.
pub type ClientBuilder = Builder<AwsPlatform<Aws>>;

impl Platform for AwsPlatform<Aws> {
    type Client = Client;
}

impl ClientBuilder {
    /// Sets the workspace ID, which is sent in the `anthropic-workspace-id` header.
    ///
    /// The ID overrides a default header of that name, and a header set for one call overrides the
    /// ID. With `from_env`, `ANTHROPIC_AWS_WORKSPACE_ID` is such a default header, until you set
    /// another or call `clear_default_headers`.
    ///
    /// With neither an ID nor a default header, `build` returns an error, except with
    /// [`Auth::None`]. A blank argument is an error too.
    pub fn workspace_id(mut self, workspace_id: impl Into<String>) -> Self {
        self.platform.service.workspace_id = Some(workspace_id.into().trim().to_owned());
        self
    }
}

impl Client {
    /// Creates a client configured from environment variables.
    ///
    /// It is the same as `ClientBuilder::from_env().build()`.
    ///
    /// # Errors
    ///
    /// Fails if a required setting is missing, or for any reason that [`Builder::build`] fails.
    #[cfg(feature = "reqwest")]
    pub fn from_env() -> Result<Self, ConfigError> {
        ClientBuilder::from_env().build()
    }

    /// Creates a builder that ignores the environment variables in the [module docs](self). It is
    /// the same as [`ClientBuilder::new`](ClientBuilder#method.new).
    pub fn builder() -> ClientBuilder {
        ClientBuilder::new()
    }

    /// Creates a builder with this client's settings, including those read from environment
    /// variables.
    ///
    /// See [`anthropic::Client::to_builder`](crate::Client::to_builder) for what a client built
    /// from it shares with this one.
    pub fn to_builder(&self) -> ClientBuilder {
        self.0.builder_for(AwsPlatform::of(&self.0).clone())
    }

    /// Returns the AWS region, if one was set or found.
    #[must_use]
    pub fn region(&self) -> Option<&str> {
        AwsPlatform::<Aws>::of(&self.0).region()
    }

    /// Returns the workspace ID, or the value of the default header that sets the workspace.
    ///
    /// It can be `None` only if the client was built with [`Auth::None`], or if that header was
    /// removed.
    #[must_use]
    pub fn workspace_id(&self) -> Option<&str> {
        let service = &AwsPlatform::<Aws>::of(&self.0).service;
        let headers = &self.0.inner.config.extra_headers;
        match &service.workspace_id {
            Some(workspace_id) => Some(workspace_id),
            None => workspace_header(headers)?.1.as_deref(),
        }
    }

    /// Returns the key that verifies webhook signatures, if one was set with
    /// [`webhook_key`](Builder::webhook_key) or `ANTHROPIC_WEBHOOK_SIGNING_KEY`.
    #[must_use]
    pub fn webhook_key(&self) -> Option<&str> {
        self.0.webhook_key()
    }
}

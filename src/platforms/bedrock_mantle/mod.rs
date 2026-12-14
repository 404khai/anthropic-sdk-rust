// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Amazon Bedrock, through its Messages API, which accepts requests in the Claude API's format.
//!
//! The module is named after the `bedrock-mantle` host name of that API.
//!
//! ```no_run
//! use anthropic::{
//!     platforms::bedrock_mantle::ClientBuilder,
//!     types::messages::{MessageCreateParams, MessageParam},
//! };
//!
//! # #[cfg(feature = "reqwest")]
//! # async fn run() -> anthropic::Result<()> {
//! let client = ClientBuilder::from_env().region("us-east-1").build()?;
//!
//! let params = MessageCreateParams::builder()
//!     .model("anthropic.claude-opus-5-5")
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
//! For messages and token counts, the client sends the user profile ID in the body as
//! `user_profile_id`, instead of in the `anthropic-user-profile-id` header. If the body already has
//! a `user_profile_id`, the client sends that one.
//!
//! For models before Claude 4.7, Bedrock can reject the client's API version with status 400. Set
//! the `anthropic-version` header to `2023-06-01` for them.
//!
//! `Client::from_env` and `ClientBuilder::from_env` read these environment variables for the
//! settings that you do not set on the builder:
//!
//! | Variable | Sets |
//! |---|---|
//! | `AWS_REGION`, `AWS_DEFAULT_REGION` | The region, which can also be set in the AWS profile |
//! | `AWS_BEARER_TOKEN_BEDROCK`, `ANTHROPIC_AWS_API_KEY` | The API key. If both are set, `AWS_BEARER_TOKEN_BEDROCK` is used |
//! | `ANTHROPIC_BEDROCK_MANTLE_BASE_URL` | The base URL, including the `/anthropic` path |

mod host;

pub use super::aws_auth::Auth;
use super::{Builder, Platform, aws_auth::AwsPlatform};
#[cfg(feature = "reqwest")]
use crate::ConfigError;
pub use crate::hosts::bedrock_mantle::*;

/// Marks the builder for Bedrock's Messages API: [`ClientBuilder`] is `Builder<AwsPlatform<BedrockMantle>>`.
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct BedrockMantle;

/// A builder for [`Client`].
///
/// It has this platform's own builder methods, and the methods of [`Builder`] that all platforms
/// share, such as `base_url`, `timeout` and `build`.
pub type ClientBuilder = Builder<AwsPlatform<BedrockMantle>>;

impl Platform for AwsPlatform<BedrockMantle> {
    type Client = Client;
}

impl Client {
    /// Creates a client with the region and the credentials of an AWS SDK config.
    ///
    /// It is the same as `Client::builder().sdk_config(config).build()`.
    ///
    /// # Errors
    ///
    /// Fails for any reason that [`Builder::build`] fails.
    #[cfg(feature = "reqwest")]
    pub fn new(config: &aws_types::SdkConfig) -> Result<Self, ConfigError> {
        Self::builder().sdk_config(config).build()
    }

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
        AwsPlatform::<BedrockMantle>::of(&self.0).region()
    }
}

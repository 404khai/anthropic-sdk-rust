// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Amazon Bedrock, through its `InvokeModel` API.
//!
//! ```no_run
//! use anthropic::{
//!     platforms::bedrock::ClientBuilder,
//!     types::messages::{MessageCreateParams, MessageParam},
//! };
//!
//! # #[cfg(feature = "reqwest")]
//! # async fn run() -> anthropic::Result<()> {
//! let client = ClientBuilder::from_env().region("us-east-1").build()?;
//!
//! let params = MessageCreateParams::builder()
//!     .model("global.anthropic.claude-sonnet-5-5")
//!     .messages([MessageParam::user("Hello, Claude")])
//!     .max_tokens(1024)
//!     .build();
//! let message = client.messages().create(params).await?;
//! # Ok(())
//! # }
//! ```
//!
//! The model is a Bedrock model ID, or the ID or ARN of an [inference profile]. To count tokens,
//! use a model ID. [`Auth`] describes how the client authenticates.
//!
//! A token count is sent without the user profile ID. If the body of a token count has no
//! `max_tokens`, the client adds one.
//!
//! The client moves the `anthropic-version` and `anthropic-beta` headers into the body, as
//! `anthropic_version` and `anthropic_beta`. It does the same for a [custom request](Client::post)
//! whose body is a JSON object.
//!
//! For models before Claude 4.7, Bedrock can reject the client's API version with status 400. Set
//! the `anthropic-version` header to `bedrock-2023-05-31` for them.
//!
//! If a guardrail blocks a request, Bedrock still responds with status 200, and sets the field
//! `amazon-bedrock-guardrailAction` to `INTERVENED`. To read it, convert the message or
//! each event of a stream into JSON with `serde_json::to_value`.
//!
//! `Client::from_env` and `ClientBuilder::from_env` read these environment variables for the
//! settings that you do not set on the builder:
//!
//! | Variable | Sets |
//! |---|---|
//! | `AWS_REGION`, `AWS_DEFAULT_REGION` | The region, which can also be set in the AWS profile |
//! | `AWS_BEARER_TOKEN_BEDROCK` | A Bedrock API key |
//! | `ANTHROPIC_BEDROCK_BASE_URL` | The base URL |
//!
//! [inference profile]: https://docs.aws.amazon.com/bedrock/latest/userguide/inference-profiles.html

mod event_stream;
mod host;

pub use super::aws_auth::Auth;
use super::{Builder, Platform, aws_auth::AwsPlatform};
#[cfg(feature = "reqwest")]
use crate::ConfigError;
pub use crate::hosts::bedrock::*;

/// Marks the builder for Amazon Bedrock: [`ClientBuilder`] is `Builder<AwsPlatform<Bedrock>>`.
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct Bedrock;

/// A builder for [`Client`].
///
/// It has this platform's own builder methods, and the methods of [`Builder`] that all platforms
/// share, such as `base_url`, `timeout` and `build`.
pub type ClientBuilder = Builder<AwsPlatform<Bedrock>>;

impl Platform for AwsPlatform<Bedrock> {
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
        AwsPlatform::<Bedrock>::of(&self.0).region()
    }
}

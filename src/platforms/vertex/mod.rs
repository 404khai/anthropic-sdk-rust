// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Claude on Google Cloud's Vertex AI.
//!
//! ```no_run
//! use anthropic::{
//!     platforms::vertex::ClientBuilder,
//!     types::messages::{MessageCreateParams, MessageParam},
//! };
//!
//! # #[cfg(feature = "reqwest")]
//! # async fn run() -> anthropic::Result<()> {
//! let client = ClientBuilder::from_env().region("global").project("my-project").build()?;
//!
//! let params = MessageCreateParams::builder()
//!     .model("claude-sonnet-5-5")
//!     .messages([MessageParam::user("Hello")])
//!     .max_tokens(1024)
//!     .build();
//! let message = client.messages().create(params).await?;
//! # Ok(())
//! # }
//! ```
//!
//! Vertex AI supports messages and token counting. Use the model IDs that it lists. [`Auth`] says
//! how requests are authenticated.
//!
//! The client sends the [API version](crate::Client::API_VERSION) of these requests in the body as
//! `anthropic_version`, instead of in the `anthropic-version` header. It does not add
//! `anthropic_version` to a [custom request](Client::post) for another method.
//!
//! Default credentials and `Client::from_env` need the Cargo feature `vertex` or `google-cloud`.
//!
//! `Client::from_env` and `ClientBuilder::from_env` read these environment variables for the
//! settings that you do not set on the builder:
//!
//! | Variable | Sets |
//! |---|---|
//! | `CLOUD_ML_REGION` | The region |
//! | `ANTHROPIC_VERTEX_PROJECT_ID`, `GOOGLE_CLOUD_PROJECT`, `GCLOUD_PROJECT` | The project |
//! | `ANTHROPIC_VERTEX_BASE_URL` | The base URL |
//!
//! The default base URL depends on the region, for example
//! `https://us-east5-aiplatform.googleapis.com/v1`. A custom base URL replaces all of it, so
//! include the `/v1` path.
//!
//! The client removes the trailing `/v1` from the base URL, and adds it back only to message and
//! token counting requests. As a result, [`Client::base_url`] returns the URL without `/v1`, and
//! the path of a [custom request](Client::post) must start with `/v1`.

mod host;

use std::fmt;

pub use super::google::Auth;
use super::{Builder, google::GooglePlatform};
pub use crate::hosts::vertex::*;
use crate::{ConfigError, client::env_var};

/// Marks the builder for Vertex AI: [`ClientBuilder`] is `Builder<GooglePlatform<Vertex>>`.
#[derive(Clone, Default)]
pub struct Vertex {
    region: Option<String>,
    /// The base URL after `/v1` was stripped, or `None` if it did not end in `/v1`.
    stripped_base_url: Option<String>,
}

impl fmt::Debug for Vertex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Vertex")
            .field("region", &self.region)
            .finish_non_exhaustive()
    }
}

/// A builder for [`Client`].
///
/// It has this platform's own builder methods, and the methods of [`Builder`] that all platforms
/// share, such as `base_url`, `timeout` and `build`.
pub type ClientBuilder = Builder<GooglePlatform<Vertex>>;

impl ClientBuilder {
    /// Creates a builder that reads environment variables for any setting that you do not set on
    /// it. The [module docs](self) list the platform's variables. It also reads
    /// `ANTHROPIC_CUSTOM_HEADERS`, `ANTHROPIC_WEBHOOK_SIGNING_KEY` and the
    /// `ANTHROPIC_OPEN_TELEMETRY` variables.
    ///
    /// Without a call to `auth`, the client uses Application Default Credentials. They need the
    /// Cargo feature `vertex` or `google-cloud`, and without it `build` returns an error.
    pub fn from_env() -> Self {
        let service = Vertex {
            region: env_var("CLOUD_ML_REGION"),
            stripped_base_url: None,
        };
        Self::from_variables(
            service,
            "ANTHROPIC_VERTEX_PROJECT_ID",
            "ANTHROPIC_VERTEX_BASE_URL",
        )
    }

    /// Sets the Google Cloud region.
    ///
    /// The value is a single region such as `us-east5`, a multi-region (`us` or `eu`) or `global`.
    /// Single regions serve only Claude Sonnet 4.6 and earlier models.
    /// With `from_env`, the default is the value of `CLOUD_ML_REGION`. `build` returns an
    /// error if there is no region.
    #[doc(alias = "location")]
    pub fn region(mut self, region: impl Into<String>) -> Self {
        self.platform.service.region = Some(region.into().trim().to_owned());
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
    #[cfg(all(feature = "reqwest", any(feature = "google-cloud", feature = "vertex")))]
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
        self.0.builder_for(self.settings().clone())
    }

    /// Returns the Google Cloud region.
    #[must_use]
    pub fn region(&self) -> &str {
        self.settings()
            .service
            .region
            .as_deref()
            .unwrap_or_default()
    }

    fn settings(&self) -> &GooglePlatform<Vertex> {
        self.0
            .platform_extension()
            .expect("a platform client holds its settings")
    }
}

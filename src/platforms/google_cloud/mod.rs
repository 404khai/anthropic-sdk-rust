// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Claude Models on Google Cloud: the Claude API, managed by Anthropic, with Google Cloud
//! authentication and billing. [`Client`] has the methods that Google Cloud supports.
//!
//! ```no_run
//! use anthropic::{
//!     platforms::google_cloud::ClientBuilder,
//!     types::messages::{MessageCreateParams, MessageParam, Model},
//! };
//!
//! # #[cfg(feature = "reqwest")]
//! # async fn run() -> anthropic::Result<()> {
//! let client = ClientBuilder::from_env()
//!     .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
//!     .project("my-project")
//!     .build()?;
//!
//! let params = MessageCreateParams::builder()
//!     .model(Model::ClaudeSonnet5_5)
//!     .messages([MessageParam::user("Hello")])
//!     .max_tokens(1024)
//!     .build();
//! let message = client.messages().create(params).await?;
//! # Ok(())
//! # }
//! ```
//!
//! [`Auth`] says how requests are authenticated.
//!
//! Default credentials and `Client::from_env` need the Cargo feature `vertex` or `google-cloud`.
//!
//! `Client::from_env` and `ClientBuilder::from_env` read these environment variables for the
//! settings that you do not set on the builder:
//!
//! | Variable | Sets |
//! |---|---|
//! | `ANTHROPIC_GOOGLE_CLOUD_WORKSPACE_ID` | The workspace |
//! | `ANTHROPIC_GOOGLE_CLOUD_PROJECT`, `GOOGLE_CLOUD_PROJECT`, `GCLOUD_PROJECT` | The project |
//! | `ANTHROPIC_GOOGLE_CLOUD_LOCATION` | The location |
//! | `ANTHROPIC_GOOGLE_CLOUD_BASE_URL` | The base URL |
//!
//! A custom base URL is used unchanged, whether it comes from the builder or from the environment.
//! The workspace, project and location are then ignored, also if you set them on the builder.
//! Otherwise the client builds the URL of each request from these three settings, and
//! [`Client::base_url`] returns the base URL of the workspace, with `-` for a workspace ID or a
//! project ID that is not set.

mod host;

pub use super::google::Auth;
use super::{Builder, google::GooglePlatform};
pub use crate::hosts::google_cloud::*;
use crate::{ConfigError, client::env_var};

const DEFAULT_LOCATION: &str = "global";

/// Marks the builder for Claude Models on Google Cloud: [`ClientBuilder`] is
/// `Builder<GooglePlatform<GoogleCloud>>`.
#[derive(Clone, Debug, Default)]
pub struct GoogleCloud {
    workspace_id: Option<String>,
    location: Option<String>,
}

/// A builder for [`Client`].
///
/// It has this platform's own builder methods, and the methods of [`Builder`] that all platforms
/// share, such as `base_url`, `timeout` and `build`.
pub type ClientBuilder = Builder<GooglePlatform<GoogleCloud>>;

impl ClientBuilder {
    /// Creates a builder that reads environment variables for any setting that you do not set on
    /// it. The [module docs](self) list the platform's variables. It also reads
    /// `ANTHROPIC_CUSTOM_HEADERS`, `ANTHROPIC_WEBHOOK_SIGNING_KEY` and the
    /// `ANTHROPIC_OPEN_TELEMETRY` variables.
    ///
    /// Without a call to `auth`, the client uses Application Default Credentials. They need the
    /// Cargo feature `vertex` or `google-cloud`, and without it `build` returns an error.
    pub fn from_env() -> Self {
        let service = GoogleCloud {
            workspace_id: env_var("ANTHROPIC_GOOGLE_CLOUD_WORKSPACE_ID"),
            location: env_var("ANTHROPIC_GOOGLE_CLOUD_LOCATION"),
        };
        Self::from_variables(
            service,
            "ANTHROPIC_GOOGLE_CLOUD_PROJECT",
            "ANTHROPIC_GOOGLE_CLOUD_BASE_URL",
        )
    }

    /// Sets the ID of the Anthropic workspace.
    ///
    /// With `from_env`, the default is the value of `ANTHROPIC_GOOGLE_CLOUD_WORKSPACE_ID`.
    ///
    /// Without a workspace ID or a custom base URL, only these calls work:
    ///
    /// - the methods under `organization()`
    /// - the methods under `user_profiles()`
    /// - requests to paths under `/v1/compliance/`
    ///
    /// Other calls fail with
    /// [`RequestError::MissingSetting`](crate::error::RequestError::MissingSetting).
    pub fn workspace_id(mut self, workspace_id: impl Into<String>) -> Self {
        self.platform.service.workspace_id = Some(workspace_id.into().trim().to_owned());
        self
    }

    /// Sets the Google Cloud location.
    ///
    /// The default is `global`. With `from_env`, `ANTHROPIC_GOOGLE_CLOUD_LOCATION`
    /// replaces that default if it is set.
    #[doc(alias = "region")]
    pub fn location(mut self, location: impl Into<String>) -> Self {
        self.platform.service.location = Some(location.into().trim().to_owned());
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

    /// Returns the workspace ID, if one was set.
    #[must_use]
    pub fn workspace_id(&self) -> Option<&str> {
        self.settings().service.workspace_id.as_deref()
    }

    /// Returns the Google Cloud location.
    #[must_use]
    pub fn location(&self) -> &str {
        self.settings()
            .service
            .location
            .as_deref()
            .unwrap_or(DEFAULT_LOCATION)
    }

    /// Returns the key that verifies webhook signatures, if one was set with
    /// [`webhook_key`](Builder::webhook_key) or `ANTHROPIC_WEBHOOK_SIGNING_KEY`.
    #[must_use]
    pub fn webhook_key(&self) -> Option<&str> {
        self.0.webhook_key()
    }

    fn settings(&self) -> &GooglePlatform<GoogleCloud> {
        self.0
            .platform_extension()
            .expect("a platform client holds its settings")
    }
}

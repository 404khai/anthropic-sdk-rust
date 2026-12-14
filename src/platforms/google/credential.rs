// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! How a Google client finds its project and its tokens.

use std::{fmt, sync::OnceLock};

#[cfg(any(feature = "google-cloud", feature = "vertex"))]
use super::library;
use super::{Auth, GooglePlatform};
use crate::{
    Client, ConfigError,
    credentials::AccessToken,
    dispatch::path_segment,
    error::RequestError,
    host::{BuildContext, Request, SentToken},
    platforms::{
        Builder, Platform,
        settings::{EnvSnapshot, blank_credential, segment, setting},
        tokens::Tokens,
    },
};

impl<S> Builder<GooglePlatform<S>>
where
    GooglePlatform<S>: Platform,
{
    /// Takes the names of the platform's own variables for the project and the base URL.
    pub(in crate::platforms) fn from_variables(service: S, project: &str, base_url: &str) -> Self {
        let project = [project, "GOOGLE_CLOUD_PROJECT", "GCLOUD_PROJECT"];
        Self::for_platform(GooglePlatform {
            project: setting(None, &project),
            #[cfg(any(feature = "google-cloud", feature = "vertex"))]
            auth: GoogleAuth::of(Auth::Default),
            #[cfg(not(any(feature = "google-cloud", feature = "vertex")))]
            auth: None,
            env: EnvSnapshot::read(base_url, &[]),
            service,
        })
        .shared_from_env()
    }
}

impl<S> GooglePlatform<S> {
    /// Fails with the message `missing` if no project is set and the client does not look for one.
    pub(in crate::platforms) fn project(
        &self,
        missing: &'static str,
    ) -> Result<Project, ConfigError> {
        match (&self.project, &self.auth) {
            (Some(project), _) => Ok(Project(segment("project", project)?.into())),
            #[cfg(any(feature = "google-cloud", feature = "vertex"))]
            (None, Some(auth)) if auth.source == Source::Default => Ok(Project::default()),
            (None, _) => Err(ConfigError::missing_setting(missing)),
        }
    }

    /// Returns the credential, or `None` if the client sends none.
    pub(in crate::platforms) fn credential(
        &self,
        context: &BuildContext<'_>,
    ) -> Result<Option<GoogleAuth>, ConfigError> {
        match &self.auth {
            _ if context.without_auth => Ok(None),
            Some(GoogleAuth {
                source: Source::AccessToken { is_blank: true },
                ..
            }) => Err(blank_credential()),
            Some(auth) => Ok(Some(auth.clone())),
            None => Err(ConfigError::missing_setting(
                "no credentials were given; call `auth` on the builder (`Auth::None` sends none), or with the Cargo feature `vertex` or `google-cloud`, use `from_env`",
            )),
        }
    }
}

/// The project as a URL path segment. It is empty until a request looks for the default project.
#[derive(Default)]
pub(in crate::platforms) struct Project(OnceLock<String>);

impl Project {
    /// Returns the project, unless a request still has to look for it.
    pub(in crate::platforms) fn known(&self) -> Option<&str> {
        self.0.get().map(String::as_str)
    }

    pub(in crate::platforms) async fn segment(
        &self,
        client: &Client,
    ) -> Result<&str, RequestError> {
        if let Some(project) = self.0.get() {
            return Ok(project);
        }
        let project = default_project(client).await?.ok_or_else(|| {
            RequestError::missing_setting("no project was found; call `project` on the builder")
        })?;
        let segment = path_segment("project", &project)?;
        Ok(self.0.get_or_init(|| segment))
    }
}

#[cfg(any(feature = "google-cloud", feature = "vertex"))]
use library::default_project;

#[cfg(not(any(feature = "google-cloud", feature = "vertex")))]
fn default_project(_: &Client) -> std::future::Ready<Result<Option<String>, RequestError>> {
    std::future::ready(Ok(None))
}

pub(in crate::platforms) const QUOTA_PROJECT: &str = "x-goog-user-project";

/// Marks a token that comes with the quota project of Google's credentials.
#[derive(Clone)]
pub(in crate::platforms) struct HasQuotaProject;

/// Marks a client that does not use that quota project.
#[derive(Clone)]
pub(in crate::platforms) struct IgnoresQuotaProject;

/// The token source of a Google client.
#[derive(Clone)]
pub(in crate::platforms) struct GoogleAuth {
    source: Source,
    tokens: Tokens,
}

#[derive(Clone, PartialEq)]
pub(super) enum Source {
    #[cfg(any(feature = "google-cloud", feature = "vertex"))]
    Default,
    AccessToken {
        is_blank: bool,
    },
    TokenProvider,
}

impl GoogleAuth {
    pub(super) fn new(source: Source, tokens: Tokens) -> Self {
        Self { source, tokens }
    }

    /// Returns `None` for [`Auth::None`].
    pub(super) fn of(auth: Auth) -> Option<Self> {
        Some(match auth {
            Auth::None => return None,
            #[cfg(any(feature = "google-cloud", feature = "vertex"))]
            Auth::Default => {
                let failure = "could not get a token from Google's Application Default Credentials (set them up with `gcloud auth application-default login` or GOOGLE_APPLICATION_CREDENTIALS)";
                let tokens = Tokens::new(library::DefaultCredentials::default(), failure);
                Self::new(Source::Default, tokens)
            }
            Auth::AccessToken(token) => {
                let failure = "the token in `Auth::AccessToken` is invalid";
                let is_blank = token.trim().is_empty();
                let tokens = Tokens::new(AccessToken::new(token), failure);
                Self::new(Source::AccessToken { is_blank }, tokens)
            }
            Auth::TokenProvider(provider) => {
                Self::new(Source::TokenProvider, Tokens::provided(provider))
            }
        })
    }

    /// Adds a token, unless the caller set or removed the `authorization` header.
    pub(in crate::platforms) async fn authorize(
        &self,
        request: &mut Request,
    ) -> Result<(), RequestError> {
        if request.wants_header("authorization") {
            self.tokens.authorize(request).await?;
            if let Source::AccessToken { .. } = self.source {
                // A fixed token cannot be renewed after a 401.
                request.extensions_mut().remove::<SentToken>();
            }
        }
        Ok(())
    }
}

impl fmt::Debug for GoogleAuth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GoogleAuth").finish_non_exhaustive()
    }
}

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! How a Google Cloud client builds the URL of each request.

use std::sync::Arc;

use super::{Client, DEFAULT_LOCATION, GoogleCloud};
use crate::{
    CallError, ConfigError,
    client::{HostSettings, Sealed},
    dispatch::validate_base_url,
    error::RequestError,
    host::{Adapter, BoxFuture, BuildContext, Host, PlatformConfig, Request, SentToken},
    platforms::{
        Platform,
        google::{
            GooglePlatform,
            credential::{
                GoogleAuth, HasQuotaProject, IgnoresQuotaProject, Project, QUOTA_PROJECT,
            },
        },
        settings::{is_under, segment},
    },
};

const ORIGIN: &str = "https://claude.googleapis.com";

impl Platform for GooglePlatform<GoogleCloud> {
    type Client = Client;
}

impl Sealed for GooglePlatform<GoogleCloud> {
    fn settings(&self) -> Option<HostSettings> {
        Some(Arc::new(self.clone()))
    }

    fn drop_credentials(&mut self) {
        self.auth = None;
    }

    fn wrap(client: crate::Client) -> Client {
        Client(client)
    }
}

impl PlatformConfig for GooglePlatform<GoogleCloud> {
    fn label(&self) -> &'static str {
        "Google Cloud"
    }

    fn accepts(&self) -> &'static [&'static str] {
        &[]
    }

    fn authentication(&self) -> &'static str {
        "Google credentials; call `auth` on the platform's own `ClientBuilder`"
    }

    fn resolve(&self, context: &BuildContext<'_>) -> Result<Host, ConfigError> {
        let (base_url, endpoints) = if let Some(base_url) = context.base_url {
            (base_url.to_owned(), None)
        } else if let Some(base_url) = self.env.base_url.as_deref() {
            validate_base_url(base_url, "ANTHROPIC_GOOGLE_CLOUD_BASE_URL")?;
            (base_url.to_owned(), None)
        } else {
            let location = self.service.location.as_deref().unwrap_or(DEFAULT_LOCATION);
            let workspace_id = self.service.workspace_id.as_deref();
            let endpoints = Endpoints {
                project: self.project("no project was given; call `project` or `base_url` on the builder, or set ANTHROPIC_GOOGLE_CLOUD_PROJECT and use `from_env`")?,
                location: segment("location", location)?,
                workspace_id: workspace_id
                    .map(|id| segment("workspace_id", id))
                    .transpose()?,
            };
            let project = endpoints.project.known().unwrap_or("-");
            let owner = format!(
                "workspaces/{}",
                endpoints.workspace_id.as_deref().unwrap_or("-")
            );
            (endpoints.base_url(ORIGIN, project, &owner), Some(endpoints))
        };
        let auth = self.credential(context)?;
        let host = Host::new(
            "google_cloud",
            "AnthropicGoogleCloud",
            base_url,
            self.clone(),
        );
        Ok(host
            .extension(IgnoresQuotaProject)
            .adapter(Gateway { endpoints, auth }))
    }
}

/// The URL-encoded path segments that base URLs are built from.
struct Endpoints {
    project: Project,
    location: String,
    workspace_id: Option<String>,
}

impl Endpoints {
    fn base_url(&self, origin: &str, project: &str, owner: &str) -> String {
        let location = &self.location;
        format!("{origin}/v1/projects/{project}/locations/{location}/{owner}/invoke")
    }

    /// Returns the path of the organization or workspace endpoint that handles `route`.
    fn owner(&self, route: &str) -> Result<String, RequestError> {
        if route.starts_with("/v1/organizations/")
            || route.starts_with("/v1/compliance/")
            || is_under(route, "/v1/user_profiles")
        {
            return Ok("claudeOrganization".to_owned());
        }
        match &self.workspace_id {
            Some(workspace_id) => Ok(format!("workspaces/{workspace_id}")),
            None => Err(RequestError::missing_setting(
                "no workspace ID was given; call `workspace_id` on the builder, or set ANTHROPIC_GOOGLE_CLOUD_WORKSPACE_ID and use `from_env`",
            )),
        }
    }
}

struct Gateway {
    /// `None` if the client has a custom base URL.
    endpoints: Option<Endpoints>,
    auth: Option<GoogleAuth>,
}

impl Adapter for Gateway {
    fn prepare<'a>(&'a self, request: &'a mut Request) -> BoxFuture<'a, Result<(), CallError>> {
        Box::pin(async move {
            self.route(request).await?;
            self.authorize(request).await
        })
    }

    fn authorize<'a>(&'a self, request: &'a mut Request) -> BoxFuture<'a, Result<(), CallError>> {
        Box::pin(async move {
            if let Some(auth) = &self.auth {
                let is_set = request.headers().contains_key(QUOTA_PROJECT);
                auth.authorize(request).await?;
                if !is_set
                    && let Some(SentToken(_, token)) = request.extensions_mut().get()
                    && token.extension::<HasQuotaProject>().is_some()
                {
                    request.headers_mut().remove(QUOTA_PROJECT);
                }
            }
            Ok(())
        })
    }
}

impl Gateway {
    async fn route(&self, request: &mut Request) -> Result<(), RequestError> {
        let Some(endpoints) = &self.endpoints else {
            return Ok(());
        };
        // Middleware may have changed the host or added a path prefix. Both changes are preserved.
        // If the path no longer ends with the base URL's path plus the route, it is not rewritten.
        let base_url = request.client().base_url();
        let url = request.url();
        let Some((prefix, route)) = url
            .path()
            .split_once(&base_url[ORIGIN.len()..])
            .filter(|(_, route)| request.route() == Some(route))
        else {
            return Ok(());
        };
        let front = format!("{}{prefix}", url.origin().ascii_serialization());
        let owner = endpoints.owner(route)?;
        let project = endpoints.project.segment(request.client()).await?;
        request.rebase(&endpoints.base_url(&front, project, &owner))
    }
}

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What differs between the AWS platforms, and how a builder becomes a client.

use std::{fmt, sync::Arc};

use super::AwsPlatform;
use crate::{
    CallError, Client, ConfigError,
    client::{HostSettings, Sealed},
    host::{BuildContext, Host, PlatformConfig, Request, Routes},
    platforms::{Builder, Platform},
    transport::Body,
};

pub(in crate::platforms) trait AwsService:
    Clone + Default + fmt::Debug + Send + Sync + 'static
{
    const SERVICE: &'static Service;

    /// Turns a request of the Claude API into one for the platform.
    fn rewrite(_request: &mut Request) -> impl Future<Output = Result<(), CallError>> + Send {
        async { Ok(()) }
    }

    /// Reads the variables that set default headers.
    fn read_env(builder: Builder<AwsPlatform<Self>>) -> Builder<AwsPlatform<Self>> {
        builder
    }

    fn wrap(client: Client) -> <AwsPlatform<Self> as Platform>::Client
    where
        AwsPlatform<Self>: Platform;

    fn host(platform: &AwsPlatform<Self>, context: &BuildContext<'_>) -> Result<Host, ConfigError>;

    /// Turns a response of the platform into one of the Claude API.
    fn read(_request: &http::Extensions, response: http::Response<Body>) -> http::Response<Body> {
        response
    }
}

pub(in crate::platforms) struct Service {
    pub(in crate::platforms) title: &'static str,
    pub(in crate::platforms) name: &'static str,
    pub(in crate::platforms) product: &'static str,
    pub(in crate::platforms) signing_name: &'static str,
    pub(in crate::platforms) key_variables: &'static [&'static str],
    pub(in crate::platforms) base_url_variable: &'static str,
    pub(in crate::platforms) base_url: fn(&str) -> String,
    pub(in crate::platforms) routes: &'static Routes,
    /// The hint at the end of the error for an unsupported method.
    pub(in crate::platforms) unsupported_hint: &'static str,
}

#[expect(private_bounds, reason = "sealed")]
impl<S: AwsService> AwsPlatform<S> {
    /// Returns the settings that the client was built with.
    pub(in crate::platforms) fn of(client: &Client) -> &Self {
        client
            .platform_extension()
            .expect("a platform client holds its settings")
    }

    pub(in crate::platforms) fn region(&self) -> Option<&str> {
        self.settings.region()
    }

    pub(in crate::platforms) fn resolve_with(
        &self,
        context: &BuildContext<'_>,
        service: S,
    ) -> Result<Host, ConfigError> {
        self.settings.resolve(context, service)
    }
}

impl<S: AwsService> Sealed for AwsPlatform<S> {
    fn settings(&self) -> Option<HostSettings> {
        Some(Arc::new(self.clone()))
    }

    fn drop_credentials(&mut self) {
        self.settings.drop_credentials();
    }

    fn wrap(client: Client) -> <Self as Platform>::Client
    where
        Self: Platform,
    {
        S::wrap(client)
    }
}

impl<S: AwsService> PlatformConfig for AwsPlatform<S> {
    fn label(&self) -> &'static str {
        S::SERVICE.title
    }

    fn accepts(&self) -> &'static [&'static str] {
        &["api_key", "api_key_provider"]
    }

    fn authentication(&self) -> &'static str {
        "AWS credentials or an API key of its own; call `auth` on the platform's own `ClientBuilder`"
    }

    fn drop_credentials(&mut self) {
        self.settings.drop_credentials();
    }

    fn resolve(&self, context: &BuildContext<'_>) -> Result<Host, ConfigError> {
        S::host(self, context)
    }
}

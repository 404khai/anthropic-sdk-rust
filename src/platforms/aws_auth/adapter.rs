// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Turns a request of the Claude API into one for the platform.

use std::marker::PhantomData;

use super::{AwsService, redaction::Secrets, signer::Signer};
use crate::{
    CallError,
    error::RequestError,
    host::{Adapter, BoxFuture, Request},
    platforms::settings::is_under,
    transport::Body,
};

pub(super) enum Authorization {
    /// The adapter adds no credential. Either none is sent, or the client adds the API key from a
    /// provider.
    None,
    Key(String),
    Signature(Signer),
}

pub(super) struct AwsAdapter<S> {
    pub(super) service: PhantomData<S>,
    pub(super) authorization: Authorization,
}

impl<S: AwsService> Adapter for AwsAdapter<S> {
    fn prepare<'a>(&'a self, request: &'a mut Request) -> BoxFuture<'a, Result<(), CallError>> {
        Box::pin(async move {
            if !request.is_rerouted() {
                let route = request.route().unwrap_or_default();
                let hint =
                    if is_under(route, "/v1/organizations") || route.ends_with("/action_urls") {
                        "it is available on the Claude API"
                    } else {
                        S::SERVICE.unsupported_hint
                    };
                S::SERVICE.routes.check(request, S::SERVICE.title, hint)?;
                S::rewrite(request).await?;
                if let Authorization::Signature(signer) = &self.authorization
                    && request.may_be_signed()
                {
                    signer.sign(request).await?;
                }
            }
            let secrets = Secrets::of(request.headers());
            request.extensions_mut().insert(secrets);
            Ok(())
        })
    }

    fn authorize<'a>(&'a self, _request: &'a mut Request) -> BoxFuture<'a, Result<(), CallError>> {
        let message = "the client signs each request, so it has no reusable credential to return";
        Box::pin(std::future::ready(match self.authorization {
            Authorization::Signature(_) => Err(RequestError::unsupported(message).into()),
            _ => Ok(()),
        }))
    }

    fn receive(
        &self,
        extensions: &http::Extensions,
        response: http::Response<Body>,
    ) -> http::Response<Body> {
        let response = match extensions.get::<Secrets>() {
            Some(secrets) => secrets.hide_in_error(response),
            None => response,
        };
        S::read(extensions, response)
    }
}

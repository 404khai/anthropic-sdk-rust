// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The exchange of an identity token for an access token.

use super::WorkloadIdentity;
use crate::{
    Client,
    credentials::{
        AccessToken, Credentials, SignInError, TokenRequest,
        sign_in_error::Detail,
        token_endpoint::{self, Grant},
    },
    transport::BoxError,
};

impl Credentials for WorkloadIdentity {
    async fn token(&self, request: TokenRequest) -> Result<AccessToken, BoxError> {
        Ok(self.cached_or_exchanged(&request).await?)
    }
}

impl WorkloadIdentity {
    pub(super) async fn exchange_with_hints(
        &self,
        client: &Client,
    ) -> Result<AccessToken, SignInError> {
        let request = TokenRequest::new(client);
        let base_url = self.base_url.as_deref().unwrap_or(client.base_url());
        let assertion = self.assertion(request.clone()).await?;
        let mut token = self.send(&request, base_url, &assertion).await;
        if token.as_ref().is_err_and(is_unauthorized) {
            // Retry if the identity token was rotated since it was read.
            if let Ok(rotated) = self.assertion(request.clone()).await
                && rotated != assertion
            {
                token = self.send(&request, base_url, &rotated).await;
            }
        }
        token.map_err(|error| self.with_hints(error))
    }

    async fn assertion(&self, request: TokenRequest) -> Result<String, SignInError> {
        let failure = |detail| SignInError::IdentityToken {
            path: self.identity_token.file.clone(),
            detail,
        };
        let identity = self.identity_token.source.token(request).await;
        let identity = identity.map_err(|error| {
            failure(Detail::of(error)).context("could not get the identity token")
        })?;
        let assertion = identity.value().trim();
        if assertion.is_empty() {
            return Err(failure(Detail::new("the identity token is empty")));
        }
        Ok(assertion.to_owned())
    }

    async fn send(
        &self,
        request: &TokenRequest,
        base_url: &str,
        assertion: &str,
    ) -> Result<AccessToken, SignInError> {
        let grant = Grant::Workload {
            assertion,
            federation_rule_id: &self.federation_rule_id,
            organization_id: &self.organization_id,
            service_account_id: self.service_account_id.as_deref(),
            workspace_id: self.workspace_id.as_deref(),
        };
        let issued = token_endpoint::exchange(request.client(), base_url, &grant).await?;
        Ok(issued.token)
    }

    pub(super) fn with_hints(&self, error: SignInError) -> SignInError {
        if let SignInError::Config { .. } = error {
            return error.hint(match self.base_url {
                Some(_) => "it was set with `WorkloadIdentity::base_url`",
                None => {
                    "it is the client's base URL, and `WorkloadIdentity::base_url` sets another one"
                }
            });
        }
        if !is_unauthorized(&error) {
            return error;
        }
        let mut error = error.hint(
            "check that the federation rule matches the identity token, and that this token was not exchanged before",
        );
        if self.workspace_id.is_none() {
            error = error.hint("if the rule covers several workspaces, set workspace_id");
        }
        error.hint(
            "for details, view your authentication events on the Workload identity page of the Claude Console",
        )
    }
}

pub(super) fn is_unauthorized(error: &SignInError) -> bool {
    error.error_status() == Some(http::StatusCode::UNAUTHORIZED)
}

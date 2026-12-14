// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Signature Version 4 signing.

use std::{error::Error as _, fmt, time::Duration};

use aws_credential_types::{
    Credentials as AwsCredentials,
    provider::{ProvideCredentials, SharedCredentialsProvider, error::CredentialsError},
};
use aws_sigv4::{
    http_request::{SignableBody, SignableRequest, SigningInstructions, SigningSettings, sign},
    sign::v4,
};

use super::{lookup, redaction::SECRET_HEADERS};
use crate::{
    CallError,
    credentials::{AccessToken, Credentials, TokenRequest},
    error::RequestError,
    host::Request,
    platforms::tokens::{Tokens, Transient},
    telemetry::is_trace_header,
    time::now,
    transport::BoxError,
};

/// Caches the credentials of a provider, because the providers of `aws-config` don't cache them.
#[derive(Clone)]
pub(super) struct Keyring(Tokens);

impl Keyring {
    pub(super) fn new(provider: SharedCredentialsProvider) -> Self {
        let failure = "could not get AWS credentials from the credentials provider";
        Self(Tokens::new(Provider::OfCaller(provider), failure))
    }

    /// Credentials that `aws-config` finds, in this profile if there is a name. It looks again when
    /// they are about to expire. To sign in with a role, it needs the region.
    pub(super) fn find(profile: Option<String>, region: &str) -> Self {
        let region = region.to_owned();
        let failure = "could not get AWS credentials (the docs of `Auth` say where the client looks for them, and the logs of the `aws-config` crate can say why it failed)";
        Self(Tokens::new(
            Provider::AwsConfig { profile, region },
            failure,
        ))
    }
}

impl fmt::Debug for Keyring {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Keyring").finish_non_exhaustive()
    }
}

enum Provider {
    OfCaller(SharedCredentialsProvider),
    AwsConfig {
        profile: Option<String>,
        region: String,
    },
}

impl Provider {
    /// Hides a message that can contain a secret. The others name profiles, settings and files.
    fn failure(&self, error: CredentialsError) -> BoxError {
        // An unreachable EC2 metadata server looks the same as having no credentials.
        let (CredentialsError::CredentialsNotLoaded(_) | CredentialsError::InvalidConfiguration(_)) =
            error
        else {
            return Transient::boxed(without_message(error));
        };
        match self {
            Self::OfCaller(_) => without_message(error).into(),
            Self::AwsConfig {
                profile: Some(name),
                ..
            } if error.source().is_none() => {
                let reason = format!("no credentials were found in the AWS profile `{name}`");
                CredentialsError::not_loaded(reason).into()
            }
            Self::AwsConfig { .. } => error.into(),
        }
    }
}

impl Credentials for Provider {
    async fn token(&self, _request: TokenRequest) -> Result<AccessToken, BoxError> {
        let credentials = match self {
            Self::OfCaller(provider) => provider.provide_credentials().await,
            Self::AwsConfig { profile, region } => {
                lookup::credentials(profile.as_deref(), region).await
            }
        };
        let mut credentials = credentials.map_err(|error| self.failure(error))?;
        let keys = [
            ("access key ID", credentials.access_key_id()),
            ("secret access key", credentials.secret_access_key()),
        ];
        if let Some((name, _)) = keys.iter().find(|(_, key)| key.trim().is_empty()) {
            let reason = format!("the AWS credentials have a blank {name}");
            return Err(CredentialsError::invalid_configuration(reason).into());
        }
        if credentials.session_token() == Some("") {
            let (id, secret) = (credentials.access_key_id(), credentials.secret_access_key());
            credentials = AwsCredentials::new(id, secret, None, credentials.expiry(), "");
        }
        // The provider may start a program or read files each time.
        let expiry = credentials.expiry();
        let expiry = expiry.unwrap_or(now() + Duration::from_mins(15));
        let token = AccessToken::new("unused").expires_at(expiry);
        Ok(token.with_extension(credentials))
    }
}

pub(super) struct Signer {
    pub(super) keyring: Keyring,
    pub(super) region: String,
    pub(super) service: &'static str,
}

impl Signer {
    pub(super) async fn sign(&self, request: &mut Request) -> Result<(), CallError> {
        // Read the body first, since credentials can expire while a slow upload is read.
        let body = request.bytes().await?;
        let (lease, _) = self.keyring.0.lease(request.client()).await?;
        let credentials = lease.token.extension::<AwsCredentials>().cloned();
        request.hold_lease(lease);
        request.escape_spaces_in_query();
        let signature = self
            .signature(credentials, request, &body)
            .map_err(|error| {
                RequestError::no_host_token("could not sign the request", error.into())
            })?;
        for (name, value) in signature.headers() {
            request.set_secret_header(name, value)?;
        }
        Ok(())
    }

    fn signature(
        &self,
        credentials: Option<AwsCredentials>,
        request: &Request,
        body: &[u8],
    ) -> Result<SigningInstructions, BoxError> {
        let identity = credentials.ok_or("no credentials")?.into();
        let params = v4::SigningParams::builder()
            .identity(&identity)
            .region(&self.region)
            .name(self.service)
            .time(now())
            .settings(SigningSettings::default())
            .build()?;
        // Proxies remove `connection`, and instrumented HTTP clients change trace headers. Signed
        // values can show in logs and error messages, so credentials are not signed.
        let is_signed = |name: &str| {
            name != "connection" && !is_trace_header(name) && !SECRET_HEADERS.contains(&name)
        };
        let headers = request.headers().iter();
        let headers = headers
            .filter(|(name, _)| is_signed(name.as_str()))
            .filter_map(|(name, value)| Some((name.as_str(), value.to_str().ok()?)));
        let (method, url) = (request.method().as_str(), request.url().as_str());
        let signable = SignableRequest::new(method, url, headers, SignableBody::Bytes(body))?;
        Ok(sign(signable, &params.into())?.into_parts().0)
    }
}

/// Keeps only the kind of the error.
pub(super) fn without_message(error: CredentialsError) -> CredentialsError {
    let hidden = "the provider's message is hidden, because it can contain a secret";
    match error {
        CredentialsError::CredentialsNotLoaded(_) => CredentialsError::not_loaded(hidden),
        CredentialsError::ProviderTimedOut(_) => error,
        CredentialsError::InvalidConfiguration(_) => {
            CredentialsError::invalid_configuration(hidden)
        }
        CredentialsError::ProviderError(_) => CredentialsError::provider_error(hidden),
        _ => CredentialsError::unhandled(hidden),
    }
}

#[cfg(all(test, feature = "test-util", feature = "rt-tokio"))]
mod tests {
    use super::*;
    use crate::{Client, transport::mock::MockHttpClient};

    #[tokio::test]
    async fn credentials_without_an_expiry_are_kept_for_15_minutes() {
        let client = Client::builder().without_auth();
        let client = client.http_client(MockHttpClient::new()).build().unwrap();
        let keys = AwsCredentials::new("id", "secret", None, None, "test");
        let provider = Provider::OfCaller(SharedCredentialsProvider::new(keys));

        let token = provider.token(TokenRequest::new(&client)).await.unwrap();

        let left = token.get_expires_at().unwrap().duration_since(now());
        assert_eq!(left.unwrap().as_secs().div_ceil(60), 15);
    }
}

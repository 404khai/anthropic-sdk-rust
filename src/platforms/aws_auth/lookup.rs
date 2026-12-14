// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Looks up credentials and settings with `aws-config`.

use aws_config::{
    BehaviorVersion, Region,
    default_provider::{credentials::DefaultCredentialsChain, use_fips::use_fips_provider},
    environment::EnvironmentVariableCredentialsProvider,
    meta::region::ProvideRegion,
    profile::{ProfileFileCredentialsProvider, ProfileFileRegionProvider},
    provider_config::ProviderConfig,
    retry::RetryConfig,
};
use aws_credential_types::{
    Credentials,
    provider::{ProvideCredentials, error::CredentialsError},
};
use futures_util::FutureExt;

use super::signer::without_message;
use crate::{ConfigError, client::non_blank};

pub(super) async fn credentials(
    profile: Option<&str>,
    region: &str,
) -> Result<Credentials, CredentialsError> {
    let region = Region::new(region.to_owned());
    let config = ProviderConfig::default().with_region(Some(region.clone()));
    // `None` lets a role's profile decide.
    let use_fips = use_fips_provider(&config)
        .await
        .filter(|use_fips| *use_fips);
    let config = config.with_use_fips(use_fips);
    let provider = ProfileFileCredentialsProvider::builder().configure(&config);
    if let Some(name) = profile {
        let provider = provider.profile_name(name).build();
        return provider.provide_credentials().await;
    }
    // The chain logs why a provider fails. If AWS rejects a role, that can quote a session token, so
    // the chain is asked only if there is no profile to use.
    let variables = EnvironmentVariableCredentialsProvider::new();
    let mut found = variables.provide_credentials().await;
    if let Err(CredentialsError::CredentialsNotLoaded(_)) = found {
        found = provider.build().provide_credentials().await;
    }
    if let Err(CredentialsError::CredentialsNotLoaded(_)) = found {
        let chain = DefaultCredentialsChain::builder().configure(config);
        found = chain
            .region(region)
            .build()
            .await
            .provide_credentials()
            .await;
        // The container's URI can contain a secret.
        if let Err(error @ CredentialsError::InvalidConfiguration(_)) = found {
            return Err(without_message(error));
        }
    }
    found
}

/// Returns the region of this AWS profile, or of the one that `AWS_PROFILE` names.
pub(super) fn region(profile: Option<&str>) -> Result<Option<String>, ConfigError> {
    let mut provider = ProfileFileRegionProvider::builder();
    if let Some(name) = profile {
        provider = provider.profile_name(name);
    }
    let region = now(
        provider.build().region(),
        "the region of the AWS profile could not be read; call `region` on the builder",
    )?;
    Ok(region.and_then(non_blank))
}

pub(super) fn use_fips(profile: Option<&str>) -> Result<Option<bool>, ConfigError> {
    let lookup = async {
        let Some(name) = profile else {
            return use_fips_provider(&ProviderConfig::default()).await;
        };
        // Without these settings, the loader could ask the machine's metadata service for a region,
        // and panics if the profile's `max_attempts` is invalid.
        let loader = aws_config::defaults(BehaviorVersion::latest())
            .profile_name(name)
            .region(Region::from_static("unused"))
            .retry_config(RetryConfig::disabled())
            .no_credentials();
        loader.load().await.use_fips()
    };
    now(
        lookup,
        "the FIPS setting in AWS_USE_FIPS_ENDPOINT or the AWS profile could not be read; call `base_url` on the builder",
    )
}

/// Runs a lookup that only reads variables and files, so it should be ready at once. In a busy task
/// it is ready only if it ignores tokio's budget.
fn now<F: Future>(lookup: F, not_ready: &'static str) -> Result<F::Output, ConfigError> {
    tokio::task::unconstrained(lookup)
        .now_or_never()
        .ok_or_else(|| ConfigError::missing_setting(not_ready))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_lookup_is_ready_in_a_task_that_used_up_its_budget() {
        let (sender, mut receiver) = tokio::sync::mpsc::unbounded_channel();
        for _ in 0..1000 {
            sender.send(()).unwrap();
        }
        while receiver.recv().now_or_never().is_some() {}
        assert!(!receiver.is_empty());

        assert!(now(receiver.recv(), "not ready").is_ok());
    }

    #[test]
    fn a_lookup_that_is_not_ready_is_an_error() {
        let error = now(std::future::pending::<()>(), "not ready").unwrap_err();
        assert!(matches!(error, ConfigError::MissingSetting { .. }));
        assert_eq!(error.to_string(), "not ready");
    }
}

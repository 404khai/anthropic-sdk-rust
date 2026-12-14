// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Finds a [profile](super::profiles) or a [workload identity](WorkloadIdentity) in the
//! environment.

use std::sync::{Arc, Once};

use super::{
    AccessToken, Lookup, ResolvedCredentials, SignInError, TokenCache, WorkloadIdentity,
    env::Env,
    profiles::{
        ConfigDir,
        resolve::{resolve_active, resolve_named},
    },
};
use crate::ConfigError;

/// Appended to the error of a request that has no credential.
pub(crate) const HINT: &str = "; Client::from_env can also use a workload identity or a login saved by the `ant` CLI (`ant auth login`)";

/// The lookup that [`ClientBuilder::from_env`](crate::ClientBuilder::from_env) falls back on
/// when neither `ANTHROPIC_API_KEY` nor `ANTHROPIC_AUTH_TOKEN` is set.
#[allow(clippy::unnecessary_wraps)] // the caller also supports APIs that have no lookup
pub(crate) fn lookup() -> Option<Lookup> {
    Some(Lookup {
        setter: "from_env",
        find: Arc::new(|base_url| find(&Env::Process, base_url)),
    })
}

/// Warns once if a credential from a variable overrides a profile or workload identity.
pub(crate) fn warn_if_shadowed() {
    static CHECKED: Once = Once::new();

    CHECKED.call_once(|| {
        if let Some(variable) = shadowing_variable(&Env::Process) {
            tracing::warn!(
                target: "anthropic::credentials",
                variable,
                "the credential in {variable} takes precedence over the profile or workload identity; to use the profile or workload identity, unset ANTHROPIC_API_KEY and ANTHROPIC_AUTH_TOKEN"
            );
        }
    });
}

/// Returns the name of the variable that overrides a configured profile or workload identity.
pub(super) fn shadowing_variable(env: &Env) -> Option<&'static str> {
    let variable = ["ANTHROPIC_API_KEY", "ANTHROPIC_AUTH_TOKEN"]
        .into_iter()
        .find(|name| env.text(name).is_some())?;
    let chosen = || ConfigDir::from_vars(env).ok()?.chosen_profile().ok()?;
    let is_set_up = env.text("ANTHROPIC_PROFILE").is_some()
        || env.path("ANTHROPIC_CONFIG_DIR").is_some()
        || workload_from(env).is_ok()
        || chosen().is_some();
    is_set_up.then_some(variable)
}

pub(super) fn find(
    env: &Env,
    base_url: Option<&str>,
) -> Result<Option<ResolvedCredentials>, ConfigError> {
    if let Some(name) = env.text("ANTHROPIC_PROFILE") {
        return resolve_named(env, &name, base_url)
            .map(Some)
            .map_err(|error| {
                error
                    .hint("ANTHROPIC_PROFILE selects this profile; to use other credentials, change or unset it")
                    .into_config_error()
            });
    }
    // From here on, a failure is deferred to the first request, since the program may never send
    // a request that needs a token.
    let active = || resolve_active(env, base_url).unwrap_or_else(|error| Some(unusable(error)));
    Ok(match workload_from(env) {
        Ok(workload) => Some(ResolvedCredentials {
            credentials: TokenCache::new(workload),
            base_url: None,
        }),
        // The active profile comes first: if some workload identity variables are set, they may
        // be meant to fill its missing fields.
        Err(incomplete) => active().or_else(|| {
            let is_started = env.text("ANTHROPIC_FEDERATION_RULE_ID").is_some()
                || env.text("ANTHROPIC_ORGANIZATION_ID").is_some()
                || env.identity_token().is_some();
            is_started.then(|| unusable(incomplete))
        }),
    })
}

pub(super) fn workload_from(env: &Env) -> Result<WorkloadIdentity, SignInError> {
    let rule = env.text("ANTHROPIC_FEDERATION_RULE_ID");
    let organization = env.text("ANTHROPIC_ORGANIZATION_ID");
    match (rule, organization, env.identity_token()) {
        (Some(rule), Some(organization), Some(identity_token)) => {
            let id = |name| env.text(name).unwrap_or_default(); // a blank id counts as unset
            Ok(WorkloadIdentity::builder()
                .federation_rule_id(rule)
                .organization_id(organization)
                .identity_token(identity_token)
                .service_account_id(id("ANTHROPIC_SERVICE_ACCOUNT_ID"))
                .workspace_id(id("ANTHROPIC_WORKSPACE_ID"))
                .build())
        }
        (rule, organization, identity_token) => {
            let missing: Vec<&str> = [
                (rule.is_none(), "ANTHROPIC_FEDERATION_RULE_ID"),
                (organization.is_none(), "ANTHROPIC_ORGANIZATION_ID"),
                (
                    identity_token.is_none(),
                    "ANTHROPIC_IDENTITY_TOKEN_FILE (or ANTHROPIC_IDENTITY_TOKEN)",
                ),
            ]
            .into_iter()
            .filter_map(|(missing, name)| missing.then_some(name))
            .collect();
            Err(SignInError::config(format!(
                "the variables for a workload identity are incomplete; set {}",
                missing.join(", ")
            )))
        }
    }
}

/// Credentials that fail every request with `error`.
fn unusable(error: SignInError) -> ResolvedCredentials {
    let error = error.hint("to use an API key instead, set ANTHROPIC_API_KEY");
    ResolvedCredentials {
        credentials: TokenCache::new(move || {
            std::future::ready(Err::<AccessToken, _>(error.clone()))
        }),
        base_url: None,
    }
}

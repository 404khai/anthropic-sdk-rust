// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Turns a profile into credentials, and decides which host gets them.

use std::{
    collections::BTreeSet,
    io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, PoisonError},
};

use super::{Authentication, ConfigDir, IdentityTokenSource, ProfileConfig, config::non_blank};
use crate::{
    Client,
    credentials::{
        AccessToken, Credentials, IdentityToken, ResolvedCredentials, SignInError, TokenCache,
        TokenRequest, WorkloadIdentity,
        env::Env,
        login::{Login, WORKSPACE_HEADER},
        sign_in_error::Detail,
        token_endpoint::{canonical, check_secure},
    },
    transport::BoxError,
};

pub(in crate::credentials) fn resolve_active(
    env: &Env,
    base_url: Option<&str>,
) -> Result<Option<ResolvedCredentials>, SignInError> {
    let dir = match ConfigDir::from_vars(env) {
        Ok(dir) => dir,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(config_error(error)),
    };
    match dir.chosen_profile().map_err(config_error)? {
        Some(name) => resolve_named(env, &name, base_url)
            .map(Some)
            .map_err(|error| {
                error.hint(
                    "this is the active profile; to choose another, run `ant profile activate`",
                )
            }),
        None => match resolve_named(env, "default", base_url) {
            Err(SignInError::ProfileNotFound { .. }) => Ok(None),
            found => found.map(Some),
        },
    }
}

/// Loads the credentials of the profile `name`. `base_url` is the one set on the client, if any.
pub(in crate::credentials) fn resolve_named(
    env: &Env,
    name: &str,
    base_url: Option<&str>,
) -> Result<ResolvedCredentials, SignInError> {
    let dir = ConfigDir::from_vars(env).map_err(|error| {
        config_error(error).context(&format!("cannot look up the profile {name:?}"))
    })?;
    let path = dir.config_path(name).map_err(config_error)?;
    let config = dir.load(name).map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => SignInError::ProfileNotFound {
            name: name.to_owned(),
            detail: Detail::of(error),
        }
        .context(&format!("there is no profile {name:?}")),
        _ => config_error(error),
    })?;
    let config = config.fill_from(env);
    let env_base_url = env
        .text("ANTHROPIC_BASE_URL")
        .filter(|_| base_url.is_none() && non_blank(config.base_url.clone()).is_none());
    let cache_file = config.default_login_path.clone();
    let base_url = base_url.or(env_base_url.as_deref());
    let found = resolve(env, config, base_url, cache_file)
        .map_err(|error| error.context(&format!("the profile {}", path.display())))?;
    Ok(ResolvedCredentials {
        base_url: found.base_url.or(env_base_url),
        ..found
    })
}

pub(super) fn resolve(
    env: &Env,
    config: ProfileConfig,
    client_base_url: Option<&str>,
    default_cache_file: Option<PathBuf>,
) -> Result<ResolvedCredentials, SignInError> {
    warn_of_unknown_entries(&config);
    let base_url_with_query = non_blank(config.base_url);
    let base_url = base_url_with_query
        .as_deref()
        .map(canonical)
        .transpose()
        .map_err(|error| error.context("base_url"))?;
    if let Some(base_url) = &base_url {
        check_secure(base_url).map_err(|error| error.context("base_url"))?;
    }
    // An invalid client base URL is ignored here, since building the client reports it.
    let client_base_url = canonical(client_base_url.unwrap_or(Client::DEFAULT_BASE_URL)).ok();
    if let Some(base_url) = &client_base_url {
        check_client(base_url)?;
    }
    let token_base_url = base_url.clone().or(client_base_url).unwrap_or_default();
    let workspace_id = non_blank(config.workspace_id);
    let credentials = match config.authentication {
        // Clients derived from this one share its token cache even if their base URLs differ,
        // because two caches would use the same single-use refresh token.
        Authentication::UserOAuth(login) => {
            let header = workspace_id.clone().map(|id| (WORKSPACE_HEADER, id));
            let login = Login {
                base_url: base_url_with_query.clone().unwrap_or(token_base_url),
                file: expand_home(env, login.credentials_path)?
                    .or(config.default_login_path)
                    .ok_or_else(|| SignInError::config("it has no credentials_path"))?,
                client_id: non_blank(login.client_id),
                workspace_id,
                unsaved: Arc::default(),
                invalid: Arc::default(),
            };
            TokenCache::for_checked_base_urls(
                login,
                |base_url| check_client(base_url).map_err(|error| Arc::new(error) as _),
                header.into_iter().collect(),
            )
        }
        Authentication::OidcFederation(settings) => {
            let mut workload = WorkloadIdentity::builder()
                .federation_rule_id(required(settings.federation_rule_id, "federation_rule_id")?)
                .organization_id(required(config.organization_id, "organization_id")?)
                .identity_token(identity_token(env, settings.identity_token)?)
                .build();
            if let Some(id) = settings.service_account_id {
                workload = workload.service_account_id(id);
            }
            if let Some(id) = workspace_id {
                workload = workload.workspace_id(id);
            }
            if let Some(base_url) = &base_url_with_query {
                workload = workload.base_url(base_url);
            }
            if let Some(path) = expand_home(env, settings.credentials_path)?.or(default_cache_file)
            {
                workload = workload.cache_file(path, Some(token_base_url));
            }
            TokenCache::new(ProfileWorkload(workload))
        }
        unknown @ Authentication::Unknown(_) => {
            return Err(SignInError::config(format!(
                "its authentication has the type {:?}; this version of the SDK supports \"oidc_federation\" and \"user_oauth\"",
                unknown.kind()
            )));
        }
    };
    Ok(ResolvedCredentials {
        credentials,
        base_url: base_url_with_query,
    })
}

/// Wraps a profile's workload identity to check that the base URL is secure before each token is
/// fetched, since a client copied with `to_builder` may have another base URL.
struct ProfileWorkload(WorkloadIdentity);

impl Credentials for ProfileWorkload {
    async fn token(&self, request: TokenRequest) -> Result<AccessToken, BoxError> {
        check_client(request.client().base_url())?;
        self.0.token(request).await
    }
}

fn check_client(base_url: &str) -> Result<(), SignInError> {
    check_secure(base_url).map_err(|error| {
        error.hint(
            "it is the client's base URL, set with `ClientBuilder::base_url` or ANTHROPIC_BASE_URL",
        )
    })
}

/// Warns once for each unknown key of each profile.
fn warn_of_unknown_entries(config: &ProfileConfig) {
    static WARNED: Mutex<BTreeSet<(Option<PathBuf>, String)>> = Mutex::new(BTreeSet::new());

    for key in config.authentication.unknown_keys() {
        let entry = (config.path.clone(), key.clone());
        let is_new = !WARNED
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .contains(&entry);
        if is_new {
            tracing::warn!(
                target: "anthropic::credentials",
                path = config.path.as_deref().map(Path::display).map(tracing::field::display),
                // `warn!` evaluates this only if the event is logged.
                key = {
                    WARNED
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .insert(entry);
                    key
                },
                "ignoring an unknown key in the authentication settings of a profile"
            );
        }
    }
}

fn required(value: Option<String>, key: &str) -> Result<String, SignInError> {
    non_blank(value).ok_or_else(|| {
        let variable = format!("ANTHROPIC_{}", key.to_ascii_uppercase());
        SignInError::config(format!(
            "it has no {key}; set it in the profile, or set {variable} (with `profile_config`, also call `ProfileConfig::fill_from_env`)"
        ))
    })
}

fn identity_token(
    env: &Env,
    source: Option<IdentityTokenSource>,
) -> Result<IdentityToken, SignInError> {
    let Some(IdentityTokenSource { source, path }) = source else {
        return env.identity_token().ok_or_else(|| {
            SignInError::config(
                "it has no identity_token, and neither ANTHROPIC_IDENTITY_TOKEN_FILE nor ANTHROPIC_IDENTITY_TOKEN is set",
            )
        });
    };
    if source != IdentityTokenSource::FILE {
        return Err(SignInError::config(format!(
            "its identity_token has the source {source:?}; this version of the SDK supports \"file\""
        )));
    }
    let path = expand_home(env, path)?
        .ok_or_else(|| SignInError::config("its identity_token has no path"))?;
    Ok(IdentityToken::file(path))
}

/// Expands a leading `~`. An empty path counts as unset.
fn expand_home(env: &Env, path: Option<PathBuf>) -> Result<Option<PathBuf>, SignInError> {
    let Some(path) = path.filter(|path| !path.as_os_str().is_empty()) else {
        return Ok(None);
    };
    let Ok(rest) = path.strip_prefix("~") else {
        return Ok(Some(path));
    };
    let variable = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    // A relative path would be looked up in the working directory.
    match env.path(variable).filter(|home| home.is_absolute()) {
        Some(home) => Ok(Some(home.join(rest))),
        None => Err(SignInError::config(format!(
            "cannot find {}: {variable} is not set to an absolute path",
            path.display()
        ))),
    }
}

fn config_error(error: io::Error) -> SignInError {
    let detail = Detail::of(error);
    SignInError::Config { detail }
}

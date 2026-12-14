// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Credentials of the `google-cloud-auth` crate, and the project of the default ones.

use std::{
    path::Path,
    sync::{Mutex, PoisonError},
    time::Duration,
};

use google_cloud_auth::{
    credentials::{
        CacheableResource, Credentials as GoogleCredentials, external_account,
        external_account_authorized_user, impersonated, mds, service_account, user_account,
    },
    errors::CredentialsError,
};
use serde_json::Value;
use tokio::task::JoinSet;

use super::{
    Auth,
    credential::{HasQuotaProject, IgnoresQuotaProject, QUOTA_PROJECT},
};
use crate::{
    CallError, Client,
    client::{env_var, non_blank},
    credentials::{AccessToken, Credentials, TokenRequest},
    dispatch::header_str,
    error::{RequestError, chain},
    platforms::{
        settings::{metadata_http_client, read_small_body},
        tokens::Transient,
    },
    transport::{AttemptOptions, Body, BoxError, HttpClient, with_deadline},
};

/// Shorter than the time after which [`Tokens`](crate::platforms::tokens::Tokens) asks again.
const TIMEOUT: Duration = Duration::from_secs(50);

/// Only the bearer token is sent, and on Vertex AI also the quota project. Other headers are
/// dropped, and credentials without a bearer token fail at the first request.
impl From<GoogleCredentials> for Auth {
    fn from(credentials: GoogleCredentials) -> Self {
        Self::token_provider(OwnCredentials(credentials))
    }
}

struct OwnCredentials(GoogleCredentials);

impl Credentials for OwnCredentials {
    async fn token(&self, _request: TokenRequest) -> Result<AccessToken, BoxError> {
        token_of(&self.0, None).await
    }
}

/// Application Default Credentials. They are loaded at the first request, because Google's library
/// needs a Tokio runtime.
#[derive(Default)]
pub(super) struct DefaultCredentials(Mutex<Option<Loaded>>);

struct Loaded {
    credentials: GoogleCredentials,
    quota_project: Option<String>,
    /// One task, which ends with the runtime. Google's library renews the tokens in a task of the
    /// same runtime, and panics without it.
    runtime: JoinSet<()>,
}

impl Loaded {
    fn new() -> Result<Self, BoxError> {
        let (credentials, quota_project) = load()?;
        let mut runtime = JoinSet::new();
        runtime.spawn(std::future::pending());
        Ok(Self {
            credentials,
            quota_project,
            runtime,
        })
    }
}

impl Credentials for DefaultCredentials {
    async fn token(&self, request: TokenRequest) -> Result<AccessToken, BoxError> {
        let mut last = self.0.lock().unwrap_or_else(PoisonError::into_inner).take();
        if let Some(loaded) = &mut last
            && loaded.runtime.try_join_next().is_some()
        {
            last = None;
        }
        let loaded = match last {
            Some(loaded) if request.refused().is_none() => loaded,
            _ => Loaded::new()?,
        };
        let token = token_of(&loaded.credentials, loaded.quota_project.as_deref());
        let token = with_deadline(token, &request.client().async_sleep(), TIMEOUT)
            .await
            .map_err(|_| Transient::boxed(CallError::attempt_timeout("", TIMEOUT)))??;
        // They are loaded again after an error, because Google's library would repeat it for a while.
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(loaded);
        Ok(token)
    }
}

/// Returns a token with the quota project of the credentials, or with `quota_project`.
async fn token_of(
    credentials: &GoogleCredentials,
    quota_project: Option<&str>,
) -> Result<AccessToken, BoxError> {
    let headers = credentials.headers(http::Extensions::new()).await;
    let CacheableResource::New { data, .. } = headers.map_err(without_secrets)? else {
        return Err("the Google credentials returned no headers".into());
    };
    let token = header_str(&data, "authorization")
        .and_then(|value| value.strip_prefix("Bearer "))
        .ok_or("the Google credentials returned no bearer token")?;
    let token = AccessToken::new(token);
    Ok(
        match quota_project.or_else(|| header_str(&data, QUOTA_PROJECT)) {
            Some(project) => token
                .header(QUOTA_PROJECT, project)
                .with_extension(HasQuotaProject),
            None => token,
        },
    )
}

fn load() -> Result<(GoogleCredentials, Option<String>), BoxError> {
    let scopes = ["https://www.googleapis.com/auth/cloud-platform"];
    let Some(file) = credentials_file()? else {
        let machine = mds::Builder::default().with_scopes(scopes).build()?;
        return Ok((machine, env_var("GOOGLE_CLOUD_QUOTA_PROJECT")));
    };
    let quota_project = quota_project(&file);
    let credentials = match file["type"].as_str().unwrap_or_default() {
        "authorized_user" => user_account::Builder::new(file).with_scopes(scopes).build(),
        "external_account" => external_account::Builder::new(file).build(),
        "external_account_authorized_user" => {
            external_account_authorized_user::Builder::new(file).build()
        }
        "impersonated_service_account" => impersonated::Builder::new(file).build(),
        "service_account" => service_account::Builder::new(file).build(),
        other => return Err(format!("the credentials type {other:?} is not supported").into()),
    };
    // The error can quote the file.
    let credentials = credentials.map_err(|_| "the credentials file is malformed")?;
    Ok((credentials, quota_project))
}

fn quota_project(file: &Value) -> Option<String> {
    env_var("GOOGLE_CLOUD_QUOTA_PROJECT").or_else(|| non_blank(file["quota_project_id"].as_str()?))
}

/// Keeps only transient errors, because the others can quote a private key or a subject token.
fn without_secrets(error: CredentialsError) -> BoxError {
    if error.is_transient() {
        return Transient::boxed(error);
    }
    let status = chain(&error).find_map(|cause| {
        #[cfg(feature = "reqwest")]
        if let Some(error) = cause.downcast_ref::<reqwest::Error>() {
            return Some(error.status()?.as_u16());
        }
        cause
            .downcast_ref::<google_cloud_gax::error::Error>()?
            .http_status_code()
    });
    if let Some(status) = status {
        return format!("the token request was rejected with status {status}").into();
    }
    let unread = chain(&error).find_map(|cause| cause.downcast_ref::<std::io::Error>());
    if let Some(kind) = unread.map(std::io::Error::kind) {
        let what = "the response, or a file that the credentials name";
        return format!("could not read {what}: {kind}").into();
    }
    "the credentials are malformed or were rejected".into()
}

/// Returns the content of the credentials file, or `None` if there is no such file.
fn credentials_file() -> Result<Option<Value>, RequestError> {
    let named = env_var("GOOGLE_APPLICATION_CREDENTIALS");
    let Some(path) = named.or_else(|| saved_login().filter(|path| Path::new(path).exists())) else {
        return Ok(None);
    };
    let read = || Ok(crate::wire::from_slice(&std::fs::read(path)?)?);
    read().map(Some).map_err(|error: BoxError| {
        // The message leaves out the path, because the variable may hold the key itself.
        let message = "could not read the Google credentials file (if GOOGLE_APPLICATION_CREDENTIALS is set, it must be the path of a JSON file)";
        RequestError::no_host_token(message, error.into())
    })
}

/// Returns the path where `gcloud auth application-default login` saves the login.
fn saved_login() -> Option<String> {
    let gcloud = match env_var("CLOUDSDK_CONFIG") {
        Some(gcloud) => gcloud,
        None if cfg!(windows) => env_var("APPDATA")? + "/gcloud",
        None => env_var("HOME")? + "/.config/gcloud",
    };
    Some(gcloud + "/application_default_credentials.json")
}

/// Returns the project of the credentials file, or else the quota project. Without a file, it is
/// the project of this machine.
pub(super) async fn default_project(client: &Client) -> Result<Option<String>, RequestError> {
    let Some(file) = credentials_file()? else {
        return machine_project(client).await;
    };
    if let Some(project) = file["project_id"].as_str().and_then(non_blank) {
        return Ok(Some(project));
    }
    let ignores_quota_project = client.platform_extension::<IgnoresQuotaProject>().is_some();
    Ok(quota_project(&file).filter(|_| !ignores_quota_project))
}

async fn machine_project(client: &Client) -> Result<Option<String>, RequestError> {
    let host = env_var("GCE_METADATA_HOST").unwrap_or_else(|| "metadata.google.internal".into());
    let url = format!("http://{host}/computeMetadata/v1/project/project-id");
    let request = http::Request::get(url).header("metadata-flavor", "Google");
    let http = metadata_http_client(client);
    let project = async {
        let request = request.body(Body::empty())?;
        let response = http.send(request, AttemptOptions::default()).await?;
        // A proxy or a captive portal may respond instead of the metadata server.
        if header_str(response.headers(), "metadata-flavor") != Some("Google") {
            return Ok(None);
        }
        if !response.status().is_success() {
            return Err(format!("it returned status {}", response.status()).into());
        }
        let body = read_small_body(response.into_body()).await?;
        Ok(non_blank(String::from_utf8_lossy(&body)))
    };
    let timeout = Duration::from_secs(3);
    let project = with_deadline(project, &client.async_sleep(), timeout).await;
    project
        .unwrap_or_else(|_| Err(CallError::attempt_timeout(&host, timeout).into()))
        .map_err(|error: BoxError| {
            let message = "there is no credentials file, and the metadata server did not return the project (call `project` on the builder; outside Google Cloud, also log in with `gcloud auth application-default login`)";
            RequestError::no_host_token(message, error.into()).transient(true)
        })
}

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{fmt, path::PathBuf, sync::Arc};

use self::token_file::CacheFile;
use super::{AccessToken, SharedCredentials, SignInError, TokenFile};
use crate::{
    Client, ConfigError,
    client::non_blank,
    credentials::{ambient::workload_from, env::Env},
    dispatch::redacted_url,
    transport::BoxError,
};

mod builder;
mod exchange;
mod token_file;

pub use builder::WorkloadIdentityBuilder;

/// Credentials from workload identity federation.
///
/// A Kubernetes pod, a CI job or a virtual machine has an identity token (an OIDC JWT) from the
/// environment it runs in. The client exchanges it for an access token, and again before that
/// expires. A federation rule of your organization decides which identity tokens are accepted: see
/// the [reference](https://platform.claude.com/docs/en/manage-claude/wif-reference).
/// [`Client::from_env`] finds one by the variables listed in [`WorkloadIdentity::from_env`].
///
/// ```no_run
/// use anthropic::{
///     Client,
///     credentials::{IdentityToken, WorkloadIdentity},
/// };
///
/// # fn build() -> Result<(), anthropic::ConfigError> {
/// let workload = WorkloadIdentity::builder()
///     .federation_rule_id("fdrl_01AbCdEfGhIjKlMnOpQrSt")
///     .organization_id("00000000-0000-0000-0000-000000000000")
///     .identity_token(IdentityToken::file("/var/run/secrets/anthropic.com/token"))
///     .service_account_id("svac_01AbCdEfGhIjKlMnOpQrSt")
///     .build();
/// # #[cfg(feature = "reqwest")]
/// let client = Client::builder().credentials(workload).build()?;
/// # Ok(())
/// # }
/// ```
///
/// Build one client and clone it: the API may accept an identity token [only once](IdentityToken),
/// and each client that you build from scratch does its own exchange.
/// Separate clients and programs share an access token through a
/// [`credentials_path`](Self::credentials_path) or a saved [profile](super::profiles).
#[derive(Clone)]
pub struct WorkloadIdentity {
    federation_rule_id: String,
    organization_id: String,
    service_account_id: Option<String>,
    workspace_id: Option<String>,
    identity_token: IdentityToken,
    base_url: Option<String>,
    cache_file: Option<Arc<CacheFile>>,
}

/// Where a [`WorkloadIdentity`] gets its identity token.
///
/// The identity token is not cached: it is fetched again for each new access token. By default,
/// the API accepts an identity token that has a `jti` claim only once, so the source must then
/// return a new token each time. Whitespace around an identity token is not sent.
///
/// An identity token has to be exchanged for an access token, so a client does not take it as
/// its credentials:
///
/// ```compile_fail,E0277
/// # use anthropic::{Client, credentials::IdentityToken};
/// let builder = Client::builder().credentials(IdentityToken::file("/run/secrets/token"));
/// ```
#[derive(Clone, Debug)]
pub struct IdentityToken {
    source: SharedCredentials,
    file: Option<PathBuf>,
}

impl IdentityToken {
    /// Uses the same identity token for every exchange, so exchanges fail once it has expired or
    /// was [used up](Self).
    #[must_use]
    pub fn new(token: impl Into<String>) -> Self {
        let source = SharedCredentials::new(AccessToken::new(token));
        Self { source, file: None }
    }

    /// Reads the identity token from the file at `path` for each exchange.
    #[must_use]
    pub fn file(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let source = SharedCredentials::new(TokenFile::new(&path));
        let file = Some(path);
        Self { source, file }
    }

    /// Calls an async function that returns the identity token, for each exchange. A closure must
    /// be `Clone`, so wrap captured values that are not `Clone` in an `Arc`.
    /// Requests wait for the function, so give it a timeout and do not block in it.
    ///
    /// ```no_run
    /// # #[cfg(feature = "reqwest-0_13")]
    /// # fn build(url: String) -> Result<(), anthropic::transport::reqwest::Error> {
    /// # use anthropic::{credentials::IdentityToken, transport::reqwest};
    /// # use std::time::Duration;
    /// let http = reqwest::Client::builder()
    ///     .no_proxy()
    ///     .timeout(Duration::from_secs(5))
    ///     .build()?;
    /// let identity_token = IdentityToken::from_fn(move || async move {
    ///     http.get(url).send().await?.error_for_status()?.text().await
    /// });
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn from_fn<F, Fut, T, E>(fetch: F) -> Self
    where
        F: FnOnce() -> Fut + Clone + Send + Sync + 'static,
        Fut: Future<Output = Result<T, E>> + Send,
        T: Into<String>,
        E: Into<BoxError>,
    {
        let source = SharedCredentials::new(|| async { fetch().await.map(Into::<String>::into) });
        Self { source, file: None }
    }
}

impl WorkloadIdentity {
    /// Reads a workload identity from the environment.
    ///
    /// `ANTHROPIC_FEDERATION_RULE_ID`, `ANTHROPIC_ORGANIZATION_ID` and either
    /// `ANTHROPIC_IDENTITY_TOKEN_FILE` or `ANTHROPIC_IDENTITY_TOKEN` are required.
    /// `ANTHROPIC_SERVICE_ACCOUNT_ID` and `ANTHROPIC_WORKSPACE_ID` are sent if set.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError::Credentials`] if a required variable is missing. The message lists
    /// the missing variables.
    pub fn from_env() -> Result<Self, ConfigError> {
        workload_from(&Env::Process).map_err(SignInError::into_config_error)
    }

    /// Sets the service account (`svac_…`) that the access token acts as. The API's reference lists
    /// it as required, which the client does not check. Whitespace around the id is not sent, and a
    /// blank id counts as unset.
    #[must_use]
    pub fn service_account_id(mut self, service_account_id: impl Into<String>) -> Self {
        self.service_account_id = non_blank(service_account_id.into());
        self
    }

    /// Sets the workspace (`wrkspc_…`) that the access token is valid for.
    ///
    /// It is needed only if the federation rule covers several workspaces. Whitespace around the id
    /// is not sent, and a blank id counts as unset.
    #[must_use]
    pub fn workspace_id(mut self, workspace_id: impl Into<String>) -> Self {
        self.workspace_id = non_blank(workspace_id.into());
        self
    }

    /// Sets the base URL at which the identity token is exchanged for an access token.
    ///
    /// The default is the client's base URL. Set it, for example, if the client uses a gateway
    /// that does not forward the token request.
    ///
    /// The token request bypasses the client's [middleware](crate::middleware). It includes none
    /// of the client's default query parameters, and none of its default headers except
    /// `user-agent`.
    #[must_use]
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = Some(base_url.into());
        self
    }

    /// Caches access tokens in a credentials file, so that other programs and later runs can
    /// reuse them.
    ///
    /// By default, tokens are cached only in memory. The file stores one token, so give each
    /// workload identity its own file. The client uses the token in the file if a Rust client
    /// with the same workload identity cached it. Otherwise it exchanges the identity token, as
    /// without a file, and saves the new token. A symlink is replaced.
    ///
    /// The client logs a warning and caches tokens only in memory if the file:
    ///
    /// - gives the group or others any access (Unix only),
    /// - contains an OAuth login or another type of credentials, or
    /// - is corrupt.
    ///
    /// If the API rejects the identity token with 401, another program may have used it first. The
    /// client then waits up to about three seconds for that program to save its token in the file,
    /// and returns the error if it does not.
    #[must_use]
    pub fn credentials_path(self, path: impl Into<PathBuf>) -> Self {
        self.cache_file(path.into(), None)
    }

    /// Exchanges the identity token for an access token.
    ///
    /// The request is sent with the HTTP client of `client`, to the URL set with
    /// [`base_url`](Self::base_url) or else to the base URL of `client`.
    /// The [`credentials_path`](Self::credentials_path) is neither read nor written.
    ///
    /// Call this method to get an access token for another program. A client with these
    /// [`credentials`](crate::ClientBuilder::credentials) does the exchange itself.
    ///
    /// # Errors
    ///
    /// Fails if:
    ///
    /// - the identity token is unavailable or empty,
    /// - the base URL is invalid, or uses plain http and does not point to localhost, or
    /// - the token endpoint cannot be reached or does not return a valid access token.
    #[doc(alias = "exchange_federation_assertion")]
    pub async fn exchange(&self, client: &Client) -> Result<AccessToken, SignInError> {
        self.exchange_with_hints(client).await
    }
}

impl fmt::Debug for WorkloadIdentity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WorkloadIdentity")
            .field("federation_rule_id", &self.federation_rule_id)
            .field("organization_id", &self.organization_id)
            .field("service_account_id", &self.service_account_id)
            .field("workspace_id", &self.workspace_id)
            .field("base_url", &self.base_url.as_deref().map(redacted_url))
            .field("cache_file", &self.cache_file)
            .finish_non_exhaustive()
    }
}

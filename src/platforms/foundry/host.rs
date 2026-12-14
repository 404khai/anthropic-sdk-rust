// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! How a Foundry client finds its host and its credential, and what it adds to a request.

use std::{fmt, sync::Arc};

use http::header::CONTENT_LENGTH;

use super::{Client, Foundry, ROUTES};
use crate::{
    CallError, ConfigError, Method,
    client::{HostSettings, Sealed, env_var},
    dispatch::{validate_base_url, validate_header},
    error::Detail,
    host::{Adapter, BoxFuture, BuildContext, Host, PlatformConfig, Request},
    platforms::{
        Platform,
        settings::{EnvSnapshot, blank_credential, host_label},
        tokens::Tokens,
    },
};

impl Platform for Foundry {
    type Client = Client;
}

impl Sealed for Foundry {
    fn settings(&self) -> Option<HostSettings> {
        Some(Arc::new(self.clone()))
    }

    fn drop_credentials(&mut self) {
        self.credential = None;
    }

    fn wrap(client: crate::Client) -> Client {
        Client(client)
    }
}

impl PlatformConfig for Foundry {
    fn label(&self) -> &'static str {
        "Microsoft Foundry"
    }

    fn accepts(&self) -> &'static [&'static str] {
        &[]
    }

    fn authentication(&self) -> &'static str {
        "a Foundry API key or Microsoft Entra ID tokens; call `auth` on the platform's own `ClientBuilder`"
    }

    fn resolve(&self, context: &BuildContext<'_>) -> Result<Host, ConfigError> {
        let mut settings = self.clone();
        if settings.env.is_none() {
            settings.found_resource = env_var("ANTHROPIC_FOUNDRY_RESOURCE");
        }
        let env = settings.env.get_or_insert_with(|| {
            EnvSnapshot::read("ANTHROPIC_FOUNDRY_BASE_URL", &["ANTHROPIC_FOUNDRY_API_KEY"])
        });
        let from_env = env.api_key.take().map(Credential::Key);
        let credential = match self.credential.clone().or(from_env) {
            _ if context.without_auth => Credential::None,
            Some(Credential::Key(key)) if key.is_empty() => return Err(blank_credential()),
            Some(credential) => credential,
            None => {
                return Err(ConfigError::missing_setting(
                    "no credentials were given; call `auth` on the builder (`Auth::None` sends none), or set ANTHROPIC_FOUNDRY_API_KEY and use `from_env`",
                ));
            }
        };
        if let Credential::Key(key) = &credential {
            validate_header("x-api-key", key)?;
        }
        let variable = env.base_url.as_deref();
        let in_code = settings.resource.take();
        if in_code.is_some() && context.base_url.is_some() {
            return Err(conflict("`resource` and `base_url`"));
        }
        let source = match in_code {
            Some(_) => "resource",
            None => "resource in ANTHROPIC_FOUNDRY_RESOURCE",
        };
        let resource = in_code.or(settings.found_resource.take());
        let base_url = match (context.base_url, resource, variable) {
            (Some(base_url), ..) => base_url.to_owned(),
            (None, None, Some(base_url)) => {
                validate_base_url(base_url, "ANTHROPIC_FOUNDRY_BASE_URL")?;
                base_url.to_owned()
            }
            (None, Some(resource), None) => {
                let label = host_label(source, settings.found_resource.insert(resource))?;
                format!("https://{label}.services.ai.azure.com/anthropic")
            }
            (None, Some(resource), Some(_)) => {
                let settings = format!("the {source} {resource:?} and ANTHROPIC_FOUNDRY_BASE_URL");
                return Err(conflict(&settings));
            }
            (None, None, None) => {
                return Err(ConfigError::missing_setting(
                    "no resource was given; call `resource` or `base_url` on the builder, or set ANTHROPIC_FOUNDRY_RESOURCE or ANTHROPIC_FOUNDRY_BASE_URL and use `from_env`",
                ));
            }
        };
        settings.credential = Some(credential.clone());
        Ok(Host::new("foundry", "AnthropicFoundry", base_url, settings).adapter(credential))
    }
}

#[derive(Clone)]
pub(super) enum Credential {
    None,
    Key(String),
    Tokens(Tokens),
}

impl fmt::Debug for Credential {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Credential").finish_non_exhaustive()
    }
}

impl Adapter for Credential {
    fn prepare<'a>(&'a self, request: &'a mut Request) -> BoxFuture<'a, Result<(), CallError>> {
        Box::pin(async move {
            if request.is_rerouted() {
                return Ok(());
            }
            let hint = "it is available on the Claude API";
            ROUTES.check(request, "Microsoft Foundry", hint)?;
            // Foundry rejects a body without content-length. A buffered body has a known length.
            if !request.headers().contains_key(CONTENT_LENGTH) {
                let is_empty = request.bytes().await?.is_empty();
                // The transport adds no length for an empty body.
                if is_empty
                    && matches!(
                        *request.method(),
                        Method::POST | Method::PUT | Method::PATCH
                    )
                {
                    request.headers_mut().insert(CONTENT_LENGTH, 0.into());
                }
            }
            self.authorize(request).await
        })
    }

    fn authorize<'a>(&'a self, request: &'a mut Request) -> BoxFuture<'a, Result<(), CallError>> {
        Box::pin(async move {
            match self {
                Self::Key(key) if request.wants_header("x-api-key") => {
                    request.set_secret_header("x-api-key", key)?;
                }
                Self::Tokens(tokens) if request.wants_header("authorization") => {
                    tokens.authorize(request).await?;
                }
                _ => {}
            }
            Ok(())
        })
    }
}

fn conflict(settings: &str) -> ConfigError {
    let message = format!("{settings} are mutually exclusive; remove one of them");
    ConfigError::ConflictingSettings {
        detail: Detail::new(message),
    }
}

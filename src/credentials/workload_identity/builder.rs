// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{marker::PhantomData, path::PathBuf};

use super::{IdentityToken, WorkloadIdentity};
use crate::builder::{IsSet, Set, Unset};

/// A builder for [`WorkloadIdentity`]. Its type parameter records which required fields are set.
///
/// Required fields: `federation_rule_id`, `organization_id` and `identity_token`.
///
/// ```compile_fail,E0277
/// anthropic::credentials::WorkloadIdentity::builder().organization_id("org").build();
/// ```
#[derive(Debug)]
#[must_use]
pub struct WorkloadIdentityBuilder<S> {
    built: WorkloadIdentity,
    state: PhantomData<fn() -> S>,
}

impl<S> Clone for WorkloadIdentityBuilder<S> {
    fn clone(&self) -> Self {
        self.built.clone().into_builder()
    }
}

#[expect(
    non_camel_case_types,
    reason = "error messages show the names of the fields"
)]
mod field {
    #[derive(Debug)]
    pub enum federation_rule_id {}
    #[derive(Debug)]
    pub enum organization_id {}
    #[derive(Debug)]
    pub enum identity_token {}
}

impl<R, O, T> WorkloadIdentityBuilder<(R, O, T)> {
    /// Sets the id of the federation rule (`fdrl_…`).
    pub fn federation_rule_id(
        mut self,
        id: impl Into<String>,
    ) -> WorkloadIdentityBuilder<(Set, O, T)> {
        self.built.federation_rule_id = id.into();
        self.built.into_builder()
    }

    /// Sets the id of your organization.
    pub fn organization_id(
        mut self,
        id: impl Into<String>,
    ) -> WorkloadIdentityBuilder<(R, Set, T)> {
        self.built.organization_id = id.into();
        self.built.into_builder()
    }

    /// Sets the source of the identity token.
    pub fn identity_token(mut self, token: IdentityToken) -> WorkloadIdentityBuilder<(R, O, Set)> {
        self.built.identity_token = token;
        self.built.into_builder()
    }

    /// Sets the service account (`svac_…`) that the access token acts as. A blank id counts as
    /// unset. See [`WorkloadIdentity::service_account_id`].
    pub fn service_account_id(self, value: impl Into<String>) -> Self {
        self.built.service_account_id(value).into_builder()
    }

    /// Sets the workspace (`wrkspc_…`) that the access token is valid for. A blank id counts as
    /// unset. See [`WorkloadIdentity::workspace_id`].
    pub fn workspace_id(self, value: impl Into<String>) -> Self {
        self.built.workspace_id(value).into_builder()
    }

    /// Sets the base URL at which the identity token is exchanged for an access token. The default
    /// is the client's base URL. See [`WorkloadIdentity::base_url`].
    pub fn base_url(self, value: impl Into<String>) -> Self {
        self.built.base_url(value).into_builder()
    }

    /// Sets the file in which access tokens are cached, so that other programs and later runs can
    /// reuse them. By default, they are cached only in memory. See
    /// [`WorkloadIdentity::credentials_path`].
    pub fn credentials_path(self, value: impl Into<PathBuf>) -> Self {
        self.built.credentials_path(value).into_builder()
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[must_use]
    pub fn build(self) -> WorkloadIdentity
    where
        R: IsSet,
        O: IsSet,
        T: IsSet,
    {
        self.built
    }
}

impl WorkloadIdentity {
    /// Creates a builder that sets each field by name.
    /// [`build`](WorkloadIdentityBuilder::build) compiles only after all required fields are set.
    pub fn builder() -> WorkloadIdentityBuilder<(
        Unset<field::federation_rule_id>,
        Unset<field::organization_id>,
        Unset<field::identity_token>,
    )> {
        let blank = Self {
            federation_rule_id: String::new(),
            organization_id: String::new(),
            service_account_id: None,
            workspace_id: None,
            identity_token: IdentityToken::new(""),
            base_url: None,
            cache_file: None,
        };
        blank.into_builder()
    }

    fn into_builder<S>(self) -> WorkloadIdentityBuilder<S> {
        WorkloadIdentityBuilder {
            built: self,
            state: PhantomData,
        }
    }
}

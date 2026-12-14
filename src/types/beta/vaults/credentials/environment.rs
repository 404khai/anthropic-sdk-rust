// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Environment variable credential details. The secret value is never returned.
///
/// On the wire: a JSON object with `"type": "environment_variable"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "environment_variable")]
#[non_exhaustive]
pub struct BetaManagedAgentsEnvironmentVariableAuthResponse {
    /// Where in the outbound request the secret value is substituted.
    #[wire(lazy)]
    pub injection_location: BetaManagedAgentsInjectionLocationResponse,
    /// Outbound hosts the secret value is substituted on.
    #[wire(lazy)]
    pub networking: BetaManagedAgentsCredentialNetworkingResponse,
    /// Name of the environment variable.
    pub secret_name: String,
    pub(crate) rest: Rest,
}

/// Parameters for creating an environment variable credential.
///
/// On the wire: a JSON object with `"type": "environment_variable"`.
#[derive(Clone, Object)]
#[wire(request, tag = "environment_variable")]
#[non_exhaustive]
pub struct BetaManagedAgentsEnvironmentVariableCreateParams {
    /// Outbound hosts the secret value is substituted on.
    pub networking: BetaManagedAgentsCredentialNetworkingParams,
    /// Name of the environment variable. Immutable after create.
    pub secret_name: String,
    /// The secret to substitute into the agent's outbound requests. It's write-only and never returned
    /// in responses.
    #[wire(secret)]
    pub secret_value: String,
    /// Where in the outbound request the secret value may be substituted.
    pub injection_location: Option<BetaManagedAgentsInjectionLocationParams>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsEnvironmentVariableCreateParams {
    /// Where in the outbound request the secret value may be substituted.
    #[must_use]
    pub fn injection_location(
        mut self,
        value: impl crate::IntoOption<BetaManagedAgentsInjectionLocationParams>,
    ) -> Self {
        self.injection_location = value.into_option();
        self
    }
}

/// A builder for [`BetaManagedAgentsEnvironmentVariableCreateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `secret_name`
/// - `secret_value`
/// - `networking`
#[must_use]
pub struct BetaManagedAgentsEnvironmentVariableCreateParamsBuilder<_S>(
    BetaManagedAgentsEnvironmentVariableCreateParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum secret_name {}

    #[derive(Debug)]
    pub enum secret_value {}

    #[derive(Debug)]
    pub enum networking {}

    impl BetaManagedAgentsEnvironmentVariableCreateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaManagedAgentsEnvironmentVariableCreateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaManagedAgentsEnvironmentVariableCreateParamsBuilder<(
            Unset<secret_name>,
            Unset<secret_value>,
            Unset<networking>,
        )> {
            let blank = Self {
                networking: Wire::empty(),
                secret_name: Wire::empty(),
                secret_value: Wire::empty(),
                injection_location: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaManagedAgentsEnvironmentVariableCreateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3> BetaManagedAgentsEnvironmentVariableCreateParamsBuilder<(_S1, _S2, _S3)> {
    /// Outbound hosts the secret value is substituted on.
    #[inline]
    pub fn networking(
        mut self,
        value: impl Into<BetaManagedAgentsCredentialNetworkingParams>,
    ) -> BetaManagedAgentsEnvironmentVariableCreateParamsBuilder<(_S1, _S2, Set)> {
        self.0.networking = value.into();
        BetaManagedAgentsEnvironmentVariableCreateParamsBuilder(self.0, PhantomData)
    }

    /// Name of the environment variable. Immutable after create.
    #[inline]
    pub fn secret_name(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsEnvironmentVariableCreateParamsBuilder<(Set, _S2, _S3)> {
        self.0.secret_name = value.into();
        BetaManagedAgentsEnvironmentVariableCreateParamsBuilder(self.0, PhantomData)
    }

    /// The secret to substitute into the agent's outbound requests. It's write-only and never returned
    /// in responses.
    #[inline]
    pub fn secret_value(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsEnvironmentVariableCreateParamsBuilder<(_S1, Set, _S3)> {
        self.0.secret_value = value.into();
        BetaManagedAgentsEnvironmentVariableCreateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaManagedAgentsEnvironmentVariableCreateParams
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
    {
        self.0
    }
}

impl<_S> BetaManagedAgentsEnvironmentVariableCreateParamsBuilder<_S> {
    /// Where in the outbound request the secret value may be substituted.
    #[inline]
    pub fn injection_location(
        mut self,
        value: impl crate::IntoOption<BetaManagedAgentsInjectionLocationParams>,
    ) -> Self {
        self.0 = self.0.injection_location(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaManagedAgentsEnvironmentVariableCreateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaManagedAgentsEnvironmentVariableCreateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaManagedAgentsEnvironmentVariableCreateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaManagedAgentsEnvironmentVariableCreateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for updating an environment variable credential. `secret_name` is immutable.
///
/// On the wire: a JSON object with `"type": "environment_variable"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "environment_variable")]
#[non_exhaustive]
pub struct BetaManagedAgentsEnvironmentVariableUpdateParams {
    /// Updated injection location.
    pub injection_location: Option<BetaManagedAgentsInjectionLocationUpdateParams>,
    /// The new networking scope, which replaces the stored one as a whole.
    pub networking: Nullable<BetaManagedAgentsCredentialNetworkingParams>,
    /// The new secret value to replace the stored one.
    #[wire(secret)]
    pub secret_value: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsEnvironmentVariableUpdateParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Updated injection location.
    #[must_use]
    pub fn injection_location(
        mut self,
        value: impl crate::IntoOption<BetaManagedAgentsInjectionLocationUpdateParams>,
    ) -> Self {
        self.injection_location = value.into_option();
        self
    }

    /// The new networking scope, which replaces the stored one as a whole.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn networking(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsCredentialNetworkingParams>,
    ) -> Self {
        self.networking = value.into();
        self
    }

    /// The new secret value to replace the stored one.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn secret_value(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.secret_value = value.into();
        self
    }
}

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Carried by the [`BetaAnalyticsActor::Federated`] variant.
///
/// On the wire: a JSON object with `"type": "federated_actor"`.
///
/// [`BetaAnalyticsActor::Federated`]: variant@crate::types::beta::organization::analytics::BetaAnalyticsActor::Federated
#[derive(Clone, Object)]
#[wire(reply, tag = "federated_actor")]
#[non_exhaustive]
pub struct BetaAnalyticsFederatedActor {
    /// The trusted provider that asserted the caller's identity.
    #[wire(lazy)]
    pub provider: BetaAnalyticsFederatedActorProvider,
    /// The provider's identifier for the caller: on `aws`, the IAM principal ARN (one role is one actor
    /// across its sessions); on `gcp`, the caller's IAM principal identifier as Google Cloud reports
    /// it, such as `serviceAccount:<email>`, `user:<email>`, or a `principal://...` URI.
    #[wire(required)]
    pub subject: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaAnalyticsFederatedActorProvider::Aws`] variant.
///
/// On the wire: a JSON object with `"type": "aws"`.
///
/// [`BetaAnalyticsFederatedActorProvider::Aws`]: variant@crate::types::beta::organization::analytics::BetaAnalyticsFederatedActorProvider::Aws
#[derive(Clone, Object)]
#[wire(reply, tag = "aws")]
#[non_exhaustive]
pub struct BetaAnalyticsFederatedActorAwsProvider {
    /// The AWS account the organization is bound to.
    pub account_id: String,
    /// The AWS-signed ARN of the IAM principal that made the requests.
    pub signed_principal: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaAnalyticsFederatedActorProvider::Azure`] variant.
///
/// On the wire: a JSON object with `"type": "azure"`.
///
/// [`BetaAnalyticsFederatedActorProvider::Azure`]: variant@crate::types::beta::organization::analytics::BetaAnalyticsFederatedActorProvider::Azure
#[derive(Clone, Object)]
#[wire(reply, tag = "azure")]
#[non_exhaustive]
pub struct BetaAnalyticsFederatedActorAzureProvider {
    /// The Azure subscription the organization is bound to.
    pub subscription_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaAnalyticsFederatedActorProvider::Gcp`] variant.
///
/// On the wire: a JSON object with `"type": "gcp"`.
///
/// [`BetaAnalyticsFederatedActorProvider::Gcp`]: variant@crate::types::beta::organization::analytics::BetaAnalyticsFederatedActorProvider::Gcp
#[derive(Clone, Object)]
#[wire(reply, tag = "gcp")]
#[non_exhaustive]
pub struct BetaAnalyticsFederatedActorGcpProvider {
    /// The Google Cloud project the organization is bound to.
    pub project_number: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaAnalyticsFederatedActorProvider::Oidc`] variant.
///
/// On the wire: a JSON object with `"type": "oidc"`.
///
/// [`BetaAnalyticsFederatedActorProvider::Oidc`]: variant@crate::types::beta::organization::analytics::BetaAnalyticsFederatedActorProvider::Oidc
#[derive(Clone, Object)]
#[wire(reply, tag = "oidc")]
#[non_exhaustive]
pub struct BetaAnalyticsFederatedActorOidcProvider {
    /// The federation issuer's URL.
    #[wire(required)]
    pub issuer: Option<String>,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaAnalyticsFederatedActor::provider`] field.
///
/// [`BetaAnalyticsFederatedActor::provider`]: field@crate::types::beta::organization::analytics::BetaAnalyticsFederatedActor::provider
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaAnalyticsFederatedActorProvider {
    /// `"type": "aws"`
    #[wire("aws")]
    Aws(BetaAnalyticsFederatedActorAwsProvider),
    /// `"type": "azure"`
    #[wire("azure")]
    Azure(BetaAnalyticsFederatedActorAzureProvider),
    /// `"type": "gcp"`
    #[wire("gcp")]
    Gcp(BetaAnalyticsFederatedActorGcpProvider),
    /// `"type": "oidc"`
    #[wire("oidc")]
    Oidc(BetaAnalyticsFederatedActorOidcProvider),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaAnalyticsFederatedActorProvider {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Aws(_) => "aws",
            Self::Azure(_) => "azure",
            Self::Gcp(_) => "gcp",
            Self::Oidc(_) => "oidc",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaAnalyticsFederatedActorAwsProvider> for BetaAnalyticsFederatedActorProvider {
    #[inline]
    fn from(value: BetaAnalyticsFederatedActorAwsProvider) -> Self {
        Self::Aws(value)
    }
}

impl From<BetaAnalyticsFederatedActorAzureProvider> for BetaAnalyticsFederatedActorProvider {
    #[inline]
    fn from(value: BetaAnalyticsFederatedActorAzureProvider) -> Self {
        Self::Azure(value)
    }
}

impl From<BetaAnalyticsFederatedActorGcpProvider> for BetaAnalyticsFederatedActorProvider {
    #[inline]
    fn from(value: BetaAnalyticsFederatedActorGcpProvider) -> Self {
        Self::Gcp(value)
    }
}

impl From<BetaAnalyticsFederatedActorOidcProvider> for BetaAnalyticsFederatedActorProvider {
    #[inline]
    fn from(value: BetaAnalyticsFederatedActorOidcProvider) -> Self {
        Self::Oidc(value)
    }
}

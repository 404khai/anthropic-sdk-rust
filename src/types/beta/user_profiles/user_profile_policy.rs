// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// A recorded policy attestation and how the platform established it, discriminated by `type`: `list`,
/// `policy` or `unspecified`. Treat a `type` you do not recognize as `unspecified`; more may be added.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaUserProfilePolicyAttestation {
    /// The platform found the end customer in a version of the attestation key's eligibility list.
    ///
    /// `"type": "list"`
    #[wire("list")]
    List(BetaUserProfilePolicyAttestationListMatch),
    /// The platform itself applied the definition in the attestation key's policy. Only platforms that
    /// Anthropic has approved to apply the definition themselves may use this type. Others use `list`.
    ///
    /// `"type": "policy"`
    #[wire("policy")]
    Policy(BetaUserProfilePolicyAttestationDefinition),
    /// The attestation was recorded without saying how it was established.
    ///
    /// `"type": "unspecified"`
    #[wire("unspecified")]
    Unspecified(BetaUserProfilePolicyAttestationUnspecified),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaUserProfilePolicyAttestation {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::List(_) => "list",
            Self::Policy(_) => "policy",
            Self::Unspecified(_) => "unspecified",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaUserProfilePolicyAttestationListMatch> for BetaUserProfilePolicyAttestation {
    #[inline]
    fn from(value: BetaUserProfilePolicyAttestationListMatch) -> Self {
        Self::List(value)
    }
}

impl From<BetaUserProfilePolicyAttestationDefinition> for BetaUserProfilePolicyAttestation {
    #[inline]
    fn from(value: BetaUserProfilePolicyAttestationDefinition) -> Self {
        Self::Policy(value)
    }
}

impl From<BetaUserProfilePolicyAttestationUnspecified> for BetaUserProfilePolicyAttestation {
    #[inline]
    fn from(value: BetaUserProfilePolicyAttestationUnspecified) -> Self {
        Self::Unspecified(value)
    }
}

/// The platform itself applied the definition in the attestation key's policy. Only platforms that Anthropic
/// has approved to apply the definition themselves may use this type. Others use `list`.
///
/// On the wire: a JSON object with `"type": "policy"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "policy")]
#[non_exhaustive]
pub struct BetaUserProfilePolicyAttestationDefinition {
    pub(crate) rest: Rest,
}

impl BetaUserProfilePolicyAttestationDefinition {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The platform found the end customer in a version of the attestation key's eligibility list.
///
/// On the wire: a JSON object with `"type": "list"`.
#[derive(Clone, Object)]
#[wire(both, tag = "list")]
#[non_exhaustive]
pub struct BetaUserProfilePolicyAttestationListMatch {
    /// ID of the version of the attestation key's eligibility list in which the platform found the end
    /// customer, prefixed `elst_`.
    pub eligibility_list_id: String,
    pub(crate) rest: Rest,
}

impl BetaUserProfilePolicyAttestationListMatch {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(eligibility_list_id: impl Into<String>) -> Self {
        Self {
            eligibility_list_id: eligibility_list_id.into(),
            rest: Rest::NONE,
        }
    }
}

/// A policy attestation to record and how the platform established it, discriminated by `type`: `list`
/// or `policy`.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaUserProfilePolicyAttestationParams {
    /// The platform found the end customer in a version of the attestation key's eligibility list.
    ///
    /// `"type": "list"`
    #[wire("list")]
    List(BetaUserProfilePolicyAttestationListMatch),
    /// The platform itself applied the definition in the attestation key's policy. Only platforms that
    /// Anthropic has approved to apply the definition themselves may use this type. Others use `list`.
    ///
    /// `"type": "policy"`
    #[wire("policy")]
    Policy(BetaUserProfilePolicyAttestationDefinition),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaUserProfilePolicyAttestationParams {
    /// Creates a value whose `type` field is `list`.
    ///
    /// The platform found the end customer in a version of the attestation key's eligibility list.
    #[must_use]
    pub fn list(eligibility_list_id: impl Into<String>) -> Self {
        Self::List(BetaUserProfilePolicyAttestationListMatch::new(
            eligibility_list_id,
        ))
    }

    /// Creates a value whose `type` field is `policy`.
    ///
    /// The platform itself applied the definition in the attestation key's policy. Only platforms that
    /// Anthropic has approved to apply the definition themselves may use this type. Others use `list`.
    #[must_use]
    #[inline]
    pub fn policy() -> Self {
        Self::Policy(BetaUserProfilePolicyAttestationDefinition::new())
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::List(_) => "list",
            Self::Policy(_) => "policy",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaUserProfilePolicyAttestationListMatch> for BetaUserProfilePolicyAttestationParams {
    #[inline]
    fn from(value: BetaUserProfilePolicyAttestationListMatch) -> Self {
        Self::List(value)
    }
}

impl From<BetaUserProfilePolicyAttestationDefinition> for BetaUserProfilePolicyAttestationParams {
    #[inline]
    fn from(value: BetaUserProfilePolicyAttestationDefinition) -> Self {
        Self::Policy(value)
    }
}

impl TryFrom<serde_json::Value> for BetaUserProfilePolicyAttestationParams {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: serde_json::Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

/// The attestation was recorded without saying how it was established.
///
/// On the wire: a JSON object with `"type": "unspecified"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "unspecified")]
#[non_exhaustive]
pub struct BetaUserProfilePolicyAttestationUnspecified {
    pub(crate) rest: Rest,
}

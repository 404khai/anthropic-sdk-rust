// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, marker::PhantomData};

use serde_json::Value;
use wire_derive::Object;

use crate::{
    IntoParams, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::beta::{
        AnthropicBeta,
        organization::plugins::{
            BetaPluginActor, BetaPluginComponent, BetaPluginContentScan, BetaPluginReach,
        },
    },
    wire::{Rest, Wire},
};

/// Returned by [`Versions::create`] and [`Versions::retrieve`].
///
/// Also the item type of pages returned by [`Versions::list`].
///
/// On the wire: a JSON object with `"type": "plugin_version"`.
///
/// [`Versions::create`]: crate::resources::beta::organization::plugins::versions::Versions::create
/// [`Versions::retrieve`]: crate::resources::beta::organization::plugins::versions::Versions::retrieve
/// [`Versions::list`]: crate::resources::beta::organization::plugins::versions::Versions::list
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "plugin_version")]
#[non_exhaustive]
pub struct BetaPluginVersion {
    /// The version's ID.
    pub id: String,
    /// What the version contains; null when not enumerated.
    #[wire(required, lazy)]
    pub components: Option<Vec<BetaPluginComponent>>,
    /// This version's content scan; null when it has not been scanned.
    #[wire(required, lazy)]
    pub content_scan: Option<BetaPluginContentScan>,
    /// RFC 3339\.
    pub created_at: Timestamp,
    /// Who uploaded this version; null when not recorded.
    #[wire(required, lazy)]
    pub created_by: Option<BetaPluginActor>,
    /// The manifest's description; null when it declares none. The value can be longer than 500 characters,
    /// the limit on `description` in an uploaded manifest. A description that the manifest takes from
    /// a `SKILL.md` is cut to its first 500 characters. So if the manifest's description is the first
    /// 500 characters of exactly one distinct skill `description` in `components`, that skill `description`
    /// is returned instead.
    #[wire(required)]
    pub description: Option<String>,
    /// The manifest's display name; null when it declares none.
    #[wire(required)]
    pub display_name: Option<String>,
    /// The manifest's `version`, normalized for display: one leading `v` or `V` is dropped, and the result
    /// is returned only if it is 1 to 64 characters, starts with a digit, and uses only ASCII letters,
    /// digits, `.`, `+`, and `-`; otherwise `null`. For example, `"v1.4.0"` is returned as `"1.4.0"`,
    /// and `"latest"` as `null`. For a synchronized plugin, the `version` of its `marketplace.json`
    /// entry can take the place of the manifest's `version`. It is also `null` for a version stored before
    /// claude.ai began recording this field (August 2026).
    #[wire(required)]
    pub manifest_version: Option<String>,
    /// The Plugin's ID.
    pub plugin_id: String,
    /// How far the version reaches: `remote`, `privileged`, `contained`, or `null`, as defined on the
    /// Plugin's `reach`.
    #[wire(required)]
    pub reach: Option<BetaPluginReach>,
    /// As supplied with the upload; null when none were supplied.
    #[wire(required)]
    pub release_notes: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaPluginVersion {
    /// Returns the id of the request that produced this value. Include it when you report a
    /// problem with the request.
    ///
    /// Returns `None` if the response had no request id, or if the value is not the result of an
    /// API method. Examples are a value that you built or deserialized yourself, the result of a
    /// custom request, and a value nested inside a response.
    #[inline]
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?.request_id.as_deref()
    }

    /// Returns the `anthropic-workspace-id` header of the response that this value came from.
    #[doc(alias = "workspace_id")]
    #[inline]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?
            .request_workspace_id
            .as_deref()
    }
}

/// Parameters for [`Versions::create`](crate::resources::beta::organization::plugins::versions::Versions::create).
///
/// Contains an [`Upload`](crate::Upload), which may own a stream, so this struct implements neither `Clone`
/// nor `PartialEq`. Build a new value for each call.
#[derive(Object)]
#[wire(upload)]
#[non_exhaustive]
pub struct VersionCreateParams {
    /// ID of the Plugin (prefixed `plugin_`).
    #[wire(beside)]
    pub plugin_id: String,
    /// The version's files: one part per file, the part's filename being the file's path within the
    /// Plugin (for example `skills/review-pr/SKILL.md`), or a single `.zip` or `.plugin` archive holding
    /// them all. On the wire each part is named `files[]`, and a part named plain `files` is not read;
    /// with cURL, `-F 'files[]=@SKILL.md;filename=skills/review-pr/SKILL.md'`. The files must include
    /// the manifest, `.claude-plugin/plugin.json`.
    #[wire(beside)]
    pub files: Vec<crate::Upload>,
    /// Release notes stored with the version and shown in its version history in claude.ai; up to 5,000 characters.
    pub release_notes: Option<String>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl VersionCreateParams {
    /// Release notes stored with the version and shown in its version history in claude.ai; up to 5,000 characters.
    #[must_use]
    pub fn release_notes(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.release_notes = value.into_option();
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`files`](field@Self::files).
    #[must_use]
    pub fn add_file(mut self, value: impl Into<crate::Upload>) -> Self {
        self.files.push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }

    /// Builds the `multipart/form-data` body: the fields as text
    /// parts, then each upload as a file part.
    #[inline]
    pub(crate) fn into_form(self) -> crate::multipart::Form {
        let mut form = crate::multipart::Form::new();
        form.fields(crate::wire::view_of(&self));
        form.files("files", self.files);
        form
    }
}

/// A builder for [`VersionCreateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `plugin_id`
/// - `files`
#[must_use]
pub struct VersionCreateParamsBuilder<_S>(VersionCreateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum plugin_id {}

    #[derive(Debug)]
    pub enum files {}

    impl VersionCreateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](VersionCreateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> VersionCreateParamsBuilder<(Unset<plugin_id>, Unset<files>)> {
            let blank = Self {
                plugin_id: Wire::empty(),
                files: Vec::new(),
                release_notes: Wire::empty(),
                betas: Wire::empty(),
                rest: Rest::NONE,
            };
            VersionCreateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> VersionCreateParamsBuilder<(_S1, _S2)> {
    /// Sets [`plugin_id`](field@VersionCreateParams::plugin_id).
    #[inline]
    pub fn plugin_id(mut self, value: impl Into<String>) -> VersionCreateParamsBuilder<(Set, _S2)> {
        self.0.plugin_id = value.into();
        VersionCreateParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`files`](field@VersionCreateParams::files).
    #[inline]
    pub fn files(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::Upload>>,
    ) -> VersionCreateParamsBuilder<(_S1, Set)> {
        self.0.files = value.into_iter().map(Into::into).collect();
        VersionCreateParamsBuilder(self.0, PhantomData)
    }

    /// Appends to [`files`](field@VersionCreateParams::files).
    #[inline]
    pub fn add_file(
        mut self,
        value: impl Into<crate::Upload>,
    ) -> VersionCreateParamsBuilder<(_S1, Set)> {
        self.0 = self.0.add_file(value);
        VersionCreateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> VersionCreateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> VersionCreateParamsBuilder<_S> {
    /// Release notes stored with the version and shown in its version history in claude.ai; up to 5,000 characters.
    #[inline]
    pub fn release_notes(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.release_notes(value);
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@VersionCreateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`VersionCreateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::fmt::Debug for VersionCreateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("VersionCreateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Versions::retrieve`](crate::resources::beta::organization::plugins::versions::Versions::retrieve).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct VersionRetrieveParams {
    /// ID of the Plugin (prefixed `plugin_`).
    pub plugin_id: String,
    /// ID of the Plugin Version (prefixed `pluginver_`), or `latest` for the newest one.
    pub version: String,
    /// For a `read:org_audit` or `read:compliance_org_data` key created for all of a parent organization's
    /// linked organizations: a child organization of that parent to read instead of the organization
    /// the key was created in, given as the organization's UUID or its `org_`-prefixed ID. A value that
    /// is neither returns a 400; an organization that is not a child of the key's parent, or where the
    /// Plugins API is not available, returns a 404\. Any other key may pass only its own organization's
    /// ID here; another organization returns a 404\. A key with no organization of its own must always
    /// pass `organization_id`.
    ///
    /// Sent as the `organization_id` query parameter.
    pub organization_id: Option<String>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl VersionRetrieveParams {
    /// For a `read:org_audit` or `read:compliance_org_data` key created for all of a parent organization's
    /// linked organizations: a child organization of that parent to read instead of the organization
    /// the key was created in, given as the organization's UUID or its `org_`-prefixed ID. A value that
    /// is neither returns a 400; an organization that is not a child of the key's parent, or where the
    /// Plugins API is not available, returns a 404\. Any other key may pass only its own organization's
    /// ID here; another organization returns a 404\. A key with no organization of its own must always
    /// pass `organization_id`.
    #[must_use]
    pub fn organization_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.organization_id = value.into_option();
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// A builder for [`VersionRetrieveParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `plugin_id`
/// - `version`
#[must_use]
pub struct VersionRetrieveParamsBuilder<_S>(VersionRetrieveParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum plugin_id {}

    #[derive(Debug)]
    pub enum version {}

    impl VersionRetrieveParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](VersionRetrieveParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> VersionRetrieveParamsBuilder<(Unset<plugin_id>, Unset<version>)> {
            let blank = Self {
                plugin_id: Wire::empty(),
                version: Wire::empty(),
                organization_id: Wire::empty(),
                betas: Wire::empty(),
            };
            VersionRetrieveParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> VersionRetrieveParamsBuilder<(_S1, _S2)> {
    /// Sets [`plugin_id`](field@VersionRetrieveParams::plugin_id).
    #[inline]
    pub fn plugin_id(
        mut self,
        value: impl Into<String>,
    ) -> VersionRetrieveParamsBuilder<(Set, _S2)> {
        self.0.plugin_id = value.into();
        VersionRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`version`](field@VersionRetrieveParams::version).
    #[inline]
    pub fn version(mut self, value: impl Into<String>) -> VersionRetrieveParamsBuilder<(_S1, Set)> {
        self.0.version = value.into();
        VersionRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> VersionRetrieveParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> VersionRetrieveParamsBuilder<_S> {
    /// For a `read:org_audit` or `read:compliance_org_data` key created for all of a parent organization's
    /// linked organizations: a child organization of that parent to read instead of the organization
    /// the key was created in, given as the organization's UUID or its `org_`-prefixed ID. A value that
    /// is neither returns a 400; an organization that is not a child of the key's parent, or where the
    /// Plugins API is not available, returns a 404\. Any other key may pass only its own organization's
    /// ID here; another organization returns a 404\. A key with no organization of its own must always
    /// pass `organization_id`.
    #[inline]
    pub fn organization_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.organization_id(value);
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@VersionRetrieveParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for VersionRetrieveParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for VersionRetrieveParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("VersionRetrieveParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Versions::list`](crate::resources::beta::organization::plugins::versions::Versions::list).
///
/// `plugin_id` is the only required value, so the method also accepts it alone: `list("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct VersionListParams {
    /// ID of the Plugin (prefixed `plugin_`).
    pub plugin_id: String,
    /// Number of items to return per page.
    ///
    /// Defaults to `20`. Ranges from `1` to `1000`.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// For a `read:org_audit` or `read:compliance_org_data` key created for all of a parent organization's
    /// linked organizations: a child organization of that parent to read instead of the organization
    /// the key was created in, given as the organization's UUID or its `org_`-prefixed ID. A value that
    /// is neither returns a 400; an organization that is not a child of the key's parent, or where the
    /// Plugins API is not available, returns a 404\. Any other key may pass only its own organization's
    /// ID here; another organization returns a 404\. A key with no organization of its own must always
    /// pass `organization_id`.
    ///
    /// Sent as the `organization_id` query parameter.
    pub organization_id: Option<String>,
    /// Optionally set to the `next_page` token from the previous response.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl VersionListParams {
    /// Creates the params from the required `plugin_id`.
    #[must_use]
    pub fn new(plugin_id: impl Into<String>) -> Self {
        Self {
            plugin_id: plugin_id.into(),
            limit: None,
            organization_id: None,
            page: None,
            betas: None,
        }
    }

    /// Number of items to return per page.
    ///
    /// See the [`limit`](field@Self::limit) field for details.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// For a `read:org_audit` or `read:compliance_org_data` key created for all of a parent organization's
    /// linked organizations: a child organization of that parent to read instead of the organization
    /// the key was created in, given as the organization's UUID or its `org_`-prefixed ID. A value that
    /// is neither returns a 400; an organization that is not a child of the key's parent, or where the
    /// Plugins API is not available, returns a 404\. Any other key may pass only its own organization's
    /// ID here; another organization returns a 404\. A key with no organization of its own must always
    /// pass `organization_id`.
    #[must_use]
    pub fn organization_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.organization_id = value.into_option();
        self
    }

    /// Optionally set to the `next_page` token from the previous response.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<VersionListParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<VersionListParams> {
        VersionListParams::new(self)
    }
}

impl IntoParams<VersionListParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<VersionListParams> {
        VersionListParams::new(self)
    }
}

impl IntoParams<VersionListParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<VersionListParams> {
        VersionListParams::new(self)
    }
}

/// Parameters for [`Versions::download`](crate::resources::beta::organization::plugins::versions::Versions::download).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct VersionDownloadParams {
    /// ID of the Plugin (prefixed `plugin_`).
    pub plugin_id: String,
    /// ID of the Plugin Version (prefixed `pluginver_`). `latest` is not accepted here.
    pub version: String,
    /// For a `read:org_audit` or `read:compliance_org_data` key created for all of a parent organization's
    /// linked organizations: a child organization of that parent to read instead of the organization
    /// the key was created in, given as the organization's UUID or its `org_`-prefixed ID. A value that
    /// is neither returns a 400; an organization that is not a child of the key's parent, or where the
    /// Plugins API is not available, returns a 404\. Any other key may pass only its own organization's
    /// ID here; another organization returns a 404\. A key with no organization of its own must always
    /// pass `organization_id`.
    ///
    /// Sent as the `organization_id` query parameter.
    pub organization_id: Option<String>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl VersionDownloadParams {
    /// For a `read:org_audit` or `read:compliance_org_data` key created for all of a parent organization's
    /// linked organizations: a child organization of that parent to read instead of the organization
    /// the key was created in, given as the organization's UUID or its `org_`-prefixed ID. A value that
    /// is neither returns a 400; an organization that is not a child of the key's parent, or where the
    /// Plugins API is not available, returns a 404\. Any other key may pass only its own organization's
    /// ID here; another organization returns a 404\. A key with no organization of its own must always
    /// pass `organization_id`.
    #[must_use]
    pub fn organization_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.organization_id = value.into_option();
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// A builder for [`VersionDownloadParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `plugin_id`
/// - `version`
#[must_use]
pub struct VersionDownloadParamsBuilder<_S>(VersionDownloadParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum plugin_id {}

    #[derive(Debug)]
    pub enum version {}

    impl VersionDownloadParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](VersionDownloadParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> VersionDownloadParamsBuilder<(Unset<plugin_id>, Unset<version>)> {
            let blank = Self {
                plugin_id: Wire::empty(),
                version: Wire::empty(),
                organization_id: Wire::empty(),
                betas: Wire::empty(),
            };
            VersionDownloadParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> VersionDownloadParamsBuilder<(_S1, _S2)> {
    /// Sets [`plugin_id`](field@VersionDownloadParams::plugin_id).
    #[inline]
    pub fn plugin_id(
        mut self,
        value: impl Into<String>,
    ) -> VersionDownloadParamsBuilder<(Set, _S2)> {
        self.0.plugin_id = value.into();
        VersionDownloadParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`version`](field@VersionDownloadParams::version).
    #[inline]
    pub fn version(mut self, value: impl Into<String>) -> VersionDownloadParamsBuilder<(_S1, Set)> {
        self.0.version = value.into();
        VersionDownloadParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> VersionDownloadParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> VersionDownloadParamsBuilder<_S> {
    /// For a `read:org_audit` or `read:compliance_org_data` key created for all of a parent organization's
    /// linked organizations: a child organization of that parent to read instead of the organization
    /// the key was created in, given as the organization's UUID or its `org_`-prefixed ID. A value that
    /// is neither returns a 400; an organization that is not a child of the key's parent, or where the
    /// Plugins API is not available, returns a 404\. Any other key may pass only its own organization's
    /// ID here; another organization returns a 404\. A key with no organization of its own must always
    /// pass `organization_id`.
    #[inline]
    pub fn organization_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.organization_id(value);
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@VersionDownloadParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for VersionDownloadParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for VersionDownloadParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("VersionDownloadParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl VersionCreateParams {
    #[inline]
    pub(crate) fn into_request(self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/plugins/{}/versions",
            crate::dispatch::path_segment("plugin_id", &self.plugin_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.plugins.versions.create",
                    "/v1/organizations/plugins/{plugin_id}/versions",
                )
                .path_ids(&["anthropic.organization.plugin.id"])
                .created_id("anthropic.organization.plugin.version.id", "id")
            },
            http::Method::POST,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")])
        .form(self.into_form()))
    }
}

impl VersionRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/plugins/{}/versions/{}",
            crate::dispatch::path_segment("plugin_id", &self.plugin_id)?,
            crate::dispatch::path_segment("version", &self.version)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.plugins.versions.retrieve",
                    "/v1/organizations/plugins/{plugin_id}/versions/{version}",
                )
                .query(&["organization_id"])
                .path_ids(&[
                    "anthropic.organization.plugin.id",
                    "anthropic.organization.plugin.version.id",
                ])
            },
            http::Method::GET,
            path,
        )
        .query("organization_id", &self.organization_id)
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")]))
    }
}

impl VersionListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/plugins/{}/versions",
            crate::dispatch::path_segment("plugin_id", &self.plugin_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.plugins.versions.list",
                    "/v1/organizations/plugins/{plugin_id}/versions",
                )
                .query(&["limit", "organization_id", "page"])
                .path_ids(&["anthropic.organization.plugin.id"])
            },
            http::Method::GET,
            path,
        )
        .query("limit", &self.limit)
        .query("organization_id", &self.organization_id)
        .query("page", &self.page)
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")]))
    }
}

impl VersionDownloadParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/plugins/{}/versions/{}/content",
            crate::dispatch::path_segment("plugin_id", &self.plugin_id)?,
            crate::dispatch::path_segment("version", &self.version)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.plugins.versions.download",
                    "/v1/organizations/plugins/{plugin_id}/versions/{version}/content",
                )
                .query(&["organization_id"])
                .path_ids(&[
                    "anthropic.organization.plugin.id",
                    "anthropic.organization.plugin.version.id",
                ])
            },
            http::Method::GET,
            path,
        )
        .query("organization_id", &self.organization_id)
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")]))
    }
}

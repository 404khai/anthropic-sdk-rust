// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{
    IntoParams,
    call::Call,
    pagination::Page,
    types::user_profiles::{
        DeletedUserProfile, UserProfile, UserProfileCreateParams, UserProfileDeleteParams,
        UserProfileListParams, UserProfileRetrieveParams, UserProfileUpdateParams,
    },
};

/// A client for Google Cloud, with the methods that it supports.
///
/// It is cheap to clone. For code that should work with any [platform](crate::platforms), `as_ref()`
/// and `into()` give the underlying [`Client`](crate::Client), which has every method of the API. There,
/// a method that this platform is known not to support fails with [`RequestError::Unsupported`](crate::error::RequestError::Unsupported)
/// before anything is sent.
#[doc(alias = "GoogleCloudClient")]
#[doc(alias = "AnthropicGoogleCloud")]
#[derive(Clone, Debug)]
pub struct Client(pub(crate) crate::Client);

impl Client {
    /// Returns a handle to the `messages` resource.
    #[must_use]
    pub fn messages(&self) -> crate::resources::messages::Messages {
        self.0.messages()
    }

    /// Returns a handle to the `models` resource.
    #[must_use]
    pub fn models(&self) -> crate::resources::models::Models {
        self.0.models()
    }

    /// Returns a handle to the `files` resource.
    #[must_use]
    pub fn files(&self) -> crate::resources::files::Files {
        self.0.files()
    }

    /// Returns a handle to the `skills` resource.
    #[must_use]
    pub fn skills(&self) -> crate::resources::skills::Skills {
        self.0.skills()
    }

    /// Returns a handle to the `user_profiles` resource.
    ///
    /// Register the end customers that your platform serves, so each request can name who it's for.
    /// To get started, see the [User profiles guide](https://platform.claude.com/docs/en/manage-claude/user-profiles).
    ///
    /// Only the methods that Google Cloud supports are available.
    #[must_use]
    pub fn user_profiles(&self) -> UserProfiles {
        UserProfiles(self.0.user_profiles())
    }

    /// Returns a handle to the `organization` resource.
    #[cfg(feature = "admin")]
    #[must_use]
    pub fn organization(&self) -> crate::resources::organization::Organization {
        self.0.organization()
    }

    /// Returns a handle to the `beta` resource.
    ///
    /// Only the methods that Google Cloud supports are available.
    ///
    /// **Beta:** this covers Anthropic beta features, and may change in a minor release. See the [versioning policy](crate#versioning-and-stability).
    #[must_use]
    pub fn beta(&self) -> Beta {
        Beta(self.0.beta())
    }

    /// Returns the base URL. See [`Client::base_url`](crate::Client::base_url).
    #[must_use]
    pub fn base_url(&self) -> &str {
        self.0.base_url()
    }

    /// Creates a custom `GET` request. See [`Client::get`](crate::Client::get).
    pub fn get<T: crate::call::FromResponse>(&self, path: impl Into<String>) -> crate::Call<T> {
        self.0.get(path)
    }

    /// Creates a custom `POST` request. See [`Client::post`](crate::Client::post).
    pub fn post<T: crate::call::FromResponse>(&self, path: impl Into<String>) -> crate::Call<T> {
        self.0.post(path)
    }

    /// Creates a custom `PUT` request. See [`Client::put`](crate::Client::put).
    pub fn put<T: crate::call::FromResponse>(&self, path: impl Into<String>) -> crate::Call<T> {
        self.0.put(path)
    }

    /// Creates a custom `PATCH` request. See [`Client::patch`](crate::Client::patch).
    pub fn patch<T: crate::call::FromResponse>(&self, path: impl Into<String>) -> crate::Call<T> {
        self.0.patch(path)
    }

    /// Creates a custom `DELETE` request. See [`Client::delete`](crate::Client::delete).
    pub fn delete<T: crate::call::FromResponse>(&self, path: impl Into<String>) -> crate::Call<T> {
        self.0.delete(path)
    }

    /// Creates a custom request with any HTTP method. See [`Client::request`](crate::Client::request).
    pub fn request<T: crate::call::FromResponse>(
        &self,
        method: crate::Method,
        path: impl Into<String>,
    ) -> crate::Call<T> {
        self.0.request(method, path)
    }

    /// Returns a copy of this client that applies `options` to every call. See [`Client::with_options`](crate::Client::with_options).
    #[must_use]
    pub fn with_options(&self, options: impl Into<crate::RequestOptions>) -> Self {
        Self(self.0.with_options(options))
    }

    /// Returns the timeout of each attempt, or `None` if the timeout is disabled. See [`Client::timeout`](crate::Client::timeout).
    #[must_use]
    pub fn timeout(&self) -> Option<std::time::Duration> {
        self.0.timeout()
    }

    /// Returns the maximum number of retries. See [`Client::max_retries`](crate::Client::max_retries).
    #[must_use]
    pub fn max_retries(&self) -> u32 {
        self.0.max_retries()
    }

    /// Returns the OpenTelemetry settings. See [`Client::open_telemetry`](crate::Client::open_telemetry).
    #[cfg(feature = "opentelemetry-0_33")]
    #[must_use]
    pub fn open_telemetry(&self) -> &crate::telemetry::OpenTelemetry {
        self.0.open_telemetry()
    }

    /// Returns the HTTP client, which another client's builder can share. See [`Client::http_client`](crate::Client::http_client).
    #[must_use]
    pub fn http_client(&self) -> crate::transport::SharedHttpClient {
        self.0.http_client()
    }

    /// Returns the timer for timeouts and retry delays. See [`Client::async_sleep`](crate::Client::async_sleep).
    #[must_use]
    pub fn async_sleep(&self) -> crate::transport::SharedAsyncSleep {
        self.0.async_sleep()
    }

    /// Returns the client's credential, so that you can authenticate a request that you send with
    /// another HTTP client.
    ///
    /// # Errors
    ///
    /// Fails in the same cases as [`Client::authorization`](crate::Client::authorization).
    pub async fn authorization(
        &self,
    ) -> Result<crate::credentials::Authorization, crate::error::RequestError> {
        self.0.authorization().await
    }
}

impl AsRef<crate::Client> for Client {
    fn as_ref(&self) -> &crate::Client {
        &self.0
    }
}

impl From<Client> for crate::Client {
    fn from(client: Client) -> Self {
        client.0
    }
}

/// The `beta` resources that Google Cloud supports in part.
pub mod beta;

/// The methods of [`UserProfiles`](crate::resources::user_profiles::UserProfiles) that Google Cloud supports.
#[derive(Clone, Debug)]
pub struct UserProfiles(pub(crate) crate::resources::user_profiles::UserProfiles);

impl UserProfiles {
    /// Returns a handle to the `user_profiles.action_urls` resource.
    #[must_use]
    pub fn action_urls(&self) -> crate::resources::user_profiles::action_urls::ActionUrls {
        self.0.action_urls()
    }

    /// Creates a user profile.
    ///
    /// Register one of your end customers and get the ID to send on the requests you make for them.
    ///
    /// See the [User profiles guide](https://platform.claude.com/docs/en/manage-claude/user-profiles#create-a-profile-for-each-end-customer)
    /// for what to send.
    ///
    /// `POST /v1/user_profiles`
    ///
    /// See [`create`](crate::resources::user_profiles::UserProfiles::create) for the full documentation.
    pub fn create(&self, params: impl IntoParams<UserProfileCreateParams>) -> Call<UserProfile> {
        self.0.create(params)
    }

    /// Gets a user profile by ID to check the details stored for it.
    ///
    /// See the [User profiles guide](https://platform.claude.com/docs/en/manage-claude/user-profiles)
    /// for how to set up and manage profiles.
    ///
    /// `GET /v1/user_profiles/{user_profile_id}`
    ///
    /// Accepts [`UserProfileRetrieveParams`], or `user_profile_id` alone instead of the struct, as in
    /// `retrieve("…")`. Use the struct to set optional parameters.
    ///
    /// See [`retrieve`](crate::resources::user_profiles::UserProfiles::retrieve) for the full documentation.
    pub fn retrieve(
        &self,
        params: impl IntoParams<UserProfileRetrieveParams>,
    ) -> Call<UserProfile> {
        self.0.retrieve(params)
    }

    /// Updates a user profile.
    ///
    /// Change the details of a user profile, leaving the fields that you don't send as they are.
    ///
    /// See the [User profiles guide](https://platform.claude.com/docs/en/manage-claude/user-profiles#update-a-profile)
    /// for how each field is updated.
    ///
    /// `POST /v1/user_profiles/{user_profile_id}`
    ///
    /// Accepts [`UserProfileUpdateParams`], or `user_profile_id` alone instead of the struct, as in `update("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// See [`update`](crate::resources::user_profiles::UserProfiles::update) for the full documentation.
    pub fn update(&self, params: impl IntoParams<UserProfileUpdateParams>) -> Call<UserProfile> {
        self.0.update(params)
    }

    /// Lists the user profiles in your organization, newest first by default.
    ///
    /// See the [User profiles guide](https://platform.claude.com/docs/en/manage-claude/user-profiles)
    /// for how to set up and manage profiles.
    ///
    /// `GET /v1/user_profiles`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// See [`list`](crate::resources::user_profiles::UserProfiles::list) for the full documentation.
    pub fn list(&self, params: impl IntoParams<UserProfileListParams>) -> Call<Page<UserProfile>> {
        self.0.list(params)
    }

    /// Deletes a user profile, for example when the end customer closes their account.
    ///
    /// Stop sending the profile's ID first. See the [User profiles guide](https://platform.claude.com/docs/en/manage-claude/user-profiles#delete-a-profile)
    /// for what happens after a delete.
    ///
    /// `DELETE /v1/user_profiles/{user_profile_id}`
    ///
    /// Accepts [`UserProfileDeleteParams`], or `user_profile_id` alone instead of the struct, as in `delete("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// See [`delete`](crate::resources::user_profiles::UserProfiles::delete) for the full documentation.
    pub fn delete(
        &self,
        params: impl IntoParams<UserProfileDeleteParams>,
    ) -> Call<DeletedUserProfile> {
        self.0.delete(params)
    }
}

/// The methods of [`Beta`](crate::resources::beta::Beta) that Google Cloud supports.
#[derive(Clone, Debug)]
pub struct Beta(pub(crate) crate::resources::beta::Beta);

impl Beta {
    /// Returns a handle to the `beta.models` resource.
    #[must_use]
    pub fn models(&self) -> crate::resources::beta::models::Models {
        self.0.models()
    }

    /// Returns a handle to the `beta.messages` resource.
    #[must_use]
    pub fn messages(&self) -> crate::resources::beta::messages::Messages {
        self.0.messages()
    }

    /// Returns a handle to the `beta.agents` resource.
    #[cfg(feature = "managed-agents")]
    #[must_use]
    pub fn agents(&self) -> crate::resources::beta::agents::Agents {
        self.0.agents()
    }

    /// Returns a handle to the `beta.environments` resource.
    #[cfg(feature = "managed-agents")]
    #[must_use]
    pub fn environments(&self) -> crate::resources::beta::environments::Environments {
        self.0.environments()
    }

    /// Returns a handle to the `beta.sessions` resource.
    #[cfg(feature = "managed-agents")]
    #[must_use]
    pub fn sessions(&self) -> crate::resources::beta::sessions::Sessions {
        self.0.sessions()
    }

    /// Returns a handle to the `beta.deployments` resource.
    #[cfg(feature = "managed-agents")]
    #[must_use]
    pub fn deployments(&self) -> crate::resources::beta::deployments::Deployments {
        self.0.deployments()
    }

    /// Returns a handle to the `beta.deployment_runs` resource.
    #[cfg(feature = "managed-agents")]
    #[must_use]
    pub fn deployment_runs(&self) -> crate::resources::beta::deployment_runs::DeploymentRuns {
        self.0.deployment_runs()
    }

    /// Returns a handle to the `beta.vaults` resource.
    #[cfg(feature = "managed-agents")]
    #[must_use]
    pub fn vaults(&self) -> crate::resources::beta::vaults::Vaults {
        self.0.vaults()
    }

    /// Returns a handle to the `beta.memory_stores` resource.
    #[cfg(feature = "managed-agents")]
    #[must_use]
    pub fn memory_stores(&self) -> crate::resources::beta::memory_stores::MemoryStores {
        self.0.memory_stores()
    }

    /// Returns a handle to the `beta.files` resource.
    #[must_use]
    pub fn files(&self) -> crate::resources::beta::files::Files {
        self.0.files()
    }

    /// Returns a handle to the `beta.skills` resource.
    #[must_use]
    pub fn skills(&self) -> crate::resources::beta::skills::Skills {
        self.0.skills()
    }

    /// Returns a handle to the `beta.webhooks` resource.
    #[must_use]
    pub fn webhooks(&self) -> crate::resources::beta::webhooks::Webhooks {
        self.0.webhooks()
    }

    /// Returns a handle to the `beta.user_profiles` resource.
    ///
    /// Register the end customers that your platform serves, so each request can name who it's for.
    /// To get started, see the [User profiles guide](https://platform.claude.com/docs/en/manage-claude/user-profiles).
    ///
    /// Only the methods that Google Cloud supports are available.
    #[must_use]
    pub fn user_profiles(&self) -> crate::hosts::google_cloud::beta::UserProfiles {
        crate::hosts::google_cloud::beta::UserProfiles(self.0.user_profiles())
    }

    /// Returns a handle to the `beta.dreams` resource.
    #[cfg(feature = "managed-agents")]
    #[must_use]
    pub fn dreams(&self) -> crate::resources::beta::dreams::Dreams {
        self.0.dreams()
    }

    /// Returns a handle to the `beta.organization` resource.
    #[cfg(feature = "admin")]
    #[must_use]
    pub fn organization(&self) -> crate::resources::beta::organization::Organization {
        self.0.organization()
    }
}

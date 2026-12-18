// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::webhooks::{
        BetaDeletedOrganizationWebhookEndpoint, BetaNewOrganizationWebhookEndpoint,
        BetaOrganizationWebhookEndpoint, BetaOrganizationWebhookEndpointSigningSecret,
        WebhookCreateParams, WebhookDeleteParams, WebhookListParams,
        WebhookRegenerateSigningSecretParams, WebhookRetrieveParams, WebhookUpdateParams,
    },
};

/// The `beta.organization.webhooks` resource.
///
/// This handle is returned by `client.beta().organization().webhooks()`.
#[derive(Clone, Debug)]
pub struct Webhooks {
    pub(crate) client: Client,
}

impl Webhooks {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Creates an organization webhook endpoint.
    ///
    /// An organization webhook endpoint belongs to the organization rather than to one of its workspaces.
    /// An organization can have at most 32 organization webhook endpoints, enabled or disabled.
    ///
    /// The response includes the endpoint's signing secret. No read returns it, so store it when you
    /// receive it.
    ///
    /// Every request must include the beta header `anthropic-beta: webhooks-2026-10-07`. A request without
    /// it returns `404`, exactly as if this API did not exist. Anthropic turns organization webhook
    /// endpoints on for each organization; until yours is on, requests also return `404`. Organization
    /// webhook endpoints are in beta and are not available to organizations with HIPAA readiness enabled.
    ///
    /// `POST /v1/organizations/webhooks`
    ///
    /// This method is not idempotent, so the request is retried only after a 429 response or a failure
    /// to connect.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::webhooks::{
    ///     WebhookCreateEnabledEvent, WebhookCreateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = WebhookCreateParams::builder()
    ///     .enabled_events([
    ///         WebhookCreateEnabledEvent::UserProfileEnforcementActionOpened,
    ///         WebhookCreateEnabledEvent::UserProfileEnforcementActionResolved,
    ///     ])
    ///     .url("https://example.com/anthropic-webhooks")
    ///     .build();
    /// let new_organization_webhook_endpoint = client
    ///     .beta()
    ///     .organization()
    ///     .webhooks()
    ///     .create(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(
        &self,
        params: impl IntoParams<WebhookCreateParams>,
    ) -> Call<BetaNewOrganizationWebhookEndpoint> {
        Call::new_json(
            &self.client,
            Borrow::<WebhookCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Retrieves an organization webhook endpoint by ID.
    ///
    /// Every request must include the beta header `anthropic-beta: webhooks-2026-10-07`. A request without
    /// it returns `404`, exactly as if this API did not exist. Anthropic turns organization webhook
    /// endpoints on for each organization; until yours is on, requests also return `404`. Organization
    /// webhook endpoints are in beta and are not available to organizations with HIPAA readiness enabled.
    ///
    /// `GET /v1/organizations/webhooks/{webhook_endpoint_id}`
    ///
    /// Accepts [`WebhookRetrieveParams`], or `webhook_endpoint_id` alone instead of the struct, as in
    /// `retrieve("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let organization_webhook_endpoint = client
    ///     .beta()
    ///     .organization()
    ///     .webhooks()
    ///     .retrieve("webhook_endpoint_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<WebhookRetrieveParams>,
    ) -> Call<BetaOrganizationWebhookEndpoint> {
        Call::new_json(
            &self.client,
            Borrow::<WebhookRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates an organization webhook endpoint. Only the fields you send are changed.
    ///
    /// Every request must include the beta header `anthropic-beta: webhooks-2026-10-07`. A request without
    /// it returns `404`, exactly as if this API did not exist. Anthropic turns organization webhook
    /// endpoints on for each organization; until yours is on, requests also return `404`. Organization
    /// webhook endpoints are in beta and are not available to organizations with HIPAA readiness enabled.
    ///
    /// `POST /v1/organizations/webhooks/{webhook_endpoint_id}`
    ///
    /// Accepts [`WebhookUpdateParams`], or `webhook_endpoint_id` alone instead of the struct, as in `update("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::webhooks::WebhookUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = WebhookUpdateParams::new("webhook_endpoint_id").name("name");
    /// let organization_webhook_endpoint = client
    ///     .beta()
    ///     .organization()
    ///     .webhooks()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<WebhookUpdateParams>,
    ) -> Call<BetaOrganizationWebhookEndpoint> {
        Call::new_json(
            &self.client,
            Borrow::<WebhookUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists the organization's webhook endpoints.
    ///
    /// An organization webhook endpoint belongs to the organization rather than to one of its workspaces.
    /// The list does not include webhook endpoints that belong to a workspace.
    ///
    /// Every request must include the beta header `anthropic-beta: webhooks-2026-10-07`. A request without
    /// it returns `404`, exactly as if this API did not exist. Anthropic turns organization webhook
    /// endpoints on for each organization; until yours is on, requests also return `404`. Organization
    /// webhook endpoints are in beta and are not available to organizations with HIPAA readiness enabled.
    ///
    /// `GET /v1/organizations/webhooks`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::webhooks::WebhookListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .webhooks()
    ///     .list(WebhookListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<WebhookListParams>,
    ) -> Call<Page<BetaOrganizationWebhookEndpoint>> {
        Call::new_page(
            &self.client,
            Borrow::<WebhookListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE,
        )
    }

    /// Deletes an organization webhook endpoint.
    ///
    /// Every request must include the beta header `anthropic-beta: webhooks-2026-10-07`. A request without
    /// it returns `404`, exactly as if this API did not exist. Anthropic turns organization webhook
    /// endpoints on for each organization; until yours is on, requests also return `404`. Organization
    /// webhook endpoints are in beta and are not available to organizations with HIPAA readiness enabled.
    ///
    /// `DELETE /v1/organizations/webhooks/{webhook_endpoint_id}`
    ///
    /// Accepts [`WebhookDeleteParams`], or `webhook_endpoint_id` alone instead of the struct, as in `delete("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let deleted_organization_webhook_endpoint = client
    ///     .beta()
    ///     .organization()
    ///     .webhooks()
    ///     .delete("webhook_endpoint_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(
        &self,
        params: impl IntoParams<WebhookDeleteParams>,
    ) -> Call<BetaDeletedOrganizationWebhookEndpoint> {
        Call::new_json(
            &self.client,
            Borrow::<WebhookDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Replaces an organization webhook endpoint's signing secret. The old secret stops working immediately.
    /// The new secret is returned only in this response.
    ///
    /// Every request must include the beta header `anthropic-beta: webhooks-2026-10-07`. A request without
    /// it returns `404`, exactly as if this API did not exist. Anthropic turns organization webhook
    /// endpoints on for each organization; until yours is on, requests also return `404`. Organization
    /// webhook endpoints are in beta and are not available to organizations with HIPAA readiness enabled.
    ///
    /// `POST /v1/organizations/webhooks/{webhook_endpoint_id}/regenerate_signing_secret`
    ///
    /// Accepts [`WebhookRegenerateSigningSecretParams`], or `webhook_endpoint_id` alone instead of the
    /// struct, as in `regenerate_signing_secret("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let organization_webhook_endpoint_signing_secret = client
    ///     .beta()
    ///     .organization()
    ///     .webhooks()
    ///     .regenerate_signing_secret("webhook_endpoint_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn regenerate_signing_secret(
        &self,
        params: impl IntoParams<WebhookRegenerateSigningSecretParams>,
    ) -> Call<BetaOrganizationWebhookEndpointSigningSecret> {
        Call::new_json(
            &self.client,
            Borrow::<WebhookRegenerateSigningSecretParams>::borrow(&params.into_params())
                .to_request(),
        )
    }
}

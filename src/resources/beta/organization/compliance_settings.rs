// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    types::beta::organization::compliance_settings::{
        BetaComplianceSettings, ComplianceSettingRetrieveParams, ComplianceSettingUpdateParams,
    },
};

/// The `beta.organization.compliance_settings` resource.
///
/// This handle is returned by `client.beta().organization().compliance_settings()`.
#[derive(Clone, Debug)]
pub struct ComplianceSettings {
    pub(crate) client: Client,
}

impl ComplianceSettings {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Retrieves your organization's Compliance Settings.
    ///
    /// Compliance Settings is a singleton resource: there is exactly one per organization, addressed
    /// without an identifier. The `state` field reflects whether the Compliance API is enabled. An organization
    /// with a parent organization reads the state inherited from the parent's configuration.
    ///
    /// `GET /v1/organizations/compliance_settings`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::compliance_settings::ComplianceSettingRetrieveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let compliance_settings = client
    ///     .beta()
    ///     .organization()
    ///     .compliance_settings()
    ///     .retrieve(ComplianceSettingRetrieveParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<ComplianceSettingRetrieveParams>,
    ) -> Call<BetaComplianceSettings> {
        Call::new_json(
            &self.client,
            Borrow::<ComplianceSettingRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates your organization's Compliance Settings.
    ///
    /// Setting `state` to `enabled` turns on the Compliance API and begins capturing organization activity
    /// events. Setting it to `disabled` turns both off. Access Transparency events are an exception:
    /// they are still captured while the Compliance API is disabled, and the Compliance API activity
    /// feed returns them once it is enabled again. `state` reflects whether the Compliance API is enabled.
    ///
    /// A request that sets `state` to its current value succeeds and leaves the resource unchanged. Automated
    /// provisioning never disables compliance settings.
    ///
    /// A `disabled` request that would turn the Compliance API off can be refused with a 400 error (`error_code`
    /// `compliance_api_in_use`) if the organization has a feature that requires it. The error message
    /// says which feature.
    ///
    /// `POST /v1/organizations/compliance_settings`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::compliance_settings::{
    ///     BetaComplianceSettingsStateParam, ComplianceSettingUpdateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params =
    ///     ComplianceSettingUpdateParams::new(BetaComplianceSettingsStateParam::enabled());
    /// let compliance_settings = client
    ///     .beta()
    ///     .organization()
    ///     .compliance_settings()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<ComplianceSettingUpdateParams>,
    ) -> Call<BetaComplianceSettings> {
        Call::new_json(
            &self.client,
            Borrow::<ComplianceSettingUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }
}

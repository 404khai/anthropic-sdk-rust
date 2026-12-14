// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    types::beta::organization::ip_allowlist::{
        BetaIpAllowlist, IpAllowlistRetrieveParams, IpAllowlistUpdateParams,
    },
};

/// The `beta.organization.ip_allowlist` resource.
///
/// This handle is returned by `client.beta().organization().ip_allowlist()`.
#[derive(Clone, Debug)]
pub struct IpAllowlist {
    pub(crate) client: Client,
}

impl IpAllowlist {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Retrieves the organization's IP allowlist and whether it is enforced.
    ///
    /// **Accepted credentials:** in a Claude Enterprise organization, an organization-level Admin API
    /// key with the `read:ip_allowlist`, `write:ip_allowlist` or `read:org_audit` scope. In a Claude
    /// Console organization, an Admin API key, an OAuth access token with the `org:admin` scope, or a
    /// personal key or service account key that isn't scoped to a workspace and whose linked account
    /// has the admin role.
    ///
    /// While the list is enforced and holds a range, a request from an address outside it returns `403`.
    ///
    /// Every request must include the beta header `anthropic-beta: admin-ip-allowlist-2026-10-22`. A
    /// request without it, or from an organization not enabled for this beta, returns `404`. The IP Allowlist
    /// API is in beta and is available to Claude Enterprise and Claude Console organizations. It is
    /// not available to organizations managed through a cloud provider.
    ///
    /// `GET /v1/organizations/ip_allowlist`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::ip_allowlist::IpAllowlistRetrieveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let ip_allowlist = client
    ///     .beta()
    ///     .organization()
    ///     .ip_allowlist()
    ///     .retrieve(IpAllowlistRetrieveParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<IpAllowlistRetrieveParams>,
    ) -> Call<BetaIpAllowlist> {
        Call::new_json(
            &self.client,
            Borrow::<IpAllowlistRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Replaces the organization's IP allowlist with a new list, in one atomic write. Ranges the request
    /// leaves out are removed. This does not turn enforcement on or off.
    ///
    /// Send the `ip_ranges_version` from the read the change is based on. If the list has changed since
    /// then and the request would change it, the request returns `409` with the error code `ip_allowlist_version_mismatch`:
    /// read the list again, reapply your change to it, and send the new version.
    ///
    /// While the list is enforced, it cannot be empty and must include the address the request comes
    /// from. Only that address is checked, so a replace can shut out your other systems. A change normally
    /// applies within about 15 minutes and can take longer. Until then, a removed range can still be
    /// accepted and an added one refused, so wait before you move traffic to a new range.
    ///
    /// A request cannot grow the list past 1,000 ranges, and a new range can be no broader than `/8`
    /// in IPv4 or `/32` in IPv6. One request can add and remove up to 450 ranges in total, so make a
    /// larger change over several requests.
    ///
    /// An SDK can retry a request by itself, so an error can follow an attempt that applied. Wait a few
    /// seconds and read the list before you retry.
    ///
    /// **Accepted credentials:** in a Claude Enterprise organization, an organization-level Admin API
    /// key with the `write:ip_allowlist` scope. In a Claude Console organization, an Admin API key, an
    /// OAuth access token with the `org:admin` scope, or a personal key or service account key that
    /// isn't scoped to a workspace and whose linked account has the admin role.
    ///
    /// While the list is enforced and holds a range, a request from an address outside it returns `403`.
    ///
    /// Every request must include the beta header `anthropic-beta: admin-ip-allowlist-2026-10-22`. A
    /// request without it, or from an organization not enabled for this beta, returns `404`. The IP Allowlist
    /// API is in beta and is available to Claude Enterprise and Claude Console organizations. It is
    /// not available to organizations managed through a cloud provider.
    ///
    /// `POST /v1/organizations/ip_allowlist`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::ip_allowlist::IpAllowlistUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = IpAllowlistUpdateParams::builder()
    ///     .ip_ranges(["192.0.2.0/24", "2001:db8::/48"])
    ///     .ip_ranges_version("308c1d686d21b8f5ba8ad995ce27a5c68ffb2278b0979e6446406b4fdb02a5ae")
    ///     .build();
    /// let ip_allowlist = client
    ///     .beta()
    ///     .organization()
    ///     .ip_allowlist()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<IpAllowlistUpdateParams>,
    ) -> Call<BetaIpAllowlist> {
        Call::new_json(
            &self.client,
            Borrow::<IpAllowlistUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }
}

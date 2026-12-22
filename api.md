# API

Every client method. Awaiting the call returns the listed type.

## [`client.messages()`](src/resources/messages/mod.rs)

| Method                                   | Endpoint                         | Returns                           |
| ---------------------------------------- | -------------------------------- | --------------------------------- |
| `create(MessageCreateParams)`            | `POST /v1/messages`              | `Message`                         |
| `create_stream(MessageCreateParams)`     | `POST /v1/messages`              | `EventStream<MessageStreamEvent>` |
| `count_tokens(MessageCountTokensParams)` | `POST /v1/messages/count_tokens` | `MessageTokensCount`              |

## [`client.messages().batches()`](src/resources/messages/batches.rs)

| Method                          | Endpoint                                              | Returns                                       |
| ------------------------------- | ----------------------------------------------------- | --------------------------------------------- |
| `create(BatchCreateParams)`     | `POST /v1/messages/batches`                           | `MessageBatch`                                |
| `retrieve(BatchRetrieveParams)` | `GET /v1/messages/batches/{message_batch_id}`         | `MessageBatch`                                |
| `list(BatchListParams)`         | `GET /v1/messages/batches`                            | `Page<MessageBatch>`                          |
| `delete(BatchDeleteParams)`     | `DELETE /v1/messages/batches/{message_batch_id}`      | `DeletedMessageBatch`                         |
| `cancel(BatchCancelParams)`     | `POST /v1/messages/batches/{message_batch_id}/cancel` | `MessageBatch`                                |
| `results(BatchResultsParams)`   | `GET /v1/messages/batches/{message_batch_id}/results` | `JsonlStream<MessageBatchIndividualResponse>` |

## [`client.models()`](src/resources/models.rs)

| Method                          | Endpoint                    | Returns           |
| ------------------------------- | --------------------------- | ----------------- |
| `retrieve(ModelRetrieveParams)` | `GET /v1/models/{model_id}` | `ModelInfo`       |
| `list(ModelListParams)`         | `GET /v1/models`            | `Page<ModelInfo>` |

## [`client.files()`](src/resources/files.rs)

| Method                                          | Endpoint                          | Returns              |
| ----------------------------------------------- | --------------------------------- | -------------------- |
| `list(FileListParams)`                          | `GET /v1/files`                   | `Page<FileMetadata>` |
| `delete(FileDeleteParams)`                      | `DELETE /v1/files/{file_id}`      | `DeletedFile`        |
| `download(FileDownloadParams)`                  | `GET /v1/files/{file_id}/content` | `ByteStream`         |
| `retrieve_metadata(FileRetrieveMetadataParams)` | `GET /v1/files/{file_id}`         | `FileMetadata`       |
| `upload(FileUploadParams)`                      | `POST /v1/files`                  | `FileMetadata`       |

## [`client.skills()`](src/resources/skills/mod.rs)

| Method                          | Endpoint                       | Returns        |
| ------------------------------- | ------------------------------ | -------------- |
| `create(SkillCreateParams)`     | `POST /v1/skills`              | `Skill`        |
| `retrieve(SkillRetrieveParams)` | `GET /v1/skills/{skill_id}`    | `Skill`        |
| `list(SkillListParams)`         | `GET /v1/skills`               | `Page<Skill>`  |
| `delete(SkillDeleteParams)`     | `DELETE /v1/skills/{skill_id}` | `DeletedSkill` |

## [`client.skills().versions()`](src/resources/skills/versions.rs)

| Method                            | Endpoint                                          | Returns               |
| --------------------------------- | ------------------------------------------------- | --------------------- |
| `create(VersionCreateParams)`     | `POST /v1/skills/{skill_id}/versions`             | `SkillVersion`        |
| `retrieve(VersionRetrieveParams)` | `GET /v1/skills/{skill_id}/versions/{version}`    | `SkillVersion`        |
| `list(VersionListParams)`         | `GET /v1/skills/{skill_id}/versions`              | `Page<SkillVersion>`  |
| `delete(VersionDeleteParams)`     | `DELETE /v1/skills/{skill_id}/versions/{version}` | `DeletedSkillVersion` |

## [`client.user_profiles()`](src/resources/user_profiles/mod.rs)

| Method                                | Endpoint                                     | Returns              |
| ------------------------------------- | -------------------------------------------- | -------------------- |
| `create(UserProfileCreateParams)`     | `POST /v1/user_profiles`                     | `UserProfile`        |
| `retrieve(UserProfileRetrieveParams)` | `GET /v1/user_profiles/{user_profile_id}`    | `UserProfile`        |
| `update(UserProfileUpdateParams)`     | `POST /v1/user_profiles/{user_profile_id}`   | `UserProfile`        |
| `list(UserProfileListParams)`         | `GET /v1/user_profiles`                      | `Page<UserProfile>`  |
| `delete(UserProfileDeleteParams)`     | `DELETE /v1/user_profiles/{user_profile_id}` | `DeletedUserProfile` |

## [`client.user_profiles().action_urls()`](src/resources/user_profiles/action_urls.rs)

| Method                          | Endpoint                                               | Returns                |
| ------------------------------- | ------------------------------------------------------ | ---------------------- |
| `create(ActionUrlCreateParams)` | `POST /v1/user_profiles/{user_profile_id}/action_urls` | `UserProfileActionUrl` |

## [`client.organization()`](src/resources/organization/mod.rs)

| Method                                 | Endpoint                   | Returns            |
| -------------------------------------- | -------------------------- | ------------------ |
| `retrieve(OrganizationRetrieveParams)` | `GET /v1/organizations/me` | `OrganizationInfo` |

## [`client.organization().api_keys()`](src/resources/organization/api_keys.rs)

| Method                           | Endpoint                                       | Returns        |
| -------------------------------- | ---------------------------------------------- | -------------- |
| `retrieve(ApiKeyRetrieveParams)` | `GET /v1/organizations/api_keys/{api_key_id}`  | `ApiKey`       |
| `update(ApiKeyUpdateParams)`     | `POST /v1/organizations/api_keys/{api_key_id}` | `ApiKey`       |
| `list(ApiKeyListParams)`         | `GET /v1/organizations/api_keys`               | `Page<ApiKey>` |

## [`client.organization().external_keys()`](src/resources/organization/external_keys.rs)

| Method                                | Endpoint                                                          | Returns                       |
| ------------------------------------- | ----------------------------------------------------------------- | ----------------------------- |
| `create(ExternalKeyCreateParams)`     | `POST /v1/organizations/external_keys`                            | `ExternalKey`                 |
| `retrieve(ExternalKeyRetrieveParams)` | `GET /v1/organizations/external_keys/{external_key_id}`           | `ExternalKey`                 |
| `update(ExternalKeyUpdateParams)`     | `POST /v1/organizations/external_keys/{external_key_id}`          | `ExternalKey`                 |
| `list(ExternalKeyListParams)`         | `GET /v1/organizations/external_keys`                             | `Page<ExternalKey>`           |
| `delete(ExternalKeyDeleteParams)`     | `DELETE /v1/organizations/external_keys/{external_key_id}`        | `ExternalKeyDeleteResponse`   |
| `validate(ExternalKeyValidateParams)` | `POST /v1/organizations/external_keys/{external_key_id}/validate` | `ExternalKeyValidateResponse` |

## [`client.organization().federation().issuers()`](src/resources/organization/federation/issuers.rs)

| Method                           | Endpoint                                                                   | Returns                  |
| -------------------------------- | -------------------------------------------------------------------------- | ------------------------ |
| `create(IssuerCreateParams)`     | `POST /v1/organizations/federation_issuers`                                | `FederationIssuer`       |
| `retrieve(IssuerRetrieveParams)` | `GET /v1/organizations/federation_issuers/{federation_issuer_id}`          | `FederationIssuer`       |
| `update(IssuerUpdateParams)`     | `POST /v1/organizations/federation_issuers/{federation_issuer_id}`         | `FederationIssuer`       |
| `list(IssuerListParams)`         | `GET /v1/organizations/federation_issuers`                                 | `Page<FederationIssuer>` |
| `archive(IssuerArchiveParams)`   | `POST /v1/organizations/federation_issuers/{federation_issuer_id}/archive` | `FederationIssuer`       |

## [`client.organization().federation().rules()`](src/resources/organization/federation/rules/mod.rs)

| Method                         | Endpoint                                                               | Returns                |
| ------------------------------ | ---------------------------------------------------------------------- | ---------------------- |
| `create(RuleCreateParams)`     | `POST /v1/organizations/federation_rules`                              | `FederationRule`       |
| `retrieve(RuleRetrieveParams)` | `GET /v1/organizations/federation_rules/{federation_rule_id}`          | `FederationRule`       |
| `update(RuleUpdateParams)`     | `POST /v1/organizations/federation_rules/{federation_rule_id}`         | `FederationRule`       |
| `list(RuleListParams)`         | `GET /v1/organizations/federation_rules`                               | `Page<FederationRule>` |
| `archive(RuleArchiveParams)`   | `POST /v1/organizations/federation_rules/{federation_rule_id}/archive` | `FederationRule`       |

## [`client.organization().federation().rules().workspaces()`](src/resources/organization/federation/rules/workspaces.rs)

| Method                          | Endpoint                                                                                   | Returns                         |
| ------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------- |
| `list(WorkspaceListParams)`     | `GET /v1/organizations/federation_rules/{federation_rule_id}/workspaces`                   | `Page<FederationRuleWorkspace>` |
| `add(WorkspaceAddParams)`       | `POST /v1/organizations/federation_rules/{federation_rule_id}/workspaces`                  | `FederationRuleWorkspace`       |
| `remove(WorkspaceRemoveParams)` | `DELETE /v1/organizations/federation_rules/{federation_rule_id}/workspaces/{workspace_id}` | `WorkspaceRemoveResponse`       |

## [`client.organization().invites()`](src/resources/organization/invites.rs)

| Method                           | Endpoint                                       | Returns                    |
| -------------------------------- | ---------------------------------------------- | -------------------------- |
| `create(InviteCreateParams)`     | `POST /v1/organizations/invites`               | `OrganizationInvite`       |
| `retrieve(InviteRetrieveParams)` | `GET /v1/organizations/invites/{invite_id}`    | `OrganizationInvite`       |
| `list(InviteListParams)`         | `GET /v1/organizations/invites`                | `Page<OrganizationInvite>` |
| `delete(InviteDeleteParams)`     | `DELETE /v1/organizations/invites/{invite_id}` | `InviteDeleteResponse`     |

## [`client.organization().service_accounts()`](src/resources/organization/service_accounts/mod.rs)

| Method                                   | Endpoint                                                               | Returns                |
| ---------------------------------------- | ---------------------------------------------------------------------- | ---------------------- |
| `create(ServiceAccountCreateParams)`     | `POST /v1/organizations/service_accounts`                              | `ServiceAccount`       |
| `retrieve(ServiceAccountRetrieveParams)` | `GET /v1/organizations/service_accounts/{service_account_id}`          | `ServiceAccount`       |
| `update(ServiceAccountUpdateParams)`     | `POST /v1/organizations/service_accounts/{service_account_id}`         | `ServiceAccount`       |
| `list(ServiceAccountListParams)`         | `GET /v1/organizations/service_accounts`                               | `Page<ServiceAccount>` |
| `archive(ServiceAccountArchiveParams)`   | `POST /v1/organizations/service_accounts/{service_account_id}/archive` | `ServiceAccount`       |

## [`client.organization().service_accounts().workspaces()`](src/resources/organization/service_accounts/workspaces.rs)

| Method                          | Endpoint                                                                                   | Returns                               |
| ------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| `list(WorkspaceListParams)`     | `GET /v1/organizations/service_accounts/{service_account_id}/workspaces`                   | `Page<ServiceAccountWorkspaceMember>` |
| `add(WorkspaceAddParams)`       | `POST /v1/organizations/service_accounts/{service_account_id}/workspaces`                  | `ServiceAccountWorkspaceMember`       |
| `remove(WorkspaceRemoveParams)` | `DELETE /v1/organizations/service_accounts/{service_account_id}/workspaces/{workspace_id}` | `WorkspaceRemoveResponse`             |

## [`client.organization().users()`](src/resources/organization/users.rs)

| Method                         | Endpoint                                   | Returns                  |
| ------------------------------ | ------------------------------------------ | ------------------------ |
| `retrieve(UserRetrieveParams)` | `GET /v1/organizations/users/{user_id}`    | `OrganizationUser`       |
| `update(UserUpdateParams)`     | `POST /v1/organizations/users/{user_id}`   | `OrganizationUser`       |
| `list(UserListParams)`         | `GET /v1/organizations/users`              | `Page<OrganizationUser>` |
| `remove(UserRemoveParams)`     | `DELETE /v1/organizations/users/{user_id}` | `UserRemoveResponse`     |

## [`client.organization().workspaces()`](src/resources/organization/workspaces/mod.rs)

| Method                              | Endpoint                                                   | Returns           |
| ----------------------------------- | ---------------------------------------------------------- | ----------------- |
| `create(WorkspaceCreateParams)`     | `POST /v1/organizations/workspaces`                        | `Workspace`       |
| `retrieve(WorkspaceRetrieveParams)` | `GET /v1/organizations/workspaces/{workspace_id}`          | `Workspace`       |
| `update(WorkspaceUpdateParams)`     | `POST /v1/organizations/workspaces/{workspace_id}`         | `Workspace`       |
| `list(WorkspaceListParams)`         | `GET /v1/organizations/workspaces`                         | `Page<Workspace>` |
| `archive(WorkspaceArchiveParams)`   | `POST /v1/organizations/workspaces/{workspace_id}/archive` | `Workspace`       |

## [`client.organization().workspaces().rate_limits()`](src/resources/organization/workspaces/rate_limits.rs)

| Method                          | Endpoint                                                                       | Returns                    |
| ------------------------------- | ------------------------------------------------------------------------------ | -------------------------- |
| `update(RateLimitUpdateParams)` | `POST /v1/organizations/workspaces/{workspace_id}/rate_limits/{rate_limit_id}` | `WorkspaceRateLimit`       |
| `list(RateLimitListParams)`     | `GET /v1/organizations/workspaces/{workspace_id}/rate_limits`                  | `Page<WorkspaceRateLimit>` |

## [`client.organization().workspaces().members()`](src/resources/organization/workspaces/members.rs)

| Method                           | Endpoint                                                               | Returns                 |
| -------------------------------- | ---------------------------------------------------------------------- | ----------------------- |
| `retrieve(MemberRetrieveParams)` | `GET /v1/organizations/workspaces/{workspace_id}/members/{user_id}`    | `WorkspaceMember`       |
| `update(MemberUpdateParams)`     | `POST /v1/organizations/workspaces/{workspace_id}/members/{user_id}`   | `WorkspaceMember`       |
| `list(MemberListParams)`         | `GET /v1/organizations/workspaces/{workspace_id}/members`              | `Page<WorkspaceMember>` |
| `add(MemberAddParams)`           | `POST /v1/organizations/workspaces/{workspace_id}/members`             | `WorkspaceMember`       |
| `remove(MemberRemoveParams)`     | `DELETE /v1/organizations/workspaces/{workspace_id}/members/{user_id}` | `MemberRemoveResponse`  |

## [`client.organization().workspaces().service_accounts()`](src/resources/organization/workspaces/service_accounts.rs)

| Method                                   | Endpoint                                                                                   | Returns                               |
| ---------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------- |
| `retrieve(ServiceAccountRetrieveParams)` | `GET /v1/organizations/workspaces/{workspace_id}/service_accounts/{service_account_id}`    | `ServiceAccountWorkspaceMember`       |
| `update(ServiceAccountUpdateParams)`     | `POST /v1/organizations/workspaces/{workspace_id}/service_accounts/{service_account_id}`   | `ServiceAccountWorkspaceMember`       |
| `list(ServiceAccountListParams)`         | `GET /v1/organizations/workspaces/{workspace_id}/service_accounts`                         | `Page<ServiceAccountWorkspaceMember>` |
| `add(ServiceAccountAddParams)`           | `POST /v1/organizations/workspaces/{workspace_id}/service_accounts`                        | `ServiceAccountWorkspaceMember`       |
| `remove(ServiceAccountRemoveParams)`     | `DELETE /v1/organizations/workspaces/{workspace_id}/service_accounts/{service_account_id}` | `ServiceAccountRemoveResponse`        |

## [`client.organization().rate_limits()`](src/resources/organization/rate_limits.rs)

| Method                      | Endpoint                            | Returns                       |
| --------------------------- | ----------------------------------- | ----------------------------- |
| `list(RateLimitListParams)` | `GET /v1/organizations/rate_limits` | `Page<OrganizationRateLimit>` |

## [`client.organization().compliance_settings()`](src/resources/organization/compliance_settings.rs)

| Method                                      | Endpoint                                     | Returns                          |
| ------------------------------------------- | -------------------------------------------- | -------------------------------- |
| `retrieve(ComplianceSettingRetrieveParams)` | `GET /v1/organizations/compliance_settings`  | `OrganizationComplianceSettings` |
| `update(ComplianceSettingUpdateParams)`     | `POST /v1/organizations/compliance_settings` | `OrganizationComplianceSettings` |

## [`client.organization().analytics().summaries()`](src/resources/organization/analytics/summaries.rs)

| Method                    | Endpoint                                    | Returns                                   |
| ------------------------- | ------------------------------------------- | ----------------------------------------- |
| `list(SummaryListParams)` | `GET /v1/organizations/analytics/summaries` | `Page<AnalyticsSingleDayActivitySummary>` |

## [`client.organization().analytics().users()`](src/resources/organization/analytics/users.rs)

| Method                 | Endpoint                                | Returns                       |
| ---------------------- | --------------------------------------- | ----------------------------- |
| `list(UserListParams)` | `GET /v1/organizations/analytics/users` | `Page<AnalyticsUserActivity>` |

## [`client.organization().analytics().apps().chat().projects()`](src/resources/organization/analytics/apps/chat/projects.rs)

| Method                    | Endpoint                                             | Returns                          |
| ------------------------- | ---------------------------------------------------- | -------------------------------- |
| `list(ProjectListParams)` | `GET /v1/organizations/analytics/apps/chat/projects` | `Page<AnalyticsProjectActivity>` |

## [`client.organization().analytics().connectors()`](src/resources/organization/analytics/connectors.rs)

| Method                      | Endpoint                                     | Returns                            |
| --------------------------- | -------------------------------------------- | ---------------------------------- |
| `list(ConnectorListParams)` | `GET /v1/organizations/analytics/connectors` | `Page<AnalyticsConnectorActivity>` |

## [`client.organization().analytics().plugins()`](src/resources/organization/analytics/plugins.rs)

| Method                   | Endpoint                                  | Returns                         |
| ------------------------ | ----------------------------------------- | ------------------------------- |
| `list(PluginListParams)` | `GET /v1/organizations/analytics/plugins` | `Page<AnalyticsPluginActivity>` |

## [`client.organization().analytics().skills()`](src/resources/organization/analytics/skills.rs)

| Method                  | Endpoint                                 | Returns                        |
| ----------------------- | ---------------------------------------- | ------------------------------ |
| `list(SkillListParams)` | `GET /v1/organizations/analytics/skills` | `Page<AnalyticsSkillActivity>` |

## [`client.organization().analytics().artifacts()`](src/resources/organization/analytics/artifacts.rs)

| Method                     | Endpoint                                    | Returns                           |
| -------------------------- | ------------------------------------------- | --------------------------------- |
| `list(ArtifactListParams)` | `GET /v1/organizations/analytics/artifacts` | `Page<AnalyticsArtifactActivity>` |

## [`client.organization().spend_limits().effective()`](src/resources/organization/spend_limits/effective.rs)

| Method                      | Endpoint                                       | Returns              |
| --------------------------- | ---------------------------------------------- | -------------------- |
| `list(EffectiveListParams)` | `GET /v1/organizations/spend_limits/effective` | `Page<SpendSummary>` |

## [`client.organization().spend_limits().increase_requests()`](src/resources/organization/spend_limits/increase_requests.rs)

| Method                                    | Endpoint                                                                                         | Returns                           |
| ----------------------------------------- | ------------------------------------------------------------------------------------------------ | --------------------------------- |
| `retrieve(IncreaseRequestRetrieveParams)` | `GET /v1/organizations/spend_limit_increase_requests/{spend_limit_increase_request_id}`          | `SpendLimitIncreaseRequest`       |
| `list(IncreaseRequestListParams)`         | `GET /v1/organizations/spend_limit_increase_requests`                                            | `Page<SpendLimitIncreaseRequest>` |
| `approve(IncreaseRequestApproveParams)`   | `POST /v1/organizations/spend_limit_increase_requests/{spend_limit_increase_request_id}/approve` | `IncreaseRequestApproveResponse`  |
| `deny(IncreaseRequestDenyParams)`         | `POST /v1/organizations/spend_limit_increase_requests/{spend_limit_increase_request_id}/deny`    | `SpendLimitIncreaseRequest`       |

## [`client.organization().rbac_groups()`](src/resources/organization/rbac_groups/mod.rs)

| Method                              | Endpoint                                               | Returns            |
| ----------------------------------- | ------------------------------------------------------ | ------------------ |
| `create(RbacGroupCreateParams)`     | `POST /v1/organizations/rbac_groups`                   | `RbacGroup`        |
| `retrieve(RbacGroupRetrieveParams)` | `GET /v1/organizations/rbac_groups/{rbac_group_id}`    | `RbacGroup`        |
| `update(RbacGroupUpdateParams)`     | `POST /v1/organizations/rbac_groups/{rbac_group_id}`   | `RbacGroup`        |
| `list(RbacGroupListParams)`         | `GET /v1/organizations/rbac_groups`                    | `Page<RbacGroup>`  |
| `delete(RbacGroupDeleteParams)`     | `DELETE /v1/organizations/rbac_groups/{rbac_group_id}` | `DeletedRbacGroup` |

## [`client.organization().rbac_groups().members()`](src/resources/organization/rbac_groups/members.rs)

| Method                       | Endpoint                                                                 | Returns                  |
| ---------------------------- | ------------------------------------------------------------------------ | ------------------------ |
| `list(MemberListParams)`     | `GET /v1/organizations/rbac_groups/{rbac_group_id}/members`              | `Page<RbacGroupMember>`  |
| `add(MemberAddParams)`       | `POST /v1/organizations/rbac_groups/{rbac_group_id}/members`             | `RbacGroupMember`        |
| `remove(MemberRemoveParams)` | `DELETE /v1/organizations/rbac_groups/{rbac_group_id}/members/{user_id}` | `DeletedRbacGroupMember` |

## [`client.organization().rbac_roles()`](src/resources/organization/rbac_roles/mod.rs)

| Method                             | Endpoint                                          | Returns          |
| ---------------------------------- | ------------------------------------------------- | ---------------- |
| `retrieve(RbacRoleRetrieveParams)` | `GET /v1/organizations/rbac_roles/{rbac_role_id}` | `RbacRole`       |
| `list(RbacRoleListParams)`         | `GET /v1/organizations/rbac_roles`                | `Page<RbacRole>` |

## [`client.organization().rbac_roles().permissions()`](src/resources/organization/rbac_roles/permissions.rs)

| Method                       | Endpoint                                                      | Returns                    |
| ---------------------------- | ------------------------------------------------------------- | -------------------------- |
| `list(PermissionListParams)` | `GET /v1/organizations/rbac_roles/{rbac_role_id}/permissions` | `Page<RbacRolePermission>` |

## [`client.organization().plugins()`](src/resources/organization/plugins/mod.rs)

| Method                           | Endpoint                                       | Returns         |
| -------------------------------- | ---------------------------------------------- | --------------- |
| `create(PluginCreateParams)`     | `POST /v1/organizations/plugins`               | `Plugin`        |
| `retrieve(PluginRetrieveParams)` | `GET /v1/organizations/plugins/{plugin_id}`    | `Plugin`        |
| `update(PluginUpdateParams)`     | `POST /v1/organizations/plugins/{plugin_id}`   | `Plugin`        |
| `list(PluginListParams)`         | `GET /v1/organizations/plugins`                | `Page<Plugin>`  |
| `delete(PluginDeleteParams)`     | `DELETE /v1/organizations/plugins/{plugin_id}` | `DeletedPlugin` |

## [`client.organization().plugins().versions()`](src/resources/organization/plugins/versions.rs)

| Method                            | Endpoint                                                               | Returns               |
| --------------------------------- | ---------------------------------------------------------------------- | --------------------- |
| `create(VersionCreateParams)`     | `POST /v1/organizations/plugins/{plugin_id}/versions`                  | `PluginVersion`       |
| `retrieve(VersionRetrieveParams)` | `GET /v1/organizations/plugins/{plugin_id}/versions/{version}`         | `PluginVersion`       |
| `list(VersionListParams)`         | `GET /v1/organizations/plugins/{plugin_id}/versions`                   | `Page<PluginVersion>` |
| `download(VersionDownloadParams)` | `GET /v1/organizations/plugins/{plugin_id}/versions/{version}/content` | `ByteStream`          |

## [`client.organization().plugins().installation_settings()`](src/resources/organization/plugins/installation_settings.rs)

| Method                                    | Endpoint                                                                      | Returns                            |
| ----------------------------------------- | ----------------------------------------------------------------------------- | ---------------------------------- |
| `update(InstallationSettingUpdateParams)` | `POST /v1/organizations/plugins/{plugin_id}/installation_settings/{target}`   | `PluginInstallationSetting`        |
| `list(InstallationSettingListParams)`     | `GET /v1/organizations/plugins/{plugin_id}/installation_settings`             | `Page<PluginInstallationSetting>`  |
| `remove(InstallationSettingRemoveParams)` | `DELETE /v1/organizations/plugins/{plugin_id}/installation_settings/{target}` | `DeletedPluginInstallationSetting` |

## [`client.organization().plugins().shares()`](src/resources/organization/plugins/shares.rs)

| Method                  | Endpoint                                           | Returns             |
| ----------------------- | -------------------------------------------------- | ------------------- |
| `list(ShareListParams)` | `GET /v1/organizations/plugins/{plugin_id}/shares` | `Page<PluginShare>` |

## [`client.organization().plugin_marketplaces()`](src/resources/organization/plugin_marketplaces.rs)

| Method                                                           | Endpoint                                                         | Returns                             |
| ---------------------------------------------------------------- | ---------------------------------------------------------------- | ----------------------------------- |
| `retrieve(PluginMarketplaceRetrieveParams)`                      | `GET /v1/organizations/plugin_marketplaces/{marketplace_id}`     | `PluginMarketplace`                 |
| `update(PluginMarketplaceUpdateParams)`                          | `POST /v1/organizations/plugin_marketplaces/{marketplace_id}`    | `PluginMarketplace`                 |
| `list(PluginMarketplaceListParams)`                              | `GET /v1/organizations/plugin_marketplaces`                      | `Page<PluginMarketplace>`           |
| `validate_archive(PluginMarketplaceValidateArchiveParams)`       | `POST /v1/organizations/plugin_marketplaces/validate_archive`    | `PluginMarketplaceValidationReport` |
| `validate_repository(PluginMarketplaceValidateRepositoryParams)` | `POST /v1/organizations/plugin_marketplaces/validate_repository` | `PluginMarketplaceValidationReport` |

## [`client.organization().telemetry_destinations()`](src/resources/organization/telemetry_destinations/mod.rs)

| Method                                         | Endpoint                                                              | Returns                            |
| ---------------------------------------------- | --------------------------------------------------------------------- | ---------------------------------- |
| `create(TelemetryDestinationCreateParams)`     | `POST /v1/organizations/telemetry_destinations`                       | `TelemetryDestination`             |
| `retrieve(TelemetryDestinationRetrieveParams)` | `GET /v1/organizations/telemetry_destinations/{destination_id}`       | `TelemetryDestination`             |
| `update(TelemetryDestinationUpdateParams)`     | `POST /v1/organizations/telemetry_destinations/{destination_id}`      | `TelemetryDestination`             |
| `list(TelemetryDestinationListParams)`         | `GET /v1/organizations/telemetry_destinations`                        | `Page<TelemetryDestination>`       |
| `delete(TelemetryDestinationDeleteParams)`     | `DELETE /v1/organizations/telemetry_destinations/{destination_id}`    | `DeletedTelemetryDestination`      |
| `test(TelemetryDestinationTestParams)`         | `POST /v1/organizations/telemetry_destinations/{destination_id}/test` | `TelemetryDestinationTestResponse` |

## [`client.organization().telemetry_destinations().workspaces()`](src/resources/organization/telemetry_destinations/workspaces.rs)

| Method                          | Endpoint                                                                                     | Returns                                |
| ------------------------------- | -------------------------------------------------------------------------------------------- | -------------------------------------- |
| `list(WorkspaceListParams)`     | `GET /v1/organizations/telemetry_destinations/{destination_id}/workspaces`                   | `Page<TelemetryDestinationWorkspace>`  |
| `add(WorkspaceAddParams)`       | `POST /v1/organizations/telemetry_destinations/{destination_id}/workspaces/{workspace_id}`   | `TelemetryDestinationWorkspace`        |
| `remove(WorkspaceRemoveParams)` | `DELETE /v1/organizations/telemetry_destinations/{destination_id}/workspaces/{workspace_id}` | `DeletedTelemetryDestinationWorkspace` |

## [`client.organization().academy().enrollments()`](src/resources/organization/academy/enrollments.rs)

| Method                       | Endpoint                                    | Returns                   |
| ---------------------------- | ------------------------------------------- | ------------------------- |
| `list(EnrollmentListParams)` | `GET /v1/organizations/academy/enrollments` | `Page<AcademyEnrollment>` |

## [`client.beta().models()`](src/resources/beta/models.rs)

| Method                          | Endpoint                    | Returns               |
| ------------------------------- | --------------------------- | --------------------- |
| `retrieve(ModelRetrieveParams)` | `GET /v1/models/{model_id}` | `BetaModelInfo`       |
| `list(ModelListParams)`         | `GET /v1/models`            | `Page<BetaModelInfo>` |

## [`client.beta().messages()`](src/resources/beta/messages/mod.rs)

| Method                                   | Endpoint                         | Returns                               |
| ---------------------------------------- | -------------------------------- | ------------------------------------- |
| `create(MessageCreateParams)`            | `POST /v1/messages`              | `BetaMessage`                         |
| `create_stream(MessageCreateParams)`     | `POST /v1/messages`              | `EventStream<BetaMessageStreamEvent>` |
| `count_tokens(MessageCountTokensParams)` | `POST /v1/messages/count_tokens` | `BetaMessageTokensCount`              |

## [`client.beta().messages().batches()`](src/resources/beta/messages/batches.rs)

| Method                          | Endpoint                                              | Returns                                           |
| ------------------------------- | ----------------------------------------------------- | ------------------------------------------------- |
| `create(BatchCreateParams)`     | `POST /v1/messages/batches`                           | `BetaMessageBatch`                                |
| `retrieve(BatchRetrieveParams)` | `GET /v1/messages/batches/{message_batch_id}`         | `BetaMessageBatch`                                |
| `list(BatchListParams)`         | `GET /v1/messages/batches`                            | `Page<BetaMessageBatch>`                          |
| `delete(BatchDeleteParams)`     | `DELETE /v1/messages/batches/{message_batch_id}`      | `BetaDeletedMessageBatch`                         |
| `cancel(BatchCancelParams)`     | `POST /v1/messages/batches/{message_batch_id}/cancel` | `BetaMessageBatch`                                |
| `results(BatchResultsParams)`   | `GET /v1/messages/batches/{message_batch_id}/results` | `JsonlStream<BetaMessageBatchIndividualResponse>` |

## [`client.beta().agents()`](src/resources/beta/agents/mod.rs)

| Method                          | Endpoint                             | Returns                        |
| ------------------------------- | ------------------------------------ | ------------------------------ |
| `create(AgentCreateParams)`     | `POST /v1/agents`                    | `BetaManagedAgentsAgent`       |
| `retrieve(AgentRetrieveParams)` | `GET /v1/agents/{agent_id}`          | `BetaManagedAgentsAgent`       |
| `update(AgentUpdateParams)`     | `POST /v1/agents/{agent_id}`         | `BetaManagedAgentsAgent`       |
| `list(AgentListParams)`         | `GET /v1/agents`                     | `Page<BetaManagedAgentsAgent>` |
| `archive(AgentArchiveParams)`   | `POST /v1/agents/{agent_id}/archive` | `BetaManagedAgentsAgent`       |

## [`client.beta().agents().versions()`](src/resources/beta/agents/versions.rs)

| Method                    | Endpoint                             | Returns                        |
| ------------------------- | ------------------------------------ | ------------------------------ |
| `list(VersionListParams)` | `GET /v1/agents/{agent_id}/versions` | `Page<BetaManagedAgentsAgent>` |

## [`client.beta().environments()`](src/resources/beta/environments/mod.rs)

| Method                                | Endpoint                                         | Returns                         |
| ------------------------------------- | ------------------------------------------------ | ------------------------------- |
| `create(EnvironmentCreateParams)`     | `POST /v1/environments`                          | `BetaEnvironment`               |
| `retrieve(EnvironmentRetrieveParams)` | `GET /v1/environments/{environment_id}`          | `BetaEnvironment`               |
| `update(EnvironmentUpdateParams)`     | `POST /v1/environments/{environment_id}`         | `BetaEnvironment`               |
| `list(EnvironmentListParams)`         | `GET /v1/environments`                           | `Page<BetaEnvironment>`         |
| `delete(EnvironmentDeleteParams)`     | `DELETE /v1/environments/{environment_id}`       | `BetaEnvironmentDeleteResponse` |
| `archive(EnvironmentArchiveParams)`   | `POST /v1/environments/{environment_id}/archive` | `BetaEnvironment`               |

## [`client.beta().environments().work()`](src/resources/beta/environments/work.rs)

| Method                           | Endpoint                                                          | Returns                               |
| -------------------------------- | ----------------------------------------------------------------- | ------------------------------------- |
| `retrieve(WorkRetrieveParams)`   | `GET /v1/environments/{environment_id}/work/{work_id}`            | `BetaSelfHostedWork`                  |
| `update(WorkUpdateParams)`       | `POST /v1/environments/{environment_id}/work/{work_id}`           | `BetaSelfHostedWork`                  |
| `list(WorkListParams)`           | `GET /v1/environments/{environment_id}/work`                      | `Page<BetaSelfHostedWork>`            |
| `ack(WorkAckParams)`             | `POST /v1/environments/{environment_id}/work/{work_id}/ack`       | `BetaSelfHostedWork`                  |
| `heartbeat(WorkHeartbeatParams)` | `POST /v1/environments/{environment_id}/work/{work_id}/heartbeat` | `BetaSelfHostedWorkHeartbeatResponse` |
| `poll(WorkPollParams)`           | `GET /v1/environments/{environment_id}/work/poll`                 | `Option<BetaSelfHostedWork>`          |
| `stats(WorkStatsParams)`         | `GET /v1/environments/{environment_id}/work/stats`                | `BetaSelfHostedWorkQueueStats`        |
| `stop(WorkStopParams)`           | `POST /v1/environments/{environment_id}/work/{work_id}/stop`      | `BetaSelfHostedWork`                  |

## [`client.beta().sessions()`](src/resources/beta/sessions/mod.rs)

| Method                            | Endpoint                                 | Returns                           |
| --------------------------------- | ---------------------------------------- | --------------------------------- |
| `create(SessionCreateParams)`     | `POST /v1/sessions`                      | `BetaManagedAgentsSession`        |
| `retrieve(SessionRetrieveParams)` | `GET /v1/sessions/{session_id}`          | `BetaManagedAgentsSession`        |
| `update(SessionUpdateParams)`     | `POST /v1/sessions/{session_id}`         | `BetaManagedAgentsSession`        |
| `list(SessionListParams)`         | `GET /v1/sessions`                       | `Page<BetaManagedAgentsSession>`  |
| `delete(SessionDeleteParams)`     | `DELETE /v1/sessions/{session_id}`       | `BetaManagedAgentsDeletedSession` |
| `archive(SessionArchiveParams)`   | `POST /v1/sessions/{session_id}/archive` | `BetaManagedAgentsSession`        |

## [`client.beta().sessions().events()`](src/resources/beta/sessions/events.rs)

| Method                      | Endpoint                                      | Returns                                             |
| --------------------------- | --------------------------------------------- | --------------------------------------------------- |
| `list(EventListParams)`     | `GET /v1/sessions/{session_id}/events`        | `Page<BetaManagedAgentsSessionEvent>`               |
| `send(EventSendParams)`     | `POST /v1/sessions/{session_id}/events`       | `BetaManagedAgentsSendSessionEvents`                |
| `stream(EventStreamParams)` | `GET /v1/sessions/{session_id}/events/stream` | `EventStream<BetaManagedAgentsStreamSessionEvents>` |

## [`client.beta().sessions().resources()`](src/resources/beta/sessions/resources.rs)

| Method                             | Endpoint                                                   | Returns                                  |
| ---------------------------------- | ---------------------------------------------------------- | ---------------------------------------- |
| `retrieve(ResourceRetrieveParams)` | `GET /v1/sessions/{session_id}/resources/{resource_id}`    | `BetaManagedAgentsGetSessionResource`    |
| `update(ResourceUpdateParams)`     | `POST /v1/sessions/{session_id}/resources/{resource_id}`   | `BetaManagedAgentsUpdateSessionResource` |
| `list(ResourceListParams)`         | `GET /v1/sessions/{session_id}/resources`                  | `Page<BetaManagedAgentsSessionResource>` |
| `delete(ResourceDeleteParams)`     | `DELETE /v1/sessions/{session_id}/resources/{resource_id}` | `BetaManagedAgentsDeleteSessionResource` |
| `add(ResourceAddParams)`           | `POST /v1/sessions/{session_id}/resources`                 | `BetaManagedAgentsFileResource`          |

## [`client.beta().sessions().threads()`](src/resources/beta/sessions/threads/mod.rs)

| Method                           | Endpoint                                                     | Returns                                |
| -------------------------------- | ------------------------------------------------------------ | -------------------------------------- |
| `retrieve(ThreadRetrieveParams)` | `GET /v1/sessions/{session_id}/threads/{thread_id}`          | `BetaManagedAgentsSessionThread`       |
| `list(ThreadListParams)`         | `GET /v1/sessions/{session_id}/threads`                      | `Page<BetaManagedAgentsSessionThread>` |
| `archive(ThreadArchiveParams)`   | `POST /v1/sessions/{session_id}/threads/{thread_id}/archive` | `BetaManagedAgentsSessionThread`       |

## [`client.beta().sessions().threads().events()`](src/resources/beta/sessions/threads/events.rs)

| Method                      | Endpoint                                                   | Returns                                                   |
| --------------------------- | ---------------------------------------------------------- | --------------------------------------------------------- |
| `list(EventListParams)`     | `GET /v1/sessions/{session_id}/threads/{thread_id}/events` | `Page<BetaManagedAgentsSessionEvent>`                     |
| `stream(EventStreamParams)` | `GET /v1/sessions/{session_id}/threads/{thread_id}/stream` | `EventStream<BetaManagedAgentsStreamSessionThreadEvents>` |

## [`client.beta().deployments()`](src/resources/beta/deployments.rs)

| Method                               | Endpoint                                       | Returns                             |
| ------------------------------------ | ---------------------------------------------- | ----------------------------------- |
| `create(DeploymentCreateParams)`     | `POST /v1/deployments`                         | `BetaManagedAgentsDeployment`       |
| `retrieve(DeploymentRetrieveParams)` | `GET /v1/deployments/{deployment_id}`          | `BetaManagedAgentsDeployment`       |
| `update(DeploymentUpdateParams)`     | `POST /v1/deployments/{deployment_id}`         | `BetaManagedAgentsDeployment`       |
| `list(DeploymentListParams)`         | `GET /v1/deployments`                          | `Page<BetaManagedAgentsDeployment>` |
| `archive(DeploymentArchiveParams)`   | `POST /v1/deployments/{deployment_id}/archive` | `BetaManagedAgentsDeployment`       |
| `pause(DeploymentPauseParams)`       | `POST /v1/deployments/{deployment_id}/pause`   | `BetaManagedAgentsDeployment`       |
| `run(DeploymentRunParams)`           | `POST /v1/deployments/{deployment_id}/run`     | `BetaManagedAgentsDeploymentRun`    |
| `unpause(DeploymentUnpauseParams)`   | `POST /v1/deployments/{deployment_id}/unpause` | `BetaManagedAgentsDeployment`       |

## [`client.beta().deployment_runs()`](src/resources/beta/deployment_runs.rs)

| Method                                  | Endpoint                                      | Returns                                |
| --------------------------------------- | --------------------------------------------- | -------------------------------------- |
| `retrieve(DeploymentRunRetrieveParams)` | `GET /v1/deployment_runs/{deployment_run_id}` | `BetaManagedAgentsDeploymentRun`       |
| `list(DeploymentRunListParams)`         | `GET /v1/deployment_runs`                     | `Page<BetaManagedAgentsDeploymentRun>` |

## [`client.beta().vaults()`](src/resources/beta/vaults/mod.rs)

| Method                          | Endpoint                             | Returns                         |
| ------------------------------- | ------------------------------------ | ------------------------------- |
| `create(VaultCreateParams)`     | `POST /v1/vaults`                    | `BetaManagedAgentsVault`        |
| `retrieve(VaultRetrieveParams)` | `GET /v1/vaults/{vault_id}`          | `BetaManagedAgentsVault`        |
| `update(VaultUpdateParams)`     | `POST /v1/vaults/{vault_id}`         | `BetaManagedAgentsVault`        |
| `list(VaultListParams)`         | `GET /v1/vaults`                     | `Page<BetaManagedAgentsVault>`  |
| `delete(VaultDeleteParams)`     | `DELETE /v1/vaults/{vault_id}`       | `BetaManagedAgentsDeletedVault` |
| `archive(VaultArchiveParams)`   | `POST /v1/vaults/{vault_id}/archive` | `BetaManagedAgentsVault`        |

## [`client.beta().vaults().credentials()`](src/resources/beta/vaults/credentials.rs)

| Method                                                 | Endpoint                                                                    | Returns                                 |
| ------------------------------------------------------ | --------------------------------------------------------------------------- | --------------------------------------- |
| `create(CredentialCreateParams)`                       | `POST /v1/vaults/{vault_id}/credentials`                                    | `BetaManagedAgentsCredential`           |
| `retrieve(CredentialRetrieveParams)`                   | `GET /v1/vaults/{vault_id}/credentials/{credential_id}`                     | `BetaManagedAgentsCredential`           |
| `update(CredentialUpdateParams)`                       | `POST /v1/vaults/{vault_id}/credentials/{credential_id}`                    | `BetaManagedAgentsCredential`           |
| `list(CredentialListParams)`                           | `GET /v1/vaults/{vault_id}/credentials`                                     | `Page<BetaManagedAgentsCredential>`     |
| `delete(CredentialDeleteParams)`                       | `DELETE /v1/vaults/{vault_id}/credentials/{credential_id}`                  | `BetaManagedAgentsDeletedCredential`    |
| `archive(CredentialArchiveParams)`                     | `POST /v1/vaults/{vault_id}/credentials/{credential_id}/archive`            | `BetaManagedAgentsCredential`           |
| `mcp_oauth_validate(CredentialMcpOAuthValidateParams)` | `POST /v1/vaults/{vault_id}/credentials/{credential_id}/mcp_oauth_validate` | `BetaManagedAgentsCredentialValidation` |

## [`client.beta().memory_stores()`](src/resources/beta/memory_stores/mod.rs)

| Method                                | Endpoint                                           | Returns                               |
| ------------------------------------- | -------------------------------------------------- | ------------------------------------- |
| `create(MemoryStoreCreateParams)`     | `POST /v1/memory_stores`                           | `BetaManagedAgentsMemoryStore`        |
| `retrieve(MemoryStoreRetrieveParams)` | `GET /v1/memory_stores/{memory_store_id}`          | `BetaManagedAgentsMemoryStore`        |
| `update(MemoryStoreUpdateParams)`     | `POST /v1/memory_stores/{memory_store_id}`         | `BetaManagedAgentsMemoryStore`        |
| `list(MemoryStoreListParams)`         | `GET /v1/memory_stores`                            | `Page<BetaManagedAgentsMemoryStore>`  |
| `delete(MemoryStoreDeleteParams)`     | `DELETE /v1/memory_stores/{memory_store_id}`       | `BetaManagedAgentsDeletedMemoryStore` |
| `archive(MemoryStoreArchiveParams)`   | `POST /v1/memory_stores/{memory_store_id}/archive` | `BetaManagedAgentsMemoryStore`        |

## [`client.beta().memory_stores().memories()`](src/resources/beta/memory_stores/memories.rs)

| Method                           | Endpoint                                                          | Returns                                 |
| -------------------------------- | ----------------------------------------------------------------- | --------------------------------------- |
| `create(MemoryCreateParams)`     | `POST /v1/memory_stores/{memory_store_id}/memories`               | `BetaManagedAgentsMemory`               |
| `retrieve(MemoryRetrieveParams)` | `GET /v1/memory_stores/{memory_store_id}/memories/{memory_id}`    | `BetaManagedAgentsMemory`               |
| `update(MemoryUpdateParams)`     | `POST /v1/memory_stores/{memory_store_id}/memories/{memory_id}`   | `BetaManagedAgentsMemory`               |
| `list(MemoryListParams)`         | `GET /v1/memory_stores/{memory_store_id}/memories`                | `Page<BetaManagedAgentsMemoryListItem>` |
| `delete(MemoryDeleteParams)`     | `DELETE /v1/memory_stores/{memory_store_id}/memories/{memory_id}` | `BetaManagedAgentsDeletedMemory`        |

## [`client.beta().memory_stores().memory_versions()`](src/resources/beta/memory_stores/memory_versions.rs)

| Method                                  | Endpoint                                                                              | Returns                                |
| --------------------------------------- | ------------------------------------------------------------------------------------- | -------------------------------------- |
| `retrieve(MemoryVersionRetrieveParams)` | `GET /v1/memory_stores/{memory_store_id}/memory_versions/{memory_version_id}`         | `BetaManagedAgentsMemoryVersion`       |
| `list(MemoryVersionListParams)`         | `GET /v1/memory_stores/{memory_store_id}/memory_versions`                             | `Page<BetaManagedAgentsMemoryVersion>` |
| `redact(MemoryVersionRedactParams)`     | `POST /v1/memory_stores/{memory_store_id}/memory_versions/{memory_version_id}/redact` | `BetaManagedAgentsMemoryVersion`       |

## [`client.beta().files()`](src/resources/beta/files.rs)

| Method                                          | Endpoint                          | Returns                  |
| ----------------------------------------------- | --------------------------------- | ------------------------ |
| `list(FileListParams)`                          | `GET /v1/files`                   | `Page<BetaFileMetadata>` |
| `delete(FileDeleteParams)`                      | `DELETE /v1/files/{file_id}`      | `BetaDeletedFile`        |
| `download(FileDownloadParams)`                  | `GET /v1/files/{file_id}/content` | `ByteStream`             |
| `retrieve_metadata(FileRetrieveMetadataParams)` | `GET /v1/files/{file_id}`         | `BetaFileMetadata`       |
| `upload(FileUploadParams)`                      | `POST /v1/files`                  | `BetaFileMetadata`       |

## [`client.beta().skills()`](src/resources/beta/skills/mod.rs)

| Method                          | Endpoint                       | Returns            |
| ------------------------------- | ------------------------------ | ------------------ |
| `create(SkillCreateParams)`     | `POST /v1/skills`              | `BetaSkill`        |
| `retrieve(SkillRetrieveParams)` | `GET /v1/skills/{skill_id}`    | `BetaSkill`        |
| `list(SkillListParams)`         | `GET /v1/skills`               | `Page<BetaSkill>`  |
| `delete(SkillDeleteParams)`     | `DELETE /v1/skills/{skill_id}` | `BetaDeletedSkill` |

## [`client.beta().skills().versions()`](src/resources/beta/skills/versions.rs)

| Method                            | Endpoint                                               | Returns                   |
| --------------------------------- | ------------------------------------------------------ | ------------------------- |
| `create(VersionCreateParams)`     | `POST /v1/skills/{skill_id}/versions`                  | `BetaSkillVersion`        |
| `retrieve(VersionRetrieveParams)` | `GET /v1/skills/{skill_id}/versions/{version}`         | `BetaSkillVersion`        |
| `list(VersionListParams)`         | `GET /v1/skills/{skill_id}/versions`                   | `Page<BetaSkillVersion>`  |
| `delete(VersionDeleteParams)`     | `DELETE /v1/skills/{skill_id}/versions/{version}`      | `BetaDeletedSkillVersion` |
| `download(VersionDownloadParams)` | `GET /v1/skills/{skill_id}/versions/{version}/content` | `ByteStream`              |

## [`client.beta().webhooks()`](src/resources/beta/webhooks.rs)

| Method                               | Endpoint | Returns            |
| ------------------------------------ | -------- | ------------------ |
| `verify(payload, headers)`           |          | `BetaWebhookEvent` |
| `unwrap(payload, headers)`           |          | `BetaWebhookEvent` |
| `verify_signature(payload, headers)` |          | `()`               |
| `parse_unverified(payload)`          |          | `BetaWebhookEvent` |

## [`client.beta().user_profiles()`](src/resources/beta/user_profiles/mod.rs)

| Method                                                        | Endpoint                                                  | Returns                        |
| ------------------------------------------------------------- | --------------------------------------------------------- | ------------------------------ |
| `create(UserProfileCreateParams)`                             | `POST /v1/user_profiles`                                  | `BetaUserProfile`              |
| `retrieve(UserProfileRetrieveParams)`                         | `GET /v1/user_profiles/{user_profile_id}`                 | `BetaUserProfile`              |
| `update(UserProfileUpdateParams)`                             | `POST /v1/user_profiles/{user_profile_id}`                | `BetaUserProfile`              |
| `list(UserProfileListParams)`                                 | `GET /v1/user_profiles`                                   | `Page<BetaUserProfile>`        |
| `delete(UserProfileDeleteParams)`                             | `DELETE /v1/user_profiles/{user_profile_id}`              | `BetaDeletedUserProfile`       |
| `create_enrollment_url(UserProfileCreateEnrollmentUrlParams)` | `POST /v1/user_profiles/{user_profile_id}/enrollment_url` | `BetaUserProfileEnrollmentUrl` |

## [`client.beta().user_profiles().action_urls()`](src/resources/beta/user_profiles/action_urls.rs)

| Method                          | Endpoint                                               | Returns                    |
| ------------------------------- | ------------------------------------------------------ | -------------------------- |
| `create(ActionUrlCreateParams)` | `POST /v1/user_profiles/{user_profile_id}/action_urls` | `BetaUserProfileActionUrl` |

## [`client.beta().user_profiles().eligibility_lists()`](src/resources/beta/user_profiles/eligibility_lists.rs)

| Method                                    | Endpoint                                                                | Returns                     |
| ----------------------------------------- | ----------------------------------------------------------------------- | --------------------------- |
| `retrieve(EligibilityListRetrieveParams)` | `GET /v1/user_profiles/eligibility_lists/{eligibility_list_id}`         | `BetaEligibilityList`       |
| `list(EligibilityListListParams)`         | `GET /v1/user_profiles/eligibility_lists`                               | `Page<BetaEligibilityList>` |
| `download(EligibilityListDownloadParams)` | `GET /v1/user_profiles/eligibility_lists/{eligibility_list_id}/content` | `ByteStream`                |

## [`client.beta().user_profiles().providers().google().data_controls()`](src/resources/beta/user_profiles/providers/google/data_controls.rs)

| Method                                | Endpoint                                                                  | Returns                         |
| ------------------------------------- | ------------------------------------------------------------------------- | ------------------------------- |
| `retrieve(DataControlRetrieveParams)` | `GET /v1/user_profiles/{user_profile_id}/providers/google/data_controls`  | `BetaGoogleManagedDataControls` |
| `update(DataControlUpdateParams)`     | `POST /v1/user_profiles/{user_profile_id}/providers/google/data_controls` | `BetaGoogleManagedDataControls` |

## [`client.beta().dreams()`](src/resources/beta/dreams.rs)

| Method                          | Endpoint                             | Returns           |
| ------------------------------- | ------------------------------------ | ----------------- |
| `create(DreamCreateParams)`     | `POST /v1/dreams`                    | `BetaDream`       |
| `retrieve(DreamRetrieveParams)` | `GET /v1/dreams/{dream_id}`          | `BetaDream`       |
| `list(DreamListParams)`         | `GET /v1/dreams`                     | `Page<BetaDream>` |
| `archive(DreamArchiveParams)`   | `POST /v1/dreams/{dream_id}/archive` | `BetaDream`       |
| `cancel(DreamCancelParams)`     | `POST /v1/dreams/{dream_id}/cancel`  | `BetaDream`       |

## [`client.beta().tunnels()`](src/resources/beta/tunnels/mod.rs)

| Method                                  | Endpoint                                    | Returns            |
| --------------------------------------- | ------------------------------------------- | ------------------ |
| `create(TunnelCreateParams)`            | `POST /v1/tunnels`                          | `BetaTunnel`       |
| `retrieve(TunnelRetrieveParams)`        | `GET /v1/tunnels/{tunnel_id}`               | `BetaTunnel`       |
| `list(TunnelListParams)`                | `GET /v1/tunnels`                           | `Page<BetaTunnel>` |
| `archive(TunnelArchiveParams)`          | `POST /v1/tunnels/{tunnel_id}/archive`      | `BetaTunnel`       |
| `reveal_token(TunnelRevealTokenParams)` | `POST /v1/tunnels/{tunnel_id}/reveal_token` | `BetaTunnelToken`  |
| `rotate_token(TunnelRotateTokenParams)` | `POST /v1/tunnels/{tunnel_id}/rotate_token` | `BetaTunnelToken`  |

## [`client.beta().tunnels().certificates()`](src/resources/beta/tunnels/certificates.rs)

| Method                                | Endpoint                                                             | Returns                       |
| ------------------------------------- | -------------------------------------------------------------------- | ----------------------------- |
| `create(CertificateCreateParams)`     | `POST /v1/tunnels/{tunnel_id}/certificates`                          | `BetaTunnelCertificate`       |
| `retrieve(CertificateRetrieveParams)` | `GET /v1/tunnels/{tunnel_id}/certificates/{certificate_id}`          | `BetaTunnelCertificate`       |
| `list(CertificateListParams)`         | `GET /v1/tunnels/{tunnel_id}/certificates`                           | `Page<BetaTunnelCertificate>` |
| `archive(CertificateArchiveParams)`   | `POST /v1/tunnels/{tunnel_id}/certificates/{certificate_id}/archive` | `BetaTunnelCertificate`       |

## [`client.beta().compliance().review().cases()`](src/resources/beta/compliance/review/cases.rs)

| Method                         | Endpoint                                             | Returns                          |
| ------------------------------ | ---------------------------------------------------- | -------------------------------- |
| `retrieve(CaseRetrieveParams)` | `GET /v1/compliance/review/cases/{case_id}`          | `BetaComplianceReviewCase`       |
| `list(CaseListParams)`         | `GET /v1/compliance/review/cases`                    | `Page<BetaComplianceReviewCase>` |
| `respond(CaseRespondParams)`   | `POST /v1/compliance/review/cases/{case_id}/respond` | `BetaComplianceReviewCase`       |

## [`client.beta().compliance().review().notices()`](src/resources/beta/compliance/review/notices.rs)

| Method                   | Endpoint                            | Returns                            |
| ------------------------ | ----------------------------------- | ---------------------------------- |
| `list(NoticeListParams)` | `GET /v1/compliance/review/notices` | `Page<BetaComplianceReviewNotice>` |

## [`client.beta().compliance().review().items()`](src/resources/beta/compliance/review/items.rs)

| Method                         | Endpoint                                    | Returns                    |
| ------------------------------ | ------------------------------------------- | -------------------------- |
| `retrieve(ItemRetrieveParams)` | `GET /v1/compliance/review/items/{item_id}` | `BetaComplianceReviewItem` |

## [`client.beta().organization()`](src/resources/beta/organization/mod.rs)

| Method                                 | Endpoint                   | Returns            |
| -------------------------------------- | -------------------------- | ------------------ |
| `retrieve(OrganizationRetrieveParams)` | `GET /v1/organizations/me` | `BetaOrganization` |

## [`client.beta().organization().api_keys()`](src/resources/beta/organization/api_keys.rs)

| Method                           | Endpoint                                       | Returns            |
| -------------------------------- | ---------------------------------------------- | ------------------ |
| `retrieve(ApiKeyRetrieveParams)` | `GET /v1/organizations/api_keys/{api_key_id}`  | `BetaApiKey`       |
| `update(ApiKeyUpdateParams)`     | `POST /v1/organizations/api_keys/{api_key_id}` | `BetaApiKey`       |
| `list(ApiKeyListParams)`         | `GET /v1/organizations/api_keys`               | `Page<BetaApiKey>` |

## [`client.beta().organization().external_keys()`](src/resources/beta/organization/external_keys.rs)

| Method                                | Endpoint                                                          | Returns                       |
| ------------------------------------- | ----------------------------------------------------------------- | ----------------------------- |
| `create(ExternalKeyCreateParams)`     | `POST /v1/organizations/external_keys`                            | `BetaExternalKey`             |
| `retrieve(ExternalKeyRetrieveParams)` | `GET /v1/organizations/external_keys/{external_key_id}`           | `BetaExternalKey`             |
| `update(ExternalKeyUpdateParams)`     | `POST /v1/organizations/external_keys/{external_key_id}`          | `BetaExternalKey`             |
| `list(ExternalKeyListParams)`         | `GET /v1/organizations/external_keys`                             | `Page<BetaExternalKey>`       |
| `delete(ExternalKeyDeleteParams)`     | `DELETE /v1/organizations/external_keys/{external_key_id}`        | `ExternalKeyDeleteResponse`   |
| `validate(ExternalKeyValidateParams)` | `POST /v1/organizations/external_keys/{external_key_id}/validate` | `ExternalKeyValidateResponse` |

## [`client.beta().organization().federation().issuers()`](src/resources/beta/organization/federation/issuers.rs)

| Method                           | Endpoint                                                                   | Returns                      |
| -------------------------------- | -------------------------------------------------------------------------- | ---------------------------- |
| `create(IssuerCreateParams)`     | `POST /v1/organizations/federation_issuers`                                | `BetaFederationIssuer`       |
| `retrieve(IssuerRetrieveParams)` | `GET /v1/organizations/federation_issuers/{federation_issuer_id}`          | `BetaFederationIssuer`       |
| `update(IssuerUpdateParams)`     | `POST /v1/organizations/federation_issuers/{federation_issuer_id}`         | `BetaFederationIssuer`       |
| `list(IssuerListParams)`         | `GET /v1/organizations/federation_issuers`                                 | `Page<BetaFederationIssuer>` |
| `archive(IssuerArchiveParams)`   | `POST /v1/organizations/federation_issuers/{federation_issuer_id}/archive` | `BetaFederationIssuer`       |

## [`client.beta().organization().federation().rules()`](src/resources/beta/organization/federation/rules/mod.rs)

| Method                         | Endpoint                                                               | Returns                    |
| ------------------------------ | ---------------------------------------------------------------------- | -------------------------- |
| `create(RuleCreateParams)`     | `POST /v1/organizations/federation_rules`                              | `BetaFederationRule`       |
| `retrieve(RuleRetrieveParams)` | `GET /v1/organizations/federation_rules/{federation_rule_id}`          | `BetaFederationRule`       |
| `update(RuleUpdateParams)`     | `POST /v1/organizations/federation_rules/{federation_rule_id}`         | `BetaFederationRule`       |
| `list(RuleListParams)`         | `GET /v1/organizations/federation_rules`                               | `Page<BetaFederationRule>` |
| `archive(RuleArchiveParams)`   | `POST /v1/organizations/federation_rules/{federation_rule_id}/archive` | `BetaFederationRule`       |

## [`client.beta().organization().federation().rules().workspaces()`](src/resources/beta/organization/federation/rules/workspaces.rs)

| Method                          | Endpoint                                                                                   | Returns                             |
| ------------------------------- | ------------------------------------------------------------------------------------------ | ----------------------------------- |
| `list(WorkspaceListParams)`     | `GET /v1/organizations/federation_rules/{federation_rule_id}/workspaces`                   | `Page<BetaFederationRuleWorkspace>` |
| `add(WorkspaceAddParams)`       | `POST /v1/organizations/federation_rules/{federation_rule_id}/workspaces`                  | `BetaFederationRuleWorkspace`       |
| `remove(WorkspaceRemoveParams)` | `DELETE /v1/organizations/federation_rules/{federation_rule_id}/workspaces/{workspace_id}` | `WorkspaceRemoveResponse`           |

## [`client.beta().organization().invites()`](src/resources/beta/organization/invites.rs)

| Method                           | Endpoint                                       | Returns                        |
| -------------------------------- | ---------------------------------------------- | ------------------------------ |
| `create(InviteCreateParams)`     | `POST /v1/organizations/invites`               | `BetaOrganizationInvite`       |
| `retrieve(InviteRetrieveParams)` | `GET /v1/organizations/invites/{invite_id}`    | `BetaOrganizationInvite`       |
| `list(InviteListParams)`         | `GET /v1/organizations/invites`                | `Page<BetaOrganizationInvite>` |
| `delete(InviteDeleteParams)`     | `DELETE /v1/organizations/invites/{invite_id}` | `InviteDeleteResponse`         |

## [`client.beta().organization().service_accounts()`](src/resources/beta/organization/service_accounts/mod.rs)

| Method                                   | Endpoint                                                               | Returns                    |
| ---------------------------------------- | ---------------------------------------------------------------------- | -------------------------- |
| `create(ServiceAccountCreateParams)`     | `POST /v1/organizations/service_accounts`                              | `BetaServiceAccount`       |
| `retrieve(ServiceAccountRetrieveParams)` | `GET /v1/organizations/service_accounts/{service_account_id}`          | `BetaServiceAccount`       |
| `update(ServiceAccountUpdateParams)`     | `POST /v1/organizations/service_accounts/{service_account_id}`         | `BetaServiceAccount`       |
| `list(ServiceAccountListParams)`         | `GET /v1/organizations/service_accounts`                               | `Page<BetaServiceAccount>` |
| `archive(ServiceAccountArchiveParams)`   | `POST /v1/organizations/service_accounts/{service_account_id}/archive` | `BetaServiceAccount`       |

## [`client.beta().organization().service_accounts().workspaces()`](src/resources/beta/organization/service_accounts/workspaces.rs)

| Method                          | Endpoint                                                                                   | Returns                                   |
| ------------------------------- | ------------------------------------------------------------------------------------------ | ----------------------------------------- |
| `list(WorkspaceListParams)`     | `GET /v1/organizations/service_accounts/{service_account_id}/workspaces`                   | `Page<BetaServiceAccountWorkspaceMember>` |
| `add(WorkspaceAddParams)`       | `POST /v1/organizations/service_accounts/{service_account_id}/workspaces`                  | `BetaServiceAccountWorkspaceMember`       |
| `remove(WorkspaceRemoveParams)` | `DELETE /v1/organizations/service_accounts/{service_account_id}/workspaces/{workspace_id}` | `WorkspaceRemoveResponse`                 |

## [`client.beta().organization().external_storage()`](src/resources/beta/organization/external_storage.rs)

| Method                                    | Endpoint                                                                 | Returns                      |
| ----------------------------------------- | ------------------------------------------------------------------------ | ---------------------------- |
| `create(ExternalStorageCreateParams)`     | `POST /v1/organizations/external_storage`                                | `BetaExternalStorage`        |
| `retrieve(ExternalStorageRetrieveParams)` | `GET /v1/organizations/external_storage/{external_storage_id}`           | `BetaExternalStorage`        |
| `update(ExternalStorageUpdateParams)`     | `POST /v1/organizations/external_storage/{external_storage_id}`          | `BetaExternalStorage`        |
| `list(ExternalStorageListParams)`         | `GET /v1/organizations/external_storage`                                 | `Page<BetaExternalStorage>`  |
| `delete(ExternalStorageDeleteParams)`     | `DELETE /v1/organizations/external_storage/{external_storage_id}`        | `BetaDeletedExternalStorage` |
| `activate(ExternalStorageActivateParams)` | `POST /v1/organizations/external_storage/{external_storage_id}/activate` | `BetaExternalStorage`        |

## [`client.beta().organization().providers().google().projects().data_controls()`](src/resources/beta/organization/providers/google/projects/data_controls.rs)

| Method                                | Endpoint                                                                          | Returns                                |
| ------------------------------------- | --------------------------------------------------------------------------------- | -------------------------------------- |
| `retrieve(DataControlRetrieveParams)` | `GET /v1/organizations/providers/google/projects/{project_number}/data_controls`  | `BetaGoogleManagedProjectDataControls` |
| `update(DataControlUpdateParams)`     | `POST /v1/organizations/providers/google/projects/{project_number}/data_controls` | `BetaGoogleManagedProjectDataControls` |

## [`client.beta().organization().users()`](src/resources/beta/organization/users.rs)

| Method                         | Endpoint                                          | Returns                      |
| ------------------------------ | ------------------------------------------------- | ---------------------------- |
| `retrieve(UserRetrieveParams)` | `GET /v1/organizations/users/{user_id}`           | `BetaOrganizationUser`       |
| `update(UserUpdateParams)`     | `POST /v1/organizations/users/{user_id}`          | `BetaOrganizationUser`       |
| `list(UserListParams)`         | `GET /v1/organizations/users`                     | `Page<BetaOrganizationUser>` |
| `remove(UserRemoveParams)`     | `DELETE /v1/organizations/users/{user_id}`        | `UserRemoveResponse`         |
| `sign_out(UserSignOutParams)`  | `POST /v1/organizations/users/{user_id}/sign_out` | `BetaOrganizationUser`       |

## [`client.beta().organization().workspaces()`](src/resources/beta/organization/workspaces/mod.rs)

| Method                              | Endpoint                                                   | Returns               |
| ----------------------------------- | ---------------------------------------------------------- | --------------------- |
| `create(WorkspaceCreateParams)`     | `POST /v1/organizations/workspaces`                        | `BetaWorkspace`       |
| `retrieve(WorkspaceRetrieveParams)` | `GET /v1/organizations/workspaces/{workspace_id}`          | `BetaWorkspace`       |
| `update(WorkspaceUpdateParams)`     | `POST /v1/organizations/workspaces/{workspace_id}`         | `BetaWorkspace`       |
| `list(WorkspaceListParams)`         | `GET /v1/organizations/workspaces`                         | `Page<BetaWorkspace>` |
| `archive(WorkspaceArchiveParams)`   | `POST /v1/organizations/workspaces/{workspace_id}/archive` | `BetaWorkspace`       |

## [`client.beta().organization().workspaces().rate_limits()`](src/resources/beta/organization/workspaces/rate_limits.rs)

| Method                          | Endpoint                                                                       | Returns                        |
| ------------------------------- | ------------------------------------------------------------------------------ | ------------------------------ |
| `update(RateLimitUpdateParams)` | `POST /v1/organizations/workspaces/{workspace_id}/rate_limits/{rate_limit_id}` | `BetaWorkspaceRateLimit`       |
| `list(RateLimitListParams)`     | `GET /v1/organizations/workspaces/{workspace_id}/rate_limits`                  | `Page<BetaWorkspaceRateLimit>` |

## [`client.beta().organization().workspaces().members()`](src/resources/beta/organization/workspaces/members.rs)

| Method                           | Endpoint                                                               | Returns                     |
| -------------------------------- | ---------------------------------------------------------------------- | --------------------------- |
| `retrieve(MemberRetrieveParams)` | `GET /v1/organizations/workspaces/{workspace_id}/members/{user_id}`    | `BetaWorkspaceMember`       |
| `update(MemberUpdateParams)`     | `POST /v1/organizations/workspaces/{workspace_id}/members/{user_id}`   | `BetaWorkspaceMember`       |
| `list(MemberListParams)`         | `GET /v1/organizations/workspaces/{workspace_id}/members`              | `Page<BetaWorkspaceMember>` |
| `add(MemberAddParams)`           | `POST /v1/organizations/workspaces/{workspace_id}/members`             | `BetaWorkspaceMember`       |
| `remove(MemberRemoveParams)`     | `DELETE /v1/organizations/workspaces/{workspace_id}/members/{user_id}` | `MemberRemoveResponse`      |

## [`client.beta().organization().workspaces().service_accounts()`](src/resources/beta/organization/workspaces/service_accounts.rs)

| Method                                   | Endpoint                                                                                   | Returns                                   |
| ---------------------------------------- | ------------------------------------------------------------------------------------------ | ----------------------------------------- |
| `retrieve(ServiceAccountRetrieveParams)` | `GET /v1/organizations/workspaces/{workspace_id}/service_accounts/{service_account_id}`    | `BetaServiceAccountWorkspaceMember`       |
| `update(ServiceAccountUpdateParams)`     | `POST /v1/organizations/workspaces/{workspace_id}/service_accounts/{service_account_id}`   | `BetaServiceAccountWorkspaceMember`       |
| `list(ServiceAccountListParams)`         | `GET /v1/organizations/workspaces/{workspace_id}/service_accounts`                         | `Page<BetaServiceAccountWorkspaceMember>` |
| `add(ServiceAccountAddParams)`           | `POST /v1/organizations/workspaces/{workspace_id}/service_accounts`                        | `BetaServiceAccountWorkspaceMember`       |
| `remove(ServiceAccountRemoveParams)`     | `DELETE /v1/organizations/workspaces/{workspace_id}/service_accounts/{service_account_id}` | `ServiceAccountRemoveResponse`            |

## [`client.beta().organization().rate_limits()`](src/resources/beta/organization/rate_limits.rs)

| Method                      | Endpoint                            | Returns                           |
| --------------------------- | ----------------------------------- | --------------------------------- |
| `list(RateLimitListParams)` | `GET /v1/organizations/rate_limits` | `Page<BetaOrganizationRateLimit>` |

## [`client.beta().organization().compliance_settings()`](src/resources/beta/organization/compliance_settings.rs)

| Method                                      | Endpoint                                     | Returns                  |
| ------------------------------------------- | -------------------------------------------- | ------------------------ |
| `retrieve(ComplianceSettingRetrieveParams)` | `GET /v1/organizations/compliance_settings`  | `BetaComplianceSettings` |
| `update(ComplianceSettingUpdateParams)`     | `POST /v1/organizations/compliance_settings` | `BetaComplianceSettings` |

## [`client.beta().organization().ip_allowlist()`](src/resources/beta/organization/ip_allowlist.rs)

| Method                                | Endpoint                              | Returns           |
| ------------------------------------- | ------------------------------------- | ----------------- |
| `retrieve(IpAllowlistRetrieveParams)` | `GET /v1/organizations/ip_allowlist`  | `BetaIpAllowlist` |
| `update(IpAllowlistUpdateParams)`     | `POST /v1/organizations/ip_allowlist` | `BetaIpAllowlist` |

## [`client.beta().organization().analytics().summaries()`](src/resources/beta/organization/analytics/summaries.rs)

| Method                    | Endpoint                                    | Returns                                       |
| ------------------------- | ------------------------------------------- | --------------------------------------------- |
| `list(SummaryListParams)` | `GET /v1/organizations/analytics/summaries` | `Page<BetaAnalyticsSingleDayActivitySummary>` |

## [`client.beta().organization().analytics().users()`](src/resources/beta/organization/analytics/users.rs)

| Method                 | Endpoint                                | Returns                           |
| ---------------------- | --------------------------------------- | --------------------------------- |
| `list(UserListParams)` | `GET /v1/organizations/analytics/users` | `Page<BetaAnalyticsUserActivity>` |

## [`client.beta().organization().analytics().apps().chat().projects()`](src/resources/beta/organization/analytics/apps/chat/projects.rs)

| Method                    | Endpoint                                             | Returns                              |
| ------------------------- | ---------------------------------------------------- | ------------------------------------ |
| `list(ProjectListParams)` | `GET /v1/organizations/analytics/apps/chat/projects` | `Page<BetaAnalyticsProjectActivity>` |

## [`client.beta().organization().analytics().projects()`](src/resources/beta/organization/analytics/projects.rs)

| Method                    | Endpoint                                   | Returns                                     |
| ------------------------- | ------------------------------------------ | ------------------------------------------- |
| `list(ProjectListParams)` | `GET /v1/organizations/analytics/projects` | `Page<BetaAnalyticsSessionProjectActivity>` |

## [`client.beta().organization().analytics().connectors()`](src/resources/beta/organization/analytics/connectors.rs)

| Method                      | Endpoint                                     | Returns                                |
| --------------------------- | -------------------------------------------- | -------------------------------------- |
| `list(ConnectorListParams)` | `GET /v1/organizations/analytics/connectors` | `Page<BetaAnalyticsConnectorActivity>` |

## [`client.beta().organization().analytics().plugins()`](src/resources/beta/organization/analytics/plugins.rs)

| Method                   | Endpoint                                  | Returns                             |
| ------------------------ | ----------------------------------------- | ----------------------------------- |
| `list(PluginListParams)` | `GET /v1/organizations/analytics/plugins` | `Page<BetaAnalyticsPluginActivity>` |

## [`client.beta().organization().analytics().skills()`](src/resources/beta/organization/analytics/skills.rs)

| Method                  | Endpoint                                 | Returns                            |
| ----------------------- | ---------------------------------------- | ---------------------------------- |
| `list(SkillListParams)` | `GET /v1/organizations/analytics/skills` | `Page<BetaAnalyticsSkillActivity>` |

## [`client.beta().organization().analytics().artifacts()`](src/resources/beta/organization/analytics/artifacts.rs)

| Method                     | Endpoint                                    | Returns                               |
| -------------------------- | ------------------------------------------- | ------------------------------------- |
| `list(ArtifactListParams)` | `GET /v1/organizations/analytics/artifacts` | `Page<BetaAnalyticsArtifactActivity>` |

## [`client.beta().organization().analytics().usage()`](src/resources/beta/organization/analytics/usage.rs)

| Method                  | Endpoint                                | Returns                        |
| ----------------------- | --------------------------------------- | ------------------------------ |
| `list(UsageListParams)` | `GET /v1/organizations/analytics/usage` | `Page<BetaAnalyticsUsageItem>` |

## [`client.beta().organization().analytics().cost()`](src/resources/beta/organization/analytics/cost.rs)

| Method                 | Endpoint                               | Returns                       |
| ---------------------- | -------------------------------------- | ----------------------------- |
| `list(CostListParams)` | `GET /v1/organizations/analytics/cost` | `Page<BetaAnalyticsCostItem>` |

## [`client.beta().organization().analytics().usage_report()`](src/resources/beta/organization/analytics/usage_report.rs)

| Method                        | Endpoint                                       | Returns                                    |
| ----------------------------- | ---------------------------------------------- | ------------------------------------------ |
| `list(UsageReportListParams)` | `GET /v1/organizations/analytics/usage_report` | `Page<BetaAnalyticsUsageReportTimeBucket>` |

## [`client.beta().organization().analytics().user_usage_report()`](src/resources/beta/organization/analytics/user_usage_report.rs)

| Method                            | Endpoint                                            | Returns                             |
| --------------------------------- | --------------------------------------------------- | ----------------------------------- |
| `list(UserUsageReportListParams)` | `GET /v1/organizations/analytics/user_usage_report` | `Page<BetaAnalyticsUsageUsersItem>` |

## [`client.beta().organization().analytics().cost_report()`](src/resources/beta/organization/analytics/cost_report.rs)

| Method                       | Endpoint                                      | Returns                                   |
| ---------------------------- | --------------------------------------------- | ----------------------------------------- |
| `list(CostReportListParams)` | `GET /v1/organizations/analytics/cost_report` | `Page<BetaAnalyticsCostReportTimeBucket>` |

## [`client.beta().organization().analytics().user_cost_report()`](src/resources/beta/organization/analytics/user_cost_report.rs)

| Method                           | Endpoint                                           | Returns                            |
| -------------------------------- | -------------------------------------------------- | ---------------------------------- |
| `list(UserCostReportListParams)` | `GET /v1/organizations/analytics/user_cost_report` | `Page<BetaAnalyticsCostUsersItem>` |

## [`client.beta().organization().spend_limits()`](src/resources/beta/organization/spend_limits/mod.rs)

| Method                               | Endpoint                                                 | Returns                    |
| ------------------------------------ | -------------------------------------------------------- | -------------------------- |
| `retrieve(SpendLimitRetrieveParams)` | `GET /v1/organizations/spend_limits/{spend_limit_id}`    | `BetaSpendLimit`           |
| `list(SpendLimitListParams)`         | `GET /v1/organizations/spend_limits`                     | `Page<BetaSpendLimit>`     |
| `delete(SpendLimitDeleteParams)`     | `DELETE /v1/organizations/spend_limits/{spend_limit_id}` | `SpendLimitDeleteResponse` |
| `set(SpendLimitSetParams)`           | `POST /v1/organizations/spend_limits`                    | `BetaSpendLimit`           |

## [`client.beta().organization().spend_limits().effective()`](src/resources/beta/organization/spend_limits/effective.rs)

| Method                      | Endpoint                                       | Returns                  |
| --------------------------- | ---------------------------------------------- | ------------------------ |
| `list(EffectiveListParams)` | `GET /v1/organizations/spend_limits/effective` | `Page<BetaSpendSummary>` |

## [`client.beta().organization().spend_limits().increase_requests()`](src/resources/beta/organization/spend_limits/increase_requests.rs)

| Method                                    | Endpoint                                                                                         | Returns                               |
| ----------------------------------------- | ------------------------------------------------------------------------------------------------ | ------------------------------------- |
| `retrieve(IncreaseRequestRetrieveParams)` | `GET /v1/organizations/spend_limit_increase_requests/{spend_limit_increase_request_id}`          | `BetaSpendLimitIncreaseRequest`       |
| `list(IncreaseRequestListParams)`         | `GET /v1/organizations/spend_limit_increase_requests`                                            | `Page<BetaSpendLimitIncreaseRequest>` |
| `approve(IncreaseRequestApproveParams)`   | `POST /v1/organizations/spend_limit_increase_requests/{spend_limit_increase_request_id}/approve` | `IncreaseRequestApproveResponse`      |
| `deny(IncreaseRequestDenyParams)`         | `POST /v1/organizations/spend_limit_increase_requests/{spend_limit_increase_request_id}/deny`    | `BetaSpendLimitIncreaseRequest`       |

## [`client.beta().organization().rbac_groups()`](src/resources/beta/organization/rbac_groups/mod.rs)

| Method                              | Endpoint                                               | Returns                |
| ----------------------------------- | ------------------------------------------------------ | ---------------------- |
| `create(RbacGroupCreateParams)`     | `POST /v1/organizations/rbac_groups`                   | `BetaRbacGroup`        |
| `retrieve(RbacGroupRetrieveParams)` | `GET /v1/organizations/rbac_groups/{rbac_group_id}`    | `BetaRbacGroup`        |
| `update(RbacGroupUpdateParams)`     | `POST /v1/organizations/rbac_groups/{rbac_group_id}`   | `BetaRbacGroup`        |
| `list(RbacGroupListParams)`         | `GET /v1/organizations/rbac_groups`                    | `Page<BetaRbacGroup>`  |
| `delete(RbacGroupDeleteParams)`     | `DELETE /v1/organizations/rbac_groups/{rbac_group_id}` | `BetaDeletedRbacGroup` |

## [`client.beta().organization().rbac_groups().members()`](src/resources/beta/organization/rbac_groups/members.rs)

| Method                       | Endpoint                                                                 | Returns                      |
| ---------------------------- | ------------------------------------------------------------------------ | ---------------------------- |
| `list(MemberListParams)`     | `GET /v1/organizations/rbac_groups/{rbac_group_id}/members`              | `Page<BetaRbacGroupMember>`  |
| `add(MemberAddParams)`       | `POST /v1/organizations/rbac_groups/{rbac_group_id}/members`             | `BetaRbacGroupMember`        |
| `remove(MemberRemoveParams)` | `DELETE /v1/organizations/rbac_groups/{rbac_group_id}/members/{user_id}` | `BetaDeletedRbacGroupMember` |

## [`client.beta().organization().rbac_roles()`](src/resources/beta/organization/rbac_roles/mod.rs)

| Method                             | Endpoint                                          | Returns              |
| ---------------------------------- | ------------------------------------------------- | -------------------- |
| `retrieve(RbacRoleRetrieveParams)` | `GET /v1/organizations/rbac_roles/{rbac_role_id}` | `BetaRbacRole`       |
| `list(RbacRoleListParams)`         | `GET /v1/organizations/rbac_roles`                | `Page<BetaRbacRole>` |

## [`client.beta().organization().rbac_roles().permissions()`](src/resources/beta/organization/rbac_roles/permissions.rs)

| Method                       | Endpoint                                                      | Returns                        |
| ---------------------------- | ------------------------------------------------------------- | ------------------------------ |
| `list(PermissionListParams)` | `GET /v1/organizations/rbac_roles/{rbac_role_id}/permissions` | `Page<BetaRbacRolePermission>` |

## [`client.beta().organization().plugins()`](src/resources/beta/organization/plugins/mod.rs)

| Method                           | Endpoint                                       | Returns             |
| -------------------------------- | ---------------------------------------------- | ------------------- |
| `create(PluginCreateParams)`     | `POST /v1/organizations/plugins`               | `BetaPlugin`        |
| `retrieve(PluginRetrieveParams)` | `GET /v1/organizations/plugins/{plugin_id}`    | `BetaPlugin`        |
| `update(PluginUpdateParams)`     | `POST /v1/organizations/plugins/{plugin_id}`   | `BetaPlugin`        |
| `list(PluginListParams)`         | `GET /v1/organizations/plugins`                | `Page<BetaPlugin>`  |
| `delete(PluginDeleteParams)`     | `DELETE /v1/organizations/plugins/{plugin_id}` | `BetaDeletedPlugin` |

## [`client.beta().organization().plugins().versions()`](src/resources/beta/organization/plugins/versions.rs)

| Method                            | Endpoint                                                               | Returns                   |
| --------------------------------- | ---------------------------------------------------------------------- | ------------------------- |
| `create(VersionCreateParams)`     | `POST /v1/organizations/plugins/{plugin_id}/versions`                  | `BetaPluginVersion`       |
| `retrieve(VersionRetrieveParams)` | `GET /v1/organizations/plugins/{plugin_id}/versions/{version}`         | `BetaPluginVersion`       |
| `list(VersionListParams)`         | `GET /v1/organizations/plugins/{plugin_id}/versions`                   | `Page<BetaPluginVersion>` |
| `download(VersionDownloadParams)` | `GET /v1/organizations/plugins/{plugin_id}/versions/{version}/content` | `ByteStream`              |

## [`client.beta().organization().plugins().installation_settings()`](src/resources/beta/organization/plugins/installation_settings.rs)

| Method                                    | Endpoint                                                                      | Returns                                |
| ----------------------------------------- | ----------------------------------------------------------------------------- | -------------------------------------- |
| `update(InstallationSettingUpdateParams)` | `POST /v1/organizations/plugins/{plugin_id}/installation_settings/{target}`   | `BetaPluginInstallationSetting`        |
| `list(InstallationSettingListParams)`     | `GET /v1/organizations/plugins/{plugin_id}/installation_settings`             | `Page<BetaPluginInstallationSetting>`  |
| `remove(InstallationSettingRemoveParams)` | `DELETE /v1/organizations/plugins/{plugin_id}/installation_settings/{target}` | `BetaDeletedPluginInstallationSetting` |

## [`client.beta().organization().plugins().shares()`](src/resources/beta/organization/plugins/shares.rs)

| Method                  | Endpoint                                           | Returns                 |
| ----------------------- | -------------------------------------------------- | ----------------------- |
| `list(ShareListParams)` | `GET /v1/organizations/plugins/{plugin_id}/shares` | `Page<BetaPluginShare>` |

## [`client.beta().organization().plugin_marketplaces()`](src/resources/beta/organization/plugin_marketplaces.rs)

| Method                                                           | Endpoint                                                         | Returns                                 |
| ---------------------------------------------------------------- | ---------------------------------------------------------------- | --------------------------------------- |
| `retrieve(PluginMarketplaceRetrieveParams)`                      | `GET /v1/organizations/plugin_marketplaces/{marketplace_id}`     | `BetaPluginMarketplace`                 |
| `update(PluginMarketplaceUpdateParams)`                          | `POST /v1/organizations/plugin_marketplaces/{marketplace_id}`    | `BetaPluginMarketplace`                 |
| `list(PluginMarketplaceListParams)`                              | `GET /v1/organizations/plugin_marketplaces`                      | `Page<BetaPluginMarketplace>`           |
| `validate_archive(PluginMarketplaceValidateArchiveParams)`       | `POST /v1/organizations/plugin_marketplaces/validate_archive`    | `BetaPluginMarketplaceValidationReport` |
| `validate_repository(PluginMarketplaceValidateRepositoryParams)` | `POST /v1/organizations/plugin_marketplaces/validate_repository` | `BetaPluginMarketplaceValidationReport` |

## [`client.beta().organization().academy().enrollments()`](src/resources/beta/organization/academy/enrollments.rs)

| Method                       | Endpoint                                    | Returns                       |
| ---------------------------- | ------------------------------------------- | ----------------------------- |
| `list(EnrollmentListParams)` | `GET /v1/organizations/academy/enrollments` | `Page<BetaAcademyEnrollment>` |

## [`client.beta().organization().connectors()`](src/resources/beta/organization/connectors/mod.rs)

| Method                              | Endpoint                                          | Returns               |
| ----------------------------------- | ------------------------------------------------- | --------------------- |
| `retrieve(ConnectorRetrieveParams)` | `GET /v1/organizations/connectors/{connector_id}` | `BetaConnector`       |
| `list(ConnectorListParams)`         | `GET /v1/organizations/connectors`                | `Page<BetaConnector>` |

## [`client.beta().organization().connectors().rbac_roles()`](src/resources/beta/organization/connectors/rbac_roles.rs)

| Method                     | Endpoint                                                     | Returns                       |
| -------------------------- | ------------------------------------------------------------ | ----------------------------- |
| `list(RbacRoleListParams)` | `GET /v1/organizations/connectors/{connector_id}/rbac_roles` | `Page<BetaConnectorRbacRole>` |

## [`client.beta().organization().connector_requests()`](src/resources/beta/organization/connector_requests/mod.rs)

| Method                                     | Endpoint                                                                     | Returns                      |
| ------------------------------------------ | ---------------------------------------------------------------------------- | ---------------------------- |
| `retrieve(ConnectorRequestRetrieveParams)` | `GET /v1/organizations/connector_requests/{directory_connector_id}`          | `BetaConnectorRequest`       |
| `list(ConnectorRequestListParams)`         | `GET /v1/organizations/connector_requests`                                   | `Page<BetaConnectorRequest>` |
| `approve(ConnectorRequestApproveParams)`   | `POST /v1/organizations/connector_requests/{directory_connector_id}/approve` | `BetaConnectorRequest`       |
| `deny(ConnectorRequestDenyParams)`         | `POST /v1/organizations/connector_requests/{directory_connector_id}/deny`    | `BetaConnectorRequest`       |

## [`client.beta().organization().connector_requests().requesters()`](src/resources/beta/organization/connector_requests/requesters.rs)

| Method                      | Endpoint                                                                       | Returns                               |
| --------------------------- | ------------------------------------------------------------------------------ | ------------------------------------- |
| `list(RequesterListParams)` | `GET /v1/organizations/connector_requests/{directory_connector_id}/requesters` | `Page<BetaConnectorRequestRequester>` |

## [`client.beta().organization().connector_request_blocks()`](src/resources/beta/organization/connector_request_blocks.rs)

| Method                                          | Endpoint                                                                     | Returns                            |
| ----------------------------------------------- | ---------------------------------------------------------------------------- | ---------------------------------- |
| `retrieve(ConnectorRequestBlockRetrieveParams)` | `GET /v1/organizations/connector_request_blocks/{directory_connector_id}`    | `BetaConnectorRequestBlock`        |
| `list(ConnectorRequestBlockListParams)`         | `GET /v1/organizations/connector_request_blocks`                             | `Page<BetaConnectorRequestBlock>`  |
| `delete(ConnectorRequestBlockDeleteParams)`     | `DELETE /v1/organizations/connector_request_blocks/{directory_connector_id}` | `BetaDeletedConnectorRequestBlock` |
| `set(ConnectorRequestBlockSetParams)`           | `POST /v1/organizations/connector_request_blocks/{directory_connector_id}`   | `BetaConnectorRequestBlock`        |

## [`client.beta().organization().telemetry_destinations()`](src/resources/beta/organization/telemetry_destinations/mod.rs)

| Method                                         | Endpoint                                                              | Returns                                |
| ---------------------------------------------- | --------------------------------------------------------------------- | -------------------------------------- |
| `create(TelemetryDestinationCreateParams)`     | `POST /v1/organizations/telemetry_destinations`                       | `BetaTelemetryDestination`             |
| `retrieve(TelemetryDestinationRetrieveParams)` | `GET /v1/organizations/telemetry_destinations/{destination_id}`       | `BetaTelemetryDestination`             |
| `update(TelemetryDestinationUpdateParams)`     | `POST /v1/organizations/telemetry_destinations/{destination_id}`      | `BetaTelemetryDestination`             |
| `list(TelemetryDestinationListParams)`         | `GET /v1/organizations/telemetry_destinations`                        | `Page<BetaTelemetryDestination>`       |
| `delete(TelemetryDestinationDeleteParams)`     | `DELETE /v1/organizations/telemetry_destinations/{destination_id}`    | `BetaDeletedTelemetryDestination`      |
| `test(TelemetryDestinationTestParams)`         | `POST /v1/organizations/telemetry_destinations/{destination_id}/test` | `BetaTelemetryDestinationTestResponse` |

## [`client.beta().organization().telemetry_destinations().workspaces()`](src/resources/beta/organization/telemetry_destinations/workspaces.rs)

| Method                          | Endpoint                                                                                     | Returns                                    |
| ------------------------------- | -------------------------------------------------------------------------------------------- | ------------------------------------------ |
| `list(WorkspaceListParams)`     | `GET /v1/organizations/telemetry_destinations/{destination_id}/workspaces`                   | `Page<BetaTelemetryDestinationWorkspace>`  |
| `add(WorkspaceAddParams)`       | `POST /v1/organizations/telemetry_destinations/{destination_id}/workspaces/{workspace_id}`   | `BetaTelemetryDestinationWorkspace`        |
| `remove(WorkspaceRemoveParams)` | `DELETE /v1/organizations/telemetry_destinations/{destination_id}/workspaces/{workspace_id}` | `BetaDeletedTelemetryDestinationWorkspace` |

## [`client.beta().organization().webhooks()`](src/resources/beta/organization/webhooks.rs)

| Method                                                            | Endpoint                                                                          | Returns                                        |
| ----------------------------------------------------------------- | --------------------------------------------------------------------------------- | ---------------------------------------------- |
| `create(WebhookCreateParams)`                                     | `POST /v1/organizations/webhooks`                                                 | `BetaNewOrganizationWebhookEndpoint`           |
| `retrieve(WebhookRetrieveParams)`                                 | `GET /v1/organizations/webhooks/{webhook_endpoint_id}`                            | `BetaOrganizationWebhookEndpoint`              |
| `update(WebhookUpdateParams)`                                     | `POST /v1/organizations/webhooks/{webhook_endpoint_id}`                           | `BetaOrganizationWebhookEndpoint`              |
| `list(WebhookListParams)`                                         | `GET /v1/organizations/webhooks`                                                  | `Page<BetaOrganizationWebhookEndpoint>`        |
| `delete(WebhookDeleteParams)`                                     | `DELETE /v1/organizations/webhooks/{webhook_endpoint_id}`                         | `BetaDeletedOrganizationWebhookEndpoint`       |
| `regenerate_signing_secret(WebhookRegenerateSigningSecretParams)` | `POST /v1/organizations/webhooks/{webhook_endpoint_id}/regenerate_signing_secret` | `BetaOrganizationWebhookEndpointSigningSecret` |

## [`client.beta().organization().apps().project_tag_keys()`](src/resources/beta/organization/apps/project_tag_keys/mod.rs)

| Method                                  | Endpoint                                                           | Returns                   |
| --------------------------------------- | ------------------------------------------------------------------ | ------------------------- |
| `retrieve(ProjectTagKeyRetrieveParams)` | `GET /v1/organizations/apps/project_tag_keys/{project_tag_key_id}` | `BetaProjectTagKey`       |
| `list(ProjectTagKeyListParams)`         | `GET /v1/organizations/apps/project_tag_keys`                      | `Page<BetaProjectTagKey>` |

## [`client.beta().organization().apps().project_tag_keys().values()`](src/resources/beta/organization/apps/project_tag_keys/values.rs)

| Method                      | Endpoint                                                                   | Returns                     |
| --------------------------- | -------------------------------------------------------------------------- | --------------------------- |
| `create(ValueCreateParams)` | `POST /v1/organizations/apps/project_tag_keys/{project_tag_key_id}/values` | `BetaProjectTagValue`       |
| `list(ValueListParams)`     | `GET /v1/organizations/apps/project_tag_keys/{project_tag_key_id}/values`  | `Page<BetaProjectTagValue>` |

## [`client.beta().organization().apps().projects().tags()`](src/resources/beta/organization/apps/projects/tags.rs)

| Method                        | Endpoint                                                        | Returns           |
| ----------------------------- | --------------------------------------------------------------- | ----------------- |
| `retrieve(TagRetrieveParams)` | `GET /v1/organizations/apps/projects/{claude_project_id}/tags`  | `BetaProjectTags` |
| `update(TagUpdateParams)`     | `POST /v1/organizations/apps/projects/{claude_project_id}/tags` | `BetaProjectTags` |

## [`client.beta().organization().claude_code().managed_settings().configuration()`](src/resources/beta/organization/claude_code/managed_settings/configuration.rs)

| Method                                  | Endpoint                                                            | Returns                                      |
| --------------------------------------- | ------------------------------------------------------------------- | -------------------------------------------- |
| `retrieve(ConfigurationRetrieveParams)` | `GET /v1/organizations/claude_code/managed_settings/configuration`  | `BetaClaudeCodeManagedSettingsConfiguration` |
| `update(ConfigurationUpdateParams)`     | `POST /v1/organizations/claude_code/managed_settings/configuration` | `BetaClaudeCodeManagedSettingsConfiguration` |

## [`client.beta().organization().claude_code().managed_settings().rbac_groups()`](src/resources/beta/organization/claude_code/managed_settings/rbac_groups.rs)

| Method                              | Endpoint                                                                            | Returns                                               |
| ----------------------------------- | ----------------------------------------------------------------------------------- | ----------------------------------------------------- |
| `retrieve(RbacGroupRetrieveParams)` | `GET /v1/organizations/claude_code/managed_settings/rbac_groups/{rbac_group_id}`    | `BetaClaudeCodeRbacGroupManagedSettings`              |
| `list(RbacGroupListParams)`         | `GET /v1/organizations/claude_code/managed_settings/rbac_groups`                    | `Page<BetaClaudeCodeRbacGroupManagedSettingsSummary>` |
| `delete(RbacGroupDeleteParams)`     | `DELETE /v1/organizations/claude_code/managed_settings/rbac_groups/{rbac_group_id}` | `BetaDeletedClaudeCodeRbacGroupManagedSettings`       |
| `set(RbacGroupSetParams)`           | `POST /v1/organizations/claude_code/managed_settings/rbac_groups/{rbac_group_id}`   | `BetaClaudeCodeRbacGroupManagedSettings`              |

## [`client.beta().organization().claude_code().managed_settings().rbac_group_default()`](src/resources/beta/organization/claude_code/managed_settings/rbac_group_default.rs)

| Method                                     | Endpoint                                                                 | Returns                                         |
| ------------------------------------------ | ------------------------------------------------------------------------ | ----------------------------------------------- |
| `retrieve(RbacGroupDefaultRetrieveParams)` | `GET /v1/organizations/claude_code/managed_settings/rbac_group_default`  | `BetaClaudeCodeRbacGroupDefaultManagedSettings` |
| `update(RbacGroupDefaultUpdateParams)`     | `POST /v1/organizations/claude_code/managed_settings/rbac_group_default` | `BetaClaudeCodeRbacGroupDefaultManagedSettings` |

## [`client.beta().organization().claude_tag().slack_channels()`](src/resources/beta/organization/claude_tag/slack_channels.rs)

| Method                                 | Endpoint                                                  | Returns                            |
| -------------------------------------- | --------------------------------------------------------- | ---------------------------------- |
| `create(SlackChannelCreateParams)`     | `POST /v1/organizations/claude_tag/slack_channels`        | `BetaClaudeTagSlackChannel`        |
| `retrieve(SlackChannelRetrieveParams)` | `GET /v1/organizations/claude_tag/slack_channels/{id}`    | `BetaClaudeTagSlackChannel`        |
| `update(SlackChannelUpdateParams)`     | `POST /v1/organizations/claude_tag/slack_channels/{id}`   | `BetaClaudeTagSlackChannel`        |
| `list(SlackChannelListParams)`         | `GET /v1/organizations/claude_tag/slack_channels`         | `Page<BetaClaudeTagSlackChannel>`  |
| `delete(SlackChannelDeleteParams)`     | `DELETE /v1/organizations/claude_tag/slack_channels/{id}` | `BetaClaudeTagDeletedSlackChannel` |

## [`client.beta().organization().claude_tag().slack_workspaces()`](src/resources/beta/organization/claude_tag/slack_workspaces.rs)

| Method                                   | Endpoint                                                  | Returns                             |
| ---------------------------------------- | --------------------------------------------------------- | ----------------------------------- |
| `retrieve(SlackWorkspaceRetrieveParams)` | `GET /v1/organizations/claude_tag/slack_workspaces/{id}`  | `BetaClaudeTagSlackWorkspace`       |
| `update(SlackWorkspaceUpdateParams)`     | `POST /v1/organizations/claude_tag/slack_workspaces/{id}` | `BetaClaudeTagSlackWorkspace`       |
| `list(SlackWorkspaceListParams)`         | `GET /v1/organizations/claude_tag/slack_workspaces`       | `Page<BetaClaudeTagSlackWorkspace>` |

## [`client.beta().organization().claude_tag().bundles()`](src/resources/beta/organization/claude_tag/bundles/mod.rs)

| Method                           | Endpoint                                                | Returns                     |
| -------------------------------- | ------------------------------------------------------- | --------------------------- |
| `create(BundleCreateParams)`     | `POST /v1/organizations/claude_tag/bundles`             | `BetaClaudeTagBundle`       |
| `retrieve(BundleRetrieveParams)` | `GET /v1/organizations/claude_tag/bundles/{bundle_id}`  | `BetaClaudeTagBundle`       |
| `update(BundleUpdateParams)`     | `POST /v1/organizations/claude_tag/bundles/{bundle_id}` | `BetaClaudeTagBundle`       |
| `list(BundleListParams)`         | `GET /v1/organizations/claude_tag/bundles`              | `Page<BetaClaudeTagBundle>` |

## [`client.beta().organization().claude_tag().bundles().plugins()`](src/resources/beta/organization/claude_tag/bundles/plugins.rs)

| Method                           | Endpoint                                                        | Returns                      |
| -------------------------------- | --------------------------------------------------------------- | ---------------------------- |
| `retrieve(PluginRetrieveParams)` | `GET /v1/organizations/claude_tag/bundles/{bundle_id}/plugins`  | `BetaClaudeTagBundlePlugins` |
| `update(PluginUpdateParams)`     | `POST /v1/organizations/claude_tag/bundles/{bundle_id}/plugins` | `BetaClaudeTagBundlePlugins` |

## [`client.beta().organization().claude_tag().bundles().repositories()`](src/resources/beta/organization/claude_tag/bundles/repositories.rs)

| Method                               | Endpoint                                                             | Returns                           |
| ------------------------------------ | -------------------------------------------------------------------- | --------------------------------- |
| `retrieve(RepositoryRetrieveParams)` | `GET /v1/organizations/claude_tag/bundles/{bundle_id}/repositories`  | `BetaClaudeTagBundleRepositories` |
| `update(RepositoryUpdateParams)`     | `POST /v1/organizations/claude_tag/bundles/{bundle_id}/repositories` | `BetaClaudeTagBundleRepositories` |

## [`client.beta().organization().claude_tag().bundles().credentials()`](src/resources/beta/organization/claude_tag/bundles/credentials.rs)

| Method                               | Endpoint                                                                              | Returns                                |
| ------------------------------------ | ------------------------------------------------------------------------------------- | -------------------------------------- |
| `create(CredentialCreateParams)`     | `POST /v1/organizations/claude_tag/bundles/{bundle_id}/credentials`                   | `BetaClaudeTagBundleCredential`        |
| `retrieve(CredentialRetrieveParams)` | `GET /v1/organizations/claude_tag/bundles/{bundle_id}/credentials/{credential_id}`    | `BetaClaudeTagBundleCredential`        |
| `update(CredentialUpdateParams)`     | `POST /v1/organizations/claude_tag/bundles/{bundle_id}/credentials/{credential_id}`   | `BetaClaudeTagBundleCredential`        |
| `list(CredentialListParams)`         | `GET /v1/organizations/claude_tag/bundles/{bundle_id}/credentials`                    | `Page<BetaClaudeTagBundleCredential>`  |
| `delete(CredentialDeleteParams)`     | `DELETE /v1/organizations/claude_tag/bundles/{bundle_id}/credentials/{credential_id}` | `BetaClaudeTagDeletedBundleCredential` |

## [`client.beta().organization().claude_tag().bundles().domains()`](src/resources/beta/organization/claude_tag/bundles/domains.rs)

| Method                           | Endpoint                                                                      | Returns                            |
| -------------------------------- | ----------------------------------------------------------------------------- | ---------------------------------- |
| `create(DomainCreateParams)`     | `POST /v1/organizations/claude_tag/bundles/{bundle_id}/domains`               | `BetaClaudeTagBundleDomain`        |
| `retrieve(DomainRetrieveParams)` | `GET /v1/organizations/claude_tag/bundles/{bundle_id}/domains/{domain_id}`    | `BetaClaudeTagBundleDomain`        |
| `update(DomainUpdateParams)`     | `POST /v1/organizations/claude_tag/bundles/{bundle_id}/domains/{domain_id}`   | `BetaClaudeTagBundleDomain`        |
| `list(DomainListParams)`         | `GET /v1/organizations/claude_tag/bundles/{bundle_id}/domains`                | `Page<BetaClaudeTagBundleDomain>`  |
| `delete(DomainDeleteParams)`     | `DELETE /v1/organizations/claude_tag/bundles/{bundle_id}/domains/{domain_id}` | `BetaClaudeTagDeletedBundleDomain` |

## [`client.beta().organization().claude_tag().bundles().targets()`](src/resources/beta/organization/claude_tag/bundles/targets.rs)

| Method                           | Endpoint                                                                      | Returns                            |
| -------------------------------- | ----------------------------------------------------------------------------- | ---------------------------------- |
| `create(TargetCreateParams)`     | `POST /v1/organizations/claude_tag/bundles/{bundle_id}/targets`               | `BetaClaudeTagBundleTarget`        |
| `retrieve(TargetRetrieveParams)` | `GET /v1/organizations/claude_tag/bundles/{bundle_id}/targets/{target_id}`    | `BetaClaudeTagBundleTarget`        |
| `list(TargetListParams)`         | `GET /v1/organizations/claude_tag/bundles/{bundle_id}/targets`                | `Page<BetaClaudeTagBundleTarget>`  |
| `delete(TargetDeleteParams)`     | `DELETE /v1/organizations/claude_tag/bundles/{bundle_id}/targets/{target_id}` | `BetaClaudeTagDeletedBundleTarget` |

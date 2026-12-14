// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Beta names you can send in the `anthropic-beta` header.
///
/// See [Beta headers](https://platform.claude.com/docs/en/api/beta-headers) for how to send them and
/// where to find the name a feature needs.
///
/// Any string converts into this type, so you can send values that are newer than this version of the SDK.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum AnthropicBeta {
    /// Wire value: `computer-use-2024-10-22`.
    ComputerUse2024_10_22,
    /// Wire value: `computer-use-2025-01-24`.
    ComputerUse2025_01_24,
    /// Wire value: `output-128k-2025-02-19`.
    Output128k2025_02_19,
    /// Wire value: `mcp-client-2025-04-04`.
    McpClient2025_04_04,
    /// Wire value: `mcp-client-2025-11-20`.
    McpClient2025_11_20,
    /// Wire value: `dev-full-thinking-2025-05-14`.
    DevFullThinking2025_05_14,
    /// Wire value: `interleaved-thinking-2025-05-14`.
    InterleavedThinking2025_05_14,
    /// Wire value: `code-execution-2025-05-22`.
    CodeExecution2025_05_22,
    /// Wire value: `context-1m-2025-08-07`.
    Context1m2025_08_07,
    /// Wire value: `context-management-2025-06-27`.
    ContextManagement2025_06_27,
    /// Wire value: `model-context-window-exceeded-2025-08-26`.
    ModelContextWindowExceeded2025_08_26,
    /// Wire value: `fast-mode-2026-02-01`.
    FastMode2026_02_01,
    /// Wire value: `output-300k-2026-03-24`.
    Output300k2026_03_24,
    /// Wire value: `user-profiles-2026-03-24`.
    UserProfiles2026_03_24,
    /// Wire value: `user-profiles-2026-08-18`.
    UserProfiles2026_08_18,
    /// Wire value: `user-profiles-2026-09-04`.
    UserProfiles2026_09_04,
    /// Wire value: `advisor-tool-2026-03-01`.
    AdvisorTool2026_03_01,
    /// Wire value: `managed-agents-2026-04-01`.
    ManagedAgents2026_04_01,
    /// Wire value: `dreaming-2026-04-21`.
    Dreaming2026_04_21,
    /// Wire value: `thinking-token-count-2026-05-13`.
    ThinkingTokenCount2026_05_13,
    /// Wire value: `server-side-fallback-2026-06-01`.
    ServerSideFallback2026_06_01,
    /// Wire value: `server-side-fallback-2026-07-01`.
    ServerSideFallback2026_07_01,
    /// Wire value: `fallback-credit-2026-06-01`.
    FallbackCredit2026_06_01,
    /// Wire value: `fallback-credit-2026-07-01`.
    FallbackCredit2026_07_01,
    /// Wire value: `agent-memory-2026-07-22`.
    AgentMemory2026_07_22,
    /// Wire value: `mid-conversation-tool-changes-2026-07-01`.
    MidConversationToolChanges2026_07_01,
    /// Wire value: `compact-2026-01-12`.
    Compact2026_01_12,
    /// Wire value: `computer-use-2025-11-24`.
    ComputerUse2025_11_24,
    /// Wire value: `mcp-tunnels-2026-06-22`.
    McpTunnels2026_06_22,
    /// Wire value: `structured-outputs-2025-11-13`.
    StructuredOutputs2025_11_13,
    /// Wire value: `task-budgets-2026-03-13`.
    TaskBudgets2026_03_13,
    /// Wire value: `thinking-display-updates-2026-08-18`.
    ThinkingDisplayUpdates2026_08_18,
    /// Wire value: `mid-conversation-output-config-2026-07-01`.
    MidConversationOutputConfig2026_07_01,
    /// Wire value: `thinking-binding-controls-2026-08-01`.
    ThinkingBindingControls2026_08_01,
    /// Wire value: `mid-conversation-system-clear-at-2026-08-21`.
    MidConversationSystemClearAt2026_08_21,
    /// Wire value: `compact-2026-09-04`.
    Compact2026_09_04,
    /// Wire value: `inline-tools-2026-09-15`.
    InlineTools2026_09_15,
    /// Wire value: `mcp-client-2026-09-15`.
    McpClient2026_09_15,
    /// Wire value: `ce-plugins-2026-09-01`.
    CePlugins2026_09_01,
    /// Wire value: `spend-limit-reads-2026-09-26`.
    SpendLimitReads2026_09_26,
    /// Wire value: `telemetry-destinations-2026-08-11`.
    TelemetryDestinations2026_08_11,
    /// Wire value: `webhooks-2026-10-07`.
    Webhooks2026_10_07,
    /// Wire value: `admin-user-sign-out-2026-10-08`.
    AdminUserSignOut2026_10_08,
    /// Wire value: `message-threads-2026-08-12`.
    MessageThreads2026_08_12,
    /// Wire value: `analytics-usage-cost-2026-08-24`.
    AnalyticsUsageCost2026_08_24,
    /// Wire value: `experimental-claude-tag-2026-10-21`.
    ExperimentalClaudeTag2026_10_21,
    /// Wire value: `message-batches-2024-09-24`.
    #[deprecated(note = "This value is no longer needed. Remove it from your requests.")]
    MessageBatches2024_09_24,
    /// Wire value: `prompt-caching-2024-07-31`.
    #[deprecated(note = "This value is no longer needed. Remove it from your requests.")]
    PromptCaching2024_07_31,
    /// Wire value: `pdfs-2024-09-25`.
    #[deprecated(note = "This value is no longer needed. Remove it from your requests.")]
    Pdfs2024_09_25,
    /// Wire value: `token-counting-2024-11-01`.
    #[deprecated(note = "This value is no longer needed. Remove it from your requests.")]
    TokenCounting2024_11_01,
    /// Wire value: `token-efficient-tools-2025-02-19`.
    #[deprecated(note = "This value is no longer needed. Remove it from your requests.")]
    TokenEfficientTools2025_02_19,
    /// Wire value: `files-api-2025-04-14`.
    #[deprecated(
        note = "Sending this value selects the beta response shapes. Removing it moves you to the current shapes, so follow the migration steps: <https://platform.claude.com/docs/en/build-with-claude/files#migrate-from-files-api-2025-04-14>"
    )]
    FilesApi2025_04_14,
    /// Wire value: `extended-cache-ttl-2025-04-11`.
    #[deprecated(note = "This value is no longer needed. Remove it from your requests.")]
    ExtendedCacheTtl2025_04_11,
    /// Wire value: `skills-2025-10-02`.
    #[deprecated(
        note = "Sending this value selects the beta response shapes. Removing it moves you to the current shapes, so follow the migration steps: <https://platform.claude.com/docs/en/build-with-claude/skills-guide#migrate-from-skills-2025-10-02>"
    )]
    Skills2025_10_02,
    /// Wire value: `cache-diagnosis-2026-04-07`.
    #[deprecated(note = "This value is no longer needed. Remove it from your requests.")]
    CacheDiagnosis2026_04_07,
    /// Wire value: `ce-user-management-2026-07-13`.
    #[deprecated(note = "This value is no longer needed. Remove it from your requests.")]
    CeUserManagement2026_07_13,
    /// Wire value: `admin-ip-allowlist-2026-10-22`.
    AdminIpAllowlist2026_10_22,
    /// Wire value: `ce-claude-code-managed-settings-2026-10-06`.
    CeClaudeCodeManagedSettings2026_10_06,
    /// Wire value: `ce-connectors-2026-09-16`.
    CeConnectors2026_09_16,
    /// Wire value: `ce-project-tags-2026-10-09`.
    CeProjectTags2026_10_09,
    /// Wire value: `efs-2026-10-01`.
    Efs2026_10_01,
    /// Wire value: `google-managed-data-controls-2026-09-01`.
    GoogleManagedDataControls2026_09_01,
    /// Wire value: `platform-efs-attestation-2026-11-05`.
    PlatformEfsAttestation2026_11_05,
    /// Wire value: `user-profiles-billing-2026-10-01`.
    UserProfilesBilling2026_10_01,
    /// A value that this type does not list. Make one with `from`. In a `match`, use `_`
    /// instead of `Other`, because a later version may add a variant for the value.
    Other(OtherValue),
}

impl AnthropicBeta {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::ComputerUse2024_10_22 => "computer-use-2024-10-22",
            Self::ComputerUse2025_01_24 => "computer-use-2025-01-24",
            Self::Output128k2025_02_19 => "output-128k-2025-02-19",
            Self::McpClient2025_04_04 => "mcp-client-2025-04-04",
            Self::McpClient2025_11_20 => "mcp-client-2025-11-20",
            Self::DevFullThinking2025_05_14 => "dev-full-thinking-2025-05-14",
            Self::InterleavedThinking2025_05_14 => "interleaved-thinking-2025-05-14",
            Self::CodeExecution2025_05_22 => "code-execution-2025-05-22",
            Self::Context1m2025_08_07 => "context-1m-2025-08-07",
            Self::ContextManagement2025_06_27 => "context-management-2025-06-27",
            Self::ModelContextWindowExceeded2025_08_26 => {
                "model-context-window-exceeded-2025-08-26"
            }
            Self::FastMode2026_02_01 => "fast-mode-2026-02-01",
            Self::Output300k2026_03_24 => "output-300k-2026-03-24",
            Self::UserProfiles2026_03_24 => "user-profiles-2026-03-24",
            Self::UserProfiles2026_08_18 => "user-profiles-2026-08-18",
            Self::UserProfiles2026_09_04 => "user-profiles-2026-09-04",
            Self::AdvisorTool2026_03_01 => "advisor-tool-2026-03-01",
            Self::ManagedAgents2026_04_01 => "managed-agents-2026-04-01",
            Self::Dreaming2026_04_21 => "dreaming-2026-04-21",
            Self::ThinkingTokenCount2026_05_13 => "thinking-token-count-2026-05-13",
            Self::ServerSideFallback2026_06_01 => "server-side-fallback-2026-06-01",
            Self::ServerSideFallback2026_07_01 => "server-side-fallback-2026-07-01",
            Self::FallbackCredit2026_06_01 => "fallback-credit-2026-06-01",
            Self::FallbackCredit2026_07_01 => "fallback-credit-2026-07-01",
            Self::AgentMemory2026_07_22 => "agent-memory-2026-07-22",
            Self::MidConversationToolChanges2026_07_01 => {
                "mid-conversation-tool-changes-2026-07-01"
            }
            Self::Compact2026_01_12 => "compact-2026-01-12",
            Self::ComputerUse2025_11_24 => "computer-use-2025-11-24",
            Self::McpTunnels2026_06_22 => "mcp-tunnels-2026-06-22",
            Self::StructuredOutputs2025_11_13 => "structured-outputs-2025-11-13",
            Self::TaskBudgets2026_03_13 => "task-budgets-2026-03-13",
            Self::ThinkingDisplayUpdates2026_08_18 => "thinking-display-updates-2026-08-18",
            Self::MidConversationOutputConfig2026_07_01 => {
                "mid-conversation-output-config-2026-07-01"
            }
            Self::ThinkingBindingControls2026_08_01 => "thinking-binding-controls-2026-08-01",
            Self::MidConversationSystemClearAt2026_08_21 => {
                "mid-conversation-system-clear-at-2026-08-21"
            }
            Self::Compact2026_09_04 => "compact-2026-09-04",
            Self::InlineTools2026_09_15 => "inline-tools-2026-09-15",
            Self::McpClient2026_09_15 => "mcp-client-2026-09-15",
            Self::CePlugins2026_09_01 => "ce-plugins-2026-09-01",
            Self::SpendLimitReads2026_09_26 => "spend-limit-reads-2026-09-26",
            Self::TelemetryDestinations2026_08_11 => "telemetry-destinations-2026-08-11",
            Self::Webhooks2026_10_07 => "webhooks-2026-10-07",
            Self::AdminUserSignOut2026_10_08 => "admin-user-sign-out-2026-10-08",
            Self::MessageThreads2026_08_12 => "message-threads-2026-08-12",
            Self::AnalyticsUsageCost2026_08_24 => "analytics-usage-cost-2026-08-24",
            Self::ExperimentalClaudeTag2026_10_21 => "experimental-claude-tag-2026-10-21",
            Self::MessageBatches2024_09_24 => "message-batches-2024-09-24",
            Self::PromptCaching2024_07_31 => "prompt-caching-2024-07-31",
            Self::Pdfs2024_09_25 => "pdfs-2024-09-25",
            Self::TokenCounting2024_11_01 => "token-counting-2024-11-01",
            Self::TokenEfficientTools2025_02_19 => "token-efficient-tools-2025-02-19",
            Self::FilesApi2025_04_14 => "files-api-2025-04-14",
            Self::ExtendedCacheTtl2025_04_11 => "extended-cache-ttl-2025-04-11",
            Self::Skills2025_10_02 => "skills-2025-10-02",
            Self::CacheDiagnosis2026_04_07 => "cache-diagnosis-2026-04-07",
            Self::CeUserManagement2026_07_13 => "ce-user-management-2026-07-13",
            Self::AdminIpAllowlist2026_10_22 => "admin-ip-allowlist-2026-10-22",
            Self::CeClaudeCodeManagedSettings2026_10_06 => {
                "ce-claude-code-managed-settings-2026-10-06"
            }
            Self::CeConnectors2026_09_16 => "ce-connectors-2026-09-16",
            Self::CeProjectTags2026_10_09 => "ce-project-tags-2026-10-09",
            Self::Efs2026_10_01 => "efs-2026-10-01",
            Self::GoogleManagedDataControls2026_09_01 => "google-managed-data-controls-2026-09-01",
            Self::PlatformEfsAttestation2026_11_05 => "platform-efs-attestation-2026-11-05",
            Self::UserProfilesBilling2026_10_01 => "user-profiles-billing-2026-10-01",
            Self::Other(value) => value.0.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "computer-use-2024-10-22",
            "computer-use-2025-01-24",
            "output-128k-2025-02-19",
            "mcp-client-2025-04-04",
            "mcp-client-2025-11-20",
            "dev-full-thinking-2025-05-14",
            "interleaved-thinking-2025-05-14",
            "code-execution-2025-05-22",
            "context-1m-2025-08-07",
            "context-management-2025-06-27",
            "model-context-window-exceeded-2025-08-26",
            "fast-mode-2026-02-01",
            "output-300k-2026-03-24",
            "user-profiles-2026-03-24",
            "user-profiles-2026-08-18",
            "user-profiles-2026-09-04",
            "advisor-tool-2026-03-01",
            "managed-agents-2026-04-01",
            "dreaming-2026-04-21",
            "thinking-token-count-2026-05-13",
            "server-side-fallback-2026-06-01",
            "server-side-fallback-2026-07-01",
            "fallback-credit-2026-06-01",
            "fallback-credit-2026-07-01",
            "agent-memory-2026-07-22",
            "mid-conversation-tool-changes-2026-07-01",
            "compact-2026-01-12",
            "computer-use-2025-11-24",
            "mcp-tunnels-2026-06-22",
            "structured-outputs-2025-11-13",
            "task-budgets-2026-03-13",
            "thinking-display-updates-2026-08-18",
            "mid-conversation-output-config-2026-07-01",
            "thinking-binding-controls-2026-08-01",
            "mid-conversation-system-clear-at-2026-08-21",
            "compact-2026-09-04",
            "inline-tools-2026-09-15",
            "mcp-client-2026-09-15",
            "ce-plugins-2026-09-01",
            "spend-limit-reads-2026-09-26",
            "telemetry-destinations-2026-08-11",
            "webhooks-2026-10-07",
            "admin-user-sign-out-2026-10-08",
            "message-threads-2026-08-12",
            "analytics-usage-cost-2026-08-24",
            "experimental-claude-tag-2026-10-21",
            "message-batches-2024-09-24",
            "prompt-caching-2024-07-31",
            "pdfs-2024-09-25",
            "token-counting-2024-11-01",
            "token-efficient-tools-2025-02-19",
            "files-api-2025-04-14",
            "extended-cache-ttl-2025-04-11",
            "skills-2025-10-02",
            "cache-diagnosis-2026-04-07",
            "ce-user-management-2026-07-13",
            "admin-ip-allowlist-2026-10-22",
            "ce-claude-code-managed-settings-2026-10-06",
            "ce-connectors-2026-09-16",
            "ce-project-tags-2026-10-09",
            "efs-2026-10-01",
            "google-managed-data-controls-2026-09-01",
            "platform-efs-attestation-2026-11-05",
            "user-profiles-billing-2026-10-01",
        ]
    }

    #[inline]
    fn known(text: &str) -> Option<Self> {
        match text {
            "computer-use-2024-10-22" => Some(Self::ComputerUse2024_10_22),
            "computer-use-2025-01-24" => Some(Self::ComputerUse2025_01_24),
            "output-128k-2025-02-19" => Some(Self::Output128k2025_02_19),
            "mcp-client-2025-04-04" => Some(Self::McpClient2025_04_04),
            "mcp-client-2025-11-20" => Some(Self::McpClient2025_11_20),
            "dev-full-thinking-2025-05-14" => Some(Self::DevFullThinking2025_05_14),
            "interleaved-thinking-2025-05-14" => Some(Self::InterleavedThinking2025_05_14),
            "code-execution-2025-05-22" => Some(Self::CodeExecution2025_05_22),
            "context-1m-2025-08-07" => Some(Self::Context1m2025_08_07),
            "context-management-2025-06-27" => Some(Self::ContextManagement2025_06_27),
            "model-context-window-exceeded-2025-08-26" => {
                Some(Self::ModelContextWindowExceeded2025_08_26)
            }
            "fast-mode-2026-02-01" => Some(Self::FastMode2026_02_01),
            "output-300k-2026-03-24" => Some(Self::Output300k2026_03_24),
            "user-profiles-2026-03-24" => Some(Self::UserProfiles2026_03_24),
            "user-profiles-2026-08-18" => Some(Self::UserProfiles2026_08_18),
            "user-profiles-2026-09-04" => Some(Self::UserProfiles2026_09_04),
            "advisor-tool-2026-03-01" => Some(Self::AdvisorTool2026_03_01),
            "managed-agents-2026-04-01" => Some(Self::ManagedAgents2026_04_01),
            "dreaming-2026-04-21" => Some(Self::Dreaming2026_04_21),
            "thinking-token-count-2026-05-13" => Some(Self::ThinkingTokenCount2026_05_13),
            "server-side-fallback-2026-06-01" => Some(Self::ServerSideFallback2026_06_01),
            "server-side-fallback-2026-07-01" => Some(Self::ServerSideFallback2026_07_01),
            "fallback-credit-2026-06-01" => Some(Self::FallbackCredit2026_06_01),
            "fallback-credit-2026-07-01" => Some(Self::FallbackCredit2026_07_01),
            "agent-memory-2026-07-22" => Some(Self::AgentMemory2026_07_22),
            "mid-conversation-tool-changes-2026-07-01" => {
                Some(Self::MidConversationToolChanges2026_07_01)
            }
            "compact-2026-01-12" => Some(Self::Compact2026_01_12),
            "computer-use-2025-11-24" => Some(Self::ComputerUse2025_11_24),
            "mcp-tunnels-2026-06-22" => Some(Self::McpTunnels2026_06_22),
            "structured-outputs-2025-11-13" => Some(Self::StructuredOutputs2025_11_13),
            "task-budgets-2026-03-13" => Some(Self::TaskBudgets2026_03_13),
            "thinking-display-updates-2026-08-18" => Some(Self::ThinkingDisplayUpdates2026_08_18),
            "mid-conversation-output-config-2026-07-01" => {
                Some(Self::MidConversationOutputConfig2026_07_01)
            }
            "thinking-binding-controls-2026-08-01" => Some(Self::ThinkingBindingControls2026_08_01),
            "mid-conversation-system-clear-at-2026-08-21" => {
                Some(Self::MidConversationSystemClearAt2026_08_21)
            }
            "compact-2026-09-04" => Some(Self::Compact2026_09_04),
            "inline-tools-2026-09-15" => Some(Self::InlineTools2026_09_15),
            "mcp-client-2026-09-15" => Some(Self::McpClient2026_09_15),
            "ce-plugins-2026-09-01" => Some(Self::CePlugins2026_09_01),
            "spend-limit-reads-2026-09-26" => Some(Self::SpendLimitReads2026_09_26),
            "telemetry-destinations-2026-08-11" => Some(Self::TelemetryDestinations2026_08_11),
            "webhooks-2026-10-07" => Some(Self::Webhooks2026_10_07),
            "admin-user-sign-out-2026-10-08" => Some(Self::AdminUserSignOut2026_10_08),
            "message-threads-2026-08-12" => Some(Self::MessageThreads2026_08_12),
            "analytics-usage-cost-2026-08-24" => Some(Self::AnalyticsUsageCost2026_08_24),
            "experimental-claude-tag-2026-10-21" => Some(Self::ExperimentalClaudeTag2026_10_21),
            "message-batches-2024-09-24" => Some(Self::MessageBatches2024_09_24),
            "prompt-caching-2024-07-31" => Some(Self::PromptCaching2024_07_31),
            "pdfs-2024-09-25" => Some(Self::Pdfs2024_09_25),
            "token-counting-2024-11-01" => Some(Self::TokenCounting2024_11_01),
            "token-efficient-tools-2025-02-19" => Some(Self::TokenEfficientTools2025_02_19),
            "files-api-2025-04-14" => Some(Self::FilesApi2025_04_14),
            "extended-cache-ttl-2025-04-11" => Some(Self::ExtendedCacheTtl2025_04_11),
            "skills-2025-10-02" => Some(Self::Skills2025_10_02),
            "cache-diagnosis-2026-04-07" => Some(Self::CacheDiagnosis2026_04_07),
            "ce-user-management-2026-07-13" => Some(Self::CeUserManagement2026_07_13),
            "admin-ip-allowlist-2026-10-22" => Some(Self::AdminIpAllowlist2026_10_22),
            "ce-claude-code-managed-settings-2026-10-06" => {
                Some(Self::CeClaudeCodeManagedSettings2026_10_06)
            }
            "ce-connectors-2026-09-16" => Some(Self::CeConnectors2026_09_16),
            "ce-project-tags-2026-10-09" => Some(Self::CeProjectTags2026_10_09),
            "efs-2026-10-01" => Some(Self::Efs2026_10_01),
            "google-managed-data-controls-2026-09-01" => {
                Some(Self::GoogleManagedDataControls2026_09_01)
            }
            "platform-efs-attestation-2026-11-05" => Some(Self::PlatformEfsAttestation2026_11_05),
            "user-profiles-billing-2026-10-01" => Some(Self::UserProfilesBilling2026_10_01),
            _ => None,
        }
    }
}

impl From<&str> for AnthropicBeta {
    #[inline]
    fn from(text: &str) -> Self {
        Self::known(text)
            .unwrap_or_else(|| Self::Other(OtherValue(UnknownValue::new(text.to_owned()))))
    }
}

impl From<String> for AnthropicBeta {
    #[inline]
    fn from(text: String) -> Self {
        Self::known(&text).unwrap_or_else(|| Self::Other(OtherValue(UnknownValue::new(text))))
    }
}

impl From<&String> for AnthropicBeta {
    #[inline]
    fn from(text: &String) -> Self {
        text.as_str().into()
    }
}

impl From<&Self> for AnthropicBeta {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for AnthropicBeta {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for AnthropicBeta {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

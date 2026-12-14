// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

words!(
    installation_setting_list_target_type_words,
    anthropic::types::beta::organization::plugins::installation_settings::InstallationSettingListTargetType,
);
reply!(
    beta_deleted_plugin_installation_setting_reply,
    anthropic::types::beta::organization::plugins::installation_settings::BetaDeletedPluginInstallationSetting,
    r#"{"type":"plugin_installation_setting_deleted","plugin_id":"x","target":{"type":"organization"}}"#,
);
reply!(
    beta_plugin_installation_setting_reply,
    anthropic::types::beta::organization::plugins::installation_settings::BetaPluginInstallationSetting,
    r#"{"type":"plugin_installation_setting","created_at":"2026-01-01T00:00:00Z","installation_preference":"auto_install","plugin_id":"x","target":{"type":"organization"},"updated_at":"2026-01-01T00:00:00Z"}"#,
);

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

words!(
    installation_setting_list_target_type_words,
    anthropic::types::organization::plugins::installation_settings::InstallationSettingListTargetType,
);
reply!(
    deleted_plugin_installation_setting_reply,
    anthropic::types::organization::plugins::installation_settings::DeletedPluginInstallationSetting,
    r#"{"type":"plugin_installation_setting_deleted","plugin_id":"x","target":{"type":"organization"}}"#,
);
reply!(
    plugin_installation_setting_reply,
    anthropic::types::organization::plugins::installation_settings::PluginInstallationSetting,
    r#"{"type":"plugin_installation_setting","created_at":"2026-01-01T00:00:00Z","installation_preference":"auto_install","plugin_id":"x","target":{"type":"organization"},"updated_at":"2026-01-01T00:00:00Z"}"#,
);

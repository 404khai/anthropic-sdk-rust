// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Chat activity recorded while members had Chat and Cowork unified turned on.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsChatCoworkUnifiedChatMetrics {
    /// Same measure as `chat_metrics.connectors_used_count`, for activity recorded while members had
    /// Chat and Cowork unified turned on.
    pub connectors_used_count: i64,
    /// Same measure as `chat_metrics.distinct_artifacts_created_count`, for activity recorded while
    /// members had Chat and Cowork unified turned on. Exact in date-range mode: a creation belongs to
    /// exactly one day, so the per-day counts never overlap and their sum over the window is the exact
    /// count of distinct creations in it.
    pub distinct_artifacts_created_count: i64,
    /// Same measure as `chat_metrics.distinct_connectors_used_count`, for activity recorded while members
    /// had Chat and Cowork unified turned on. Approximate (typical error \<2%) in date-range mode. Null
    /// on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_connectors_used_count: Option<i64>,
    /// Number of distinct chat conversations the user participated in while they had Chat and Cowork
    /// unified turned on. A chat can be left out on a day when all its messages count in `sessions.message_count`.
    /// Approximate (typical error \<2%) in date-range mode. Null on aggregated rows where a distinct
    /// count cannot be computed.
    #[wire(required)]
    pub distinct_conversation_count: Option<i64>,
    /// Number of distinct files linked to the user while they had Chat and Cowork unified turned on,
    /// such as files they upload and images Claude's tools return while it works. Unlike `chat_metrics.distinct_files_uploaded_count`,
    /// it often includes files Claude delivers to them in Chat. Long text pasted into Chat usually counts
    /// as one file. Approximate (typical error \<2%) in date-range mode. Null on aggregated rows where
    /// a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_files_uploaded_count: Option<i64>,
    /// Same measure as `chat_metrics.distinct_projects_created_count`, for activity recorded while members
    /// had Chat and Cowork unified turned on. Exact in date-range mode: a creation belongs to exactly
    /// one day, so the per-day counts never overlap and their sum over the window is the exact count
    /// of distinct creations in it.
    pub distinct_projects_created_count: i64,
    /// Same measure as `chat_metrics.distinct_projects_used_count`, for activity recorded while members
    /// had Chat and Cowork unified turned on. Approximate (typical error \<2%) in date-range mode. Null
    /// on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_projects_used_count: Option<i64>,
    /// Always null: shared-artifact views are not currently measured.
    #[wire(required)]
    pub distinct_shared_artifacts_viewed_count: Option<i64>,
    /// Same measure as `chat_metrics.distinct_skills_used_count`, for activity recorded while members
    /// had Chat and Cowork unified turned on. Approximate (typical error \<2%) in date-range mode. Null
    /// on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_skills_used_count: Option<i64>,
    /// Number of chat messages sent while members had Chat and Cowork unified turned on. A chat can start
    /// counting as a Cowork session, for example when Claude runs code or edits a file in it. Later
    /// messages in that chat can then count in `sessions.message_count` instead of here. So don't compare
    /// this count directly with `chat_metrics.message_count`.
    pub message_count: i64,
    /// Same measure as `chat_metrics.shared_conversations_viewed_count`, for activity recorded while
    /// members had Chat and Cowork unified turned on.
    pub shared_conversations_viewed_count: i64,
    /// Number of chat messages that used extended thinking while members had Chat and Cowork unified
    /// turned on. It leaves out messages that count in `sessions.message_count`, and `sessions` has
    /// no thinking count.
    pub thinking_message_count: i64,
    pub(crate) rest: Rest,
}

/// Activity in Chat and Cowork unified for one user on one day: `chat` holds chat activity and `sessions`
/// holds Cowork session activity.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsChatCoworkUnifiedMetrics {
    /// Chat activity recorded while members had Chat and Cowork unified turned on.
    #[wire(lazy)]
    pub chat: BetaAnalyticsChatCoworkUnifiedChatMetrics,
    /// Cowork session activity recorded while members had Chat and Cowork unified turned on.
    #[wire(lazy)]
    pub sessions: BetaAnalyticsChatCoworkUnifiedSessionsMetrics,
    pub(crate) rest: Rest,
}

/// Cowork session activity recorded while members had Chat and Cowork unified turned on.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsChatCoworkUnifiedSessionsMetrics {
    /// Same measure as `cowork_metrics.action_count`, for activity recorded while members had Chat and
    /// Cowork unified turned on.
    pub action_count: i64,
    /// Same measure as `cowork_metrics.artifacts_created_count`, for activity recorded while members
    /// had Chat and Cowork unified turned on. Exact in date-range mode: a creation belongs to exactly
    /// one day, so the per-day counts never overlap and their sum over the window is the exact count
    /// of distinct creations in it.
    pub artifacts_created_count: i64,
    /// Same measure as `cowork_metrics.connectors_used_count`, for activity recorded while members had
    /// Chat and Cowork unified turned on.
    pub connectors_used_count: i64,
    /// Same measure as `cowork_metrics.dispatch_turn_count`, for activity recorded while members had
    /// Chat and Cowork unified turned on.
    pub dispatch_turn_count: i64,
    /// Same measure as `cowork_metrics.distinct_connectors_used_count`, for activity recorded while
    /// members had Chat and Cowork unified turned on. Approximate (typical error \<2%) in date-range
    /// mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_connectors_used_count: Option<i64>,
    /// Same measure as `cowork_metrics.distinct_plugins_used_count`, for activity recorded while members
    /// had Chat and Cowork unified turned on. Approximate (typical error \<2%) in date-range mode. Null
    /// on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_plugins_used_count: Option<i64>,
    /// Same measure as `cowork_metrics.distinct_session_count`, for activity recorded while members had
    /// Chat and Cowork unified turned on. Approximate (typical error \<2%) in date-range mode. Null
    /// on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_session_count: Option<i64>,
    /// Same measure as `cowork_metrics.distinct_skills_used_count`, for activity recorded while members
    /// had Chat and Cowork unified turned on. Approximate (typical error \<2%) in date-range mode. Null
    /// on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_skills_used_count: Option<i64>,
    /// Same measure as `cowork_metrics.edit_tool_count`, for activity recorded while members had Chat
    /// and Cowork unified turned on.
    #[wire(required)]
    pub edit_tool_count: Option<i64>,
    /// Same measure as `cowork_metrics.file_edit_count`, for activity recorded while members had Chat
    /// and Cowork unified turned on.
    #[wire(required)]
    pub file_edit_count: Option<i64>,
    /// Same measure as `cowork_metrics.message_count`, for activity recorded while members had Chat and
    /// Cowork unified turned on.
    pub message_count: i64,
    /// Same measure as `cowork_metrics.multi_edit_tool_count`, for activity recorded while members had
    /// Chat and Cowork unified turned on. Claude no longer has a multi-edit tool, so expect 0 when not
    /// null; each edit is now a separate Edit tool call, counted in `edit_tool_count` and `file_edit_count`.
    #[wire(required)]
    pub multi_edit_tool_count: Option<i64>,
    /// Same measure as `cowork_metrics.notebook_edit_tool_count`, for activity recorded while members
    /// had Chat and Cowork unified turned on.
    #[wire(required)]
    pub notebook_edit_tool_count: Option<i64>,
    /// Same measure as `cowork_metrics.plugins_used_count`, for activity recorded while members had
    /// Chat and Cowork unified turned on.
    #[wire(required)]
    pub plugins_used_count: Option<i64>,
    /// Same measure as `cowork_metrics.sessions_with_file_edits_count`, for activity recorded while
    /// members had Chat and Cowork unified turned on. Approximate (typical error \<2%) in date-range
    /// mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub sessions_with_file_edits_count: Option<i64>,
    /// Same measure as `cowork_metrics.skills_used_count`, for activity recorded while members had Chat
    /// and Cowork unified turned on.
    pub skills_used_count: i64,
    /// Same measure as `cowork_metrics.write_tool_count`, for activity recorded while members had Chat
    /// and Cowork unified turned on.
    #[wire(required)]
    pub write_tool_count: Option<i64>,
    pub(crate) rest: Rest,
}

/// Claude.ai activity metrics for a single user on a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsChatMetrics {
    /// Number of MCP connector invocations.
    pub connectors_used_count: i64,
    /// Number of distinct artifacts created. Exact in date-range mode: a creation belongs to exactly
    /// one day, so the per-day counts never overlap and their sum over the window is the exact count
    /// of distinct creations in it.
    pub distinct_artifacts_created_count: i64,
    /// Distinct claude.ai connectors this user used. Excludes calls whose connector could not be identified
    /// and all calls from organizations with zero data retention. Approximate (typical error \<2%) in
    /// date-range mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_connectors_used_count: Option<i64>,
    /// Number of distinct conversations the user participated in. Approximate (typical error \<2%) in
    /// date-range mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_conversation_count: Option<i64>,
    /// Number of distinct files linked to the user. This includes files they upload and images Claude's
    /// tools return while it works, but usually not files Claude delivers to them in Chat. An image or
    /// PDF uploaded to a chat while code execution and file creation is on often counts as two files.
    /// Long text pasted into Chat usually counts as one file. Approximate (typical error \<2%) in date-range
    /// mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_files_uploaded_count: Option<i64>,
    /// Number of distinct projects created. Exact in date-range mode: a creation belongs to exactly
    /// one day, so the per-day counts never overlap and their sum over the window is the exact count
    /// of distinct creations in it.
    pub distinct_projects_created_count: i64,
    /// Number of distinct projects used. Approximate (typical error \<2%) in date-range mode. Null on
    /// aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_projects_used_count: Option<i64>,
    /// Number of distinct shared artifacts the user viewed. Approximate (typical error \<2%) in date-range
    /// mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_shared_artifacts_viewed_count: Option<i64>,
    /// Number of distinct skills used. Approximate (typical error \<2%) in date-range mode. Null on
    /// aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_skills_used_count: Option<i64>,
    /// Number of messages sent
    pub message_count: i64,
    /// Number of times the user opened a shared conversation in a project
    pub shared_conversations_viewed_count: i64,
    /// Number of messages that used extended thinking
    pub thinking_message_count: i64,
    pub(crate) rest: Rest,
}

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The caller's browser state after a browser toolset member call — the full inventory of open tabs,
/// which tab is active, and any side effects (tabs opened, download state changes) the call produced.
///
/// At most one per `tool_result`, only on a non-error result answering a browser toolset member `tool_use`.
/// The server renders the model-visible text from it; the model never sees the raw fields.
///
/// On the wire: a JSON object with `"type": "browser_state"`.
#[derive(Clone, Object)]
#[wire(request, tag = "browser_state")]
#[non_exhaustive]
pub struct BetaBrowserStateBlockParam {
    /// All tabs open in the browser after this call — the full inventory, not a delta. May be empty.
    /// Whenever non-empty, exactly one entry carries `active: true`.
    pub tabs: Vec<BetaBrowserStateTabEntry>,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<BetaCacheControl>,
    /// Tabs opened and download state changes during this call. "Nothing to report" is expressed by omitting
    /// the field, never by an empty list.
    pub state_changes: Nullable<Vec<BetaBrowserStateChange>>,
    pub(crate) rest: Rest,
}

impl BetaBrowserStateBlockParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(tabs: impl IntoIterator<Item = BetaBrowserStateTabEntry>) -> Self {
        Self {
            tabs: tabs.into_iter().collect(),
            cache_control: Nullable::Unset,
            state_changes: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Appends to [`tabs`](field@Self::tabs).
    #[must_use]
    pub fn add_tab(mut self, value: impl Into<BetaBrowserStateTabEntry>) -> Self {
        self.tabs.push(value.into());
        self
    }

    /// Appends to [`state_changes`](field@Self::state_changes).
    #[must_use]
    pub fn add_state_change(mut self, value: impl Into<BetaBrowserStateChange>) -> Self {
        self.state_changes
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }

    /// Tabs opened and download state changes during this call. "Nothing to report" is expressed by omitting
    /// the field, never by an empty list.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn state_changes(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaBrowserStateChange>>,
    ) -> Self {
        self.state_changes = value.into();
        self
    }
}

/// The element type of the [`BetaBrowserStateBlockParam::state_changes`] field.
///
/// [`BetaBrowserStateBlockParam::state_changes`]: field@crate::types::beta::messages::BetaBrowserStateBlockParam::state_changes
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaBrowserStateChange {
    /// A tab this call's execution opened that remains open at its end — the creation delta of the `tabs`
    /// inventory, not an event log.
    ///
    /// `"type": "tab_opened"`
    #[wire("tab_opened")]
    TabOpened(BetaBrowserStateChangeTabOpened),
    /// A file download that started during this call.
    ///
    /// `"type": "download_started"`
    #[wire("download_started")]
    DownloadStarted(BetaBrowserStateChangeDownloadStarted),
    /// A file download that finished during this call, reported with the same `download_id` as its `download_started`
    /// — or without a prior `download_started`, when the download finished during the call that started
    /// it (at most one state change per `download_id` per result).
    ///
    /// `"type": "download_completed"`
    #[wire("download_completed")]
    DownloadCompleted(BetaBrowserStateChangeDownloadCompleted),
    /// A file download that failed — or was cancelled — during this call.
    ///
    /// `"type": "download_failed"`
    #[wire("download_failed")]
    DownloadFailed(BetaBrowserStateChangeDownloadFailed),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaBrowserStateChange {
    /// Creates a value whose `type` field is `tab_opened`.
    ///
    /// A tab this call's execution opened that remains open at its end — the creation delta of the `tabs`
    /// inventory, not an event log.
    #[must_use]
    pub fn tab_opened(tab_id: impl Into<String>) -> Self {
        Self::TabOpened(BetaBrowserStateChangeTabOpened::new(tab_id))
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::TabOpened(_) => "tab_opened",
            Self::DownloadStarted(_) => "download_started",
            Self::DownloadCompleted(_) => "download_completed",
            Self::DownloadFailed(_) => "download_failed",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `download_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn download_id(&self) -> Option<&str> {
        match self {
            Self::DownloadStarted(value) => Some(value.download_id.as_str()),
            Self::DownloadCompleted(value) => Some(value.download_id.as_str()),
            Self::DownloadFailed(value) => Some(value.download_id.as_str()),
            Self::Unknown(value) => value.as_json()["download_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `url` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn url(&self) -> Option<&str> {
        match self {
            Self::DownloadStarted(value) => Some(value.url.as_str()),
            Self::DownloadCompleted(value) => Some(value.url.as_str()),
            Self::DownloadFailed(value) => Some(value.url.as_str()),
            Self::Unknown(value) => value.as_json()["url"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaBrowserStateChangeTabOpened> for BetaBrowserStateChange {
    #[inline]
    fn from(value: BetaBrowserStateChangeTabOpened) -> Self {
        Self::TabOpened(value)
    }
}

impl From<BetaBrowserStateChangeDownloadStarted> for BetaBrowserStateChange {
    #[inline]
    fn from(value: BetaBrowserStateChangeDownloadStarted) -> Self {
        Self::DownloadStarted(value)
    }
}

impl From<BetaBrowserStateChangeDownloadCompleted> for BetaBrowserStateChange {
    #[inline]
    fn from(value: BetaBrowserStateChangeDownloadCompleted) -> Self {
        Self::DownloadCompleted(value)
    }
}

impl From<BetaBrowserStateChangeDownloadFailed> for BetaBrowserStateChange {
    #[inline]
    fn from(value: BetaBrowserStateChangeDownloadFailed) -> Self {
        Self::DownloadFailed(value)
    }
}

impl TryFrom<serde_json::Value> for BetaBrowserStateChange {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: serde_json::Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

/// A file download that finished during this call, reported with the same `download_id` as its `download_started`
/// — or without a prior `download_started`, when the download finished during the call that started it
/// (at most one state change per `download_id` per result).
///
/// On the wire: a JSON object with `"type": "download_completed"`.
#[derive(Clone, Object)]
#[wire(request, tag = "download_completed")]
#[non_exhaustive]
pub struct BetaBrowserStateChangeDownloadCompleted {
    /// The caller-assigned identifier for this download, stable across the state changes reporting it.
    pub download_id: String,
    /// The final post-redirect URL the download was served from.
    pub url: String,
    /// Where the executor saved the file, on the executor's filesystem. Only included when another tool
    /// in the same environment can read the file at that path.
    pub path: Nullable<String>,
    /// The completed download's size.
    pub size_bytes: Nullable<i64>,
    pub(crate) rest: Rest,
}

impl BetaBrowserStateChangeDownloadCompleted {
    /// Where the executor saved the file, on the executor's filesystem. Only included when another tool
    /// in the same environment can read the file at that path.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn path(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.path = value.into();
        self
    }

    /// The completed download's size.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn size_bytes(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.size_bytes = value.into();
        self
    }
}

/// A builder for [`BetaBrowserStateChangeDownloadCompleted`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `download_id`
/// - `url`
#[must_use]
pub struct BetaBrowserStateChangeDownloadCompletedBuilder<_S>(
    BetaBrowserStateChangeDownloadCompleted,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum download_id {}

    #[derive(Debug)]
    pub enum url {}

    impl BetaBrowserStateChangeDownloadCompleted {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaBrowserStateChangeDownloadCompletedBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BetaBrowserStateChangeDownloadCompletedBuilder<(Unset<download_id>, Unset<url>)>
        {
            let blank = Self {
                download_id: Wire::empty(),
                url: Wire::empty(),
                path: Wire::empty(),
                size_bytes: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaBrowserStateChangeDownloadCompletedBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaBrowserStateChangeDownloadCompletedBuilder<(_S1, _S2)> {
    /// The caller-assigned identifier for this download, stable across the state changes reporting it.
    #[inline]
    pub fn download_id(
        mut self,
        value: impl Into<String>,
    ) -> BetaBrowserStateChangeDownloadCompletedBuilder<(Set, _S2)> {
        self.0.download_id = value.into();
        BetaBrowserStateChangeDownloadCompletedBuilder(self.0, PhantomData)
    }

    /// The final post-redirect URL the download was served from.
    #[inline]
    pub fn url(
        mut self,
        value: impl Into<String>,
    ) -> BetaBrowserStateChangeDownloadCompletedBuilder<(_S1, Set)> {
        self.0.url = value.into();
        BetaBrowserStateChangeDownloadCompletedBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaBrowserStateChangeDownloadCompleted
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaBrowserStateChangeDownloadCompletedBuilder<_S> {
    /// Where the executor saved the file, on the executor's filesystem. Only included when another tool
    /// in the same environment can read the file at that path.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn path(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.path(value);
        self
    }

    /// The completed download's size.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn size_bytes(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.0 = self.0.size_bytes(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaBrowserStateChangeDownloadCompleted::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaBrowserStateChangeDownloadCompletedBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaBrowserStateChangeDownloadCompletedBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaBrowserStateChangeDownloadCompletedBuilder")
            .field(&self.0)
            .finish()
    }
}

/// A file download that failed — or was cancelled — during this call.
///
/// On the wire: a JSON object with `"type": "download_failed"`.
#[derive(Clone, Object)]
#[wire(request, tag = "download_failed")]
#[non_exhaustive]
pub struct BetaBrowserStateChangeDownloadFailed {
    /// The caller-assigned identifier for this download, stable across the state changes reporting it.
    pub download_id: String,
    /// The final post-redirect URL the download was served from.
    pub url: String,
    /// The failure or cancellation detail, when known.
    pub error: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaBrowserStateChangeDownloadFailed {
    /// The failure or cancellation detail, when known.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn error(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.error = value.into();
        self
    }
}

/// A builder for [`BetaBrowserStateChangeDownloadFailed`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `download_id`
/// - `url`
#[must_use]
pub struct BetaBrowserStateChangeDownloadFailedBuilder<_S>(
    BetaBrowserStateChangeDownloadFailed,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum download_id {}

    #[derive(Debug)]
    pub enum url {}

    impl BetaBrowserStateChangeDownloadFailed {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaBrowserStateChangeDownloadFailedBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BetaBrowserStateChangeDownloadFailedBuilder<(Unset<download_id>, Unset<url>)> {
            let blank = Self {
                download_id: Wire::empty(),
                url: Wire::empty(),
                error: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaBrowserStateChangeDownloadFailedBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaBrowserStateChangeDownloadFailedBuilder<(_S1, _S2)> {
    /// The caller-assigned identifier for this download, stable across the state changes reporting it.
    #[inline]
    pub fn download_id(
        mut self,
        value: impl Into<String>,
    ) -> BetaBrowserStateChangeDownloadFailedBuilder<(Set, _S2)> {
        self.0.download_id = value.into();
        BetaBrowserStateChangeDownloadFailedBuilder(self.0, PhantomData)
    }

    /// The final post-redirect URL the download was served from.
    #[inline]
    pub fn url(
        mut self,
        value: impl Into<String>,
    ) -> BetaBrowserStateChangeDownloadFailedBuilder<(_S1, Set)> {
        self.0.url = value.into();
        BetaBrowserStateChangeDownloadFailedBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaBrowserStateChangeDownloadFailed
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaBrowserStateChangeDownloadFailedBuilder<_S> {
    /// The failure or cancellation detail, when known.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn error(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.error(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaBrowserStateChangeDownloadFailed::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaBrowserStateChangeDownloadFailedBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaBrowserStateChangeDownloadFailedBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaBrowserStateChangeDownloadFailedBuilder")
            .field(&self.0)
            .finish()
    }
}

/// A file download that started during this call.
///
/// On the wire: a JSON object with `"type": "download_started"`.
#[derive(Clone, Object)]
#[wire(request, tag = "download_started")]
#[non_exhaustive]
pub struct BetaBrowserStateChangeDownloadStarted {
    /// The caller-assigned identifier for this download, stable across the state changes reporting it.
    pub download_id: String,
    /// The final post-redirect URL the download was served from.
    pub url: String,
    pub(crate) rest: Rest,
}

/// A builder for [`BetaBrowserStateChangeDownloadStarted`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `download_id`
/// - `url`
#[must_use]
pub struct BetaBrowserStateChangeDownloadStartedBuilder<_S>(
    BetaBrowserStateChangeDownloadStarted,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum download_id {}

    #[derive(Debug)]
    pub enum url {}

    impl BetaBrowserStateChangeDownloadStarted {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaBrowserStateChangeDownloadStartedBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BetaBrowserStateChangeDownloadStartedBuilder<(Unset<download_id>, Unset<url>)> {
            let blank = Self {
                download_id: Wire::empty(),
                url: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaBrowserStateChangeDownloadStartedBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaBrowserStateChangeDownloadStartedBuilder<(_S1, _S2)> {
    /// The caller-assigned identifier for this download, stable across the state changes reporting it.
    #[inline]
    pub fn download_id(
        mut self,
        value: impl Into<String>,
    ) -> BetaBrowserStateChangeDownloadStartedBuilder<(Set, _S2)> {
        self.0.download_id = value.into();
        BetaBrowserStateChangeDownloadStartedBuilder(self.0, PhantomData)
    }

    /// The final post-redirect URL the download was served from.
    #[inline]
    pub fn url(
        mut self,
        value: impl Into<String>,
    ) -> BetaBrowserStateChangeDownloadStartedBuilder<(_S1, Set)> {
        self.0.url = value.into();
        BetaBrowserStateChangeDownloadStartedBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaBrowserStateChangeDownloadStarted
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaBrowserStateChangeDownloadStartedBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaBrowserStateChangeDownloadStarted::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaBrowserStateChangeDownloadStartedBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaBrowserStateChangeDownloadStartedBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaBrowserStateChangeDownloadStartedBuilder")
            .field(&self.0)
            .finish()
    }
}

/// A tab this call's execution opened that remains open at its end — the creation delta of the `tabs`
/// inventory, not an event log.
///
/// Carries only the `tab_id`; the tab's `title` and `url` live on its `tabs` entry, which must include
/// the same `tab_id`. A tab opened during a failed call gets no deferred `tab_opened`; it simply appears
/// in the next result's `tabs` inventory.
///
/// On the wire: a JSON object with `"type": "tab_opened"`.
#[derive(Clone, Object)]
#[wire(request, tag = "tab_opened")]
#[non_exhaustive]
pub struct BetaBrowserStateChangeTabOpened {
    /// The `tab_id` of the opened tab, present in `tabs`.
    pub tab_id: String,
    pub(crate) rest: Rest,
}

impl BetaBrowserStateChangeTabOpened {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(tab_id: impl Into<String>) -> Self {
        Self {
            tab_id: tab_id.into(),
            rest: Rest::NONE,
        }
    }
}

/// One open browser tab reported in a `browser_state` block's `tabs` inventory.
///
/// `tab_id` is the caller-assigned identifier for the tab; `title` and `url` describe the page the tab
/// is currently showing and may be empty strings (a blank tab legitimately has both empty). `active`
/// marks the tab that is active after this call; whenever `tabs` is non-empty, exactly one entry is marked.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaBrowserStateTabEntry {
    /// The caller-assigned identifier for this tab, unique within the inventory.
    pub tab_id: String,
    /// The title of the page the tab is showing. May be empty.
    pub title: String,
    /// The URL of the page the tab is showing. May be empty.
    pub url: String,
    /// Whether this tab is the active tab after this call. Whenever `tabs` is non-empty, exactly one
    /// entry is marked `active: true`.
    pub active: Option<bool>,
    pub(crate) rest: Rest,
}

impl BetaBrowserStateTabEntry {
    /// Whether this tab is the active tab after this call. Whenever `tabs` is non-empty, exactly one
    /// entry is marked `active: true`.
    #[must_use]
    pub fn active(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.active = value.into_option();
        self
    }
}

/// A builder for [`BetaBrowserStateTabEntry`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `tab_id`
/// - `title`
/// - `url`
#[must_use]
pub struct BetaBrowserStateTabEntryBuilder<_S>(BetaBrowserStateTabEntry, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum tab_id {}

    #[derive(Debug)]
    pub enum title {}

    #[derive(Debug)]
    pub enum url {}

    impl BetaBrowserStateTabEntry {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaBrowserStateTabEntryBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BetaBrowserStateTabEntryBuilder<(Unset<tab_id>, Unset<title>, Unset<url>)> {
            let blank = Self {
                tab_id: Wire::empty(),
                title: Wire::empty(),
                url: Wire::empty(),
                active: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaBrowserStateTabEntryBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3> BetaBrowserStateTabEntryBuilder<(_S1, _S2, _S3)> {
    /// The caller-assigned identifier for this tab, unique within the inventory.
    #[inline]
    pub fn tab_id(
        mut self,
        value: impl Into<String>,
    ) -> BetaBrowserStateTabEntryBuilder<(Set, _S2, _S3)> {
        self.0.tab_id = value.into();
        BetaBrowserStateTabEntryBuilder(self.0, PhantomData)
    }

    /// The title of the page the tab is showing. May be empty.
    #[inline]
    pub fn title(
        mut self,
        value: impl Into<String>,
    ) -> BetaBrowserStateTabEntryBuilder<(_S1, Set, _S3)> {
        self.0.title = value.into();
        BetaBrowserStateTabEntryBuilder(self.0, PhantomData)
    }

    /// The URL of the page the tab is showing. May be empty.
    #[inline]
    pub fn url(
        mut self,
        value: impl Into<String>,
    ) -> BetaBrowserStateTabEntryBuilder<(_S1, _S2, Set)> {
        self.0.url = value.into();
        BetaBrowserStateTabEntryBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaBrowserStateTabEntry
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
    {
        self.0
    }
}

impl<_S> BetaBrowserStateTabEntryBuilder<_S> {
    /// Whether this tab is the active tab after this call. Whenever `tabs` is non-empty, exactly one
    /// entry is marked `active: true`.
    #[inline]
    pub fn active(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.0 = self.0.active(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaBrowserStateTabEntry::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaBrowserStateTabEntryBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaBrowserStateTabEntryBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaBrowserStateTabEntryBuilder")
            .field(&self.0)
            .finish()
    }
}

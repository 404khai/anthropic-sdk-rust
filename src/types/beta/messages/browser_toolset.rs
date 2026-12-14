// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Per-member configuration for `browser_toolset_20260801`: one optional field per member tool, keyed
/// by the member name — the same name the member's `tool_use` blocks carry. Every member is an accepted
/// key, and a member's defaults apply wherever its key is absent. Unknown keys are rejected: the field
/// set is this toolset version's complete member set.
#[derive(Clone, Default, Object)]
#[wire(both)]
#[non_exhaustive]
pub struct BetaBrowserToolsetConfigs {
    /// `close_tab`'s config overrides.
    #[wire(lazy)]
    pub close_tab: Nullable<BetaBrowserCloseTabConfig>,
    /// `double_click`'s config overrides.
    #[wire(lazy)]
    pub double_click: Nullable<BetaBrowserDoubleClickConfig>,
    /// `file_upload`'s config overrides.
    #[wire(lazy)]
    pub file_upload: Nullable<BetaBrowserFileUploadConfig>,
    /// `find`'s config overrides.
    #[wire(lazy)]
    pub find: Nullable<BetaBrowserFindConfig>,
    /// `form_input`'s config overrides.
    #[wire(lazy)]
    pub form_input: Nullable<BetaBrowserFormInputConfig>,
    /// `get_page_text`'s config overrides.
    #[wire(lazy)]
    pub get_page_text: Nullable<BetaBrowserGetPageTextConfig>,
    /// `hold_key`'s config overrides.
    #[wire(lazy)]
    pub hold_key: Nullable<BetaBrowserHoldKeyConfig>,
    /// `hover`'s config overrides.
    #[wire(lazy)]
    pub hover: Nullable<BetaBrowserHoverConfig>,
    /// `javascript_exec`'s config overrides.
    #[wire(lazy)]
    pub javascript_exec: Nullable<BetaBrowserJavaScriptExecConfig>,
    /// `key`'s config overrides.
    #[wire(lazy)]
    pub key: Nullable<BetaBrowserKeyConfig>,
    /// `left_click`'s config overrides.
    #[wire(lazy)]
    pub left_click: Nullable<BetaBrowserLeftClickConfig>,
    /// `left_click_drag`'s config overrides.
    #[wire(lazy)]
    pub left_click_drag: Nullable<BetaBrowserLeftClickDragConfig>,
    /// `left_mouse_down`'s config overrides.
    #[wire(lazy)]
    pub left_mouse_down: Nullable<BetaBrowserLeftMouseDownConfig>,
    /// `left_mouse_up`'s config overrides.
    #[wire(lazy)]
    pub left_mouse_up: Nullable<BetaBrowserLeftMouseUpConfig>,
    /// `list_tabs`'s config overrides.
    #[wire(lazy)]
    pub list_tabs: Nullable<BetaBrowserListTabsConfig>,
    /// `middle_click`'s config overrides.
    #[wire(lazy)]
    pub middle_click: Nullable<BetaBrowserMiddleClickConfig>,
    /// `mouse_move`'s config overrides.
    #[wire(lazy)]
    pub mouse_move: Nullable<BetaBrowserMouseMoveConfig>,
    /// `navigate`'s config overrides.
    #[wire(lazy)]
    pub navigate: Nullable<BetaBrowserNavigateConfig>,
    /// `new_tab`'s config overrides.
    #[wire(lazy)]
    pub new_tab: Nullable<BetaBrowserNewTabConfig>,
    /// `read_console`'s config overrides.
    #[wire(lazy)]
    pub read_console: Nullable<BetaBrowserReadConsoleConfig>,
    /// `read_network`'s config overrides.
    #[wire(lazy)]
    pub read_network: Nullable<BetaBrowserReadNetworkConfig>,
    /// `read_page`'s config overrides.
    #[wire(lazy)]
    pub read_page: Nullable<BetaBrowserReadPageConfig>,
    /// `right_click`'s config overrides.
    #[wire(lazy)]
    pub right_click: Nullable<BetaBrowserRightClickConfig>,
    /// `screenshot`'s config overrides.
    #[wire(lazy)]
    pub screenshot: Nullable<BetaBrowserScreenshotConfig>,
    /// `scroll`'s config overrides.
    #[wire(lazy)]
    pub scroll: Nullable<BetaBrowserScrollConfig>,
    /// `scroll_to`'s config overrides.
    #[wire(lazy)]
    pub scroll_to: Nullable<BetaBrowserScrollToConfig>,
    /// `switch_tab`'s config overrides.
    #[wire(lazy)]
    pub switch_tab: Nullable<BetaBrowserSwitchTabConfig>,
    /// `triple_click`'s config overrides.
    #[wire(lazy)]
    pub triple_click: Nullable<BetaBrowserTripleClickConfig>,
    /// `type`'s config overrides.
    #[wire(rename = "type", lazy)]
    pub type_tool: Nullable<BetaBrowserTypeConfig>,
    /// `wait`'s config overrides.
    #[wire(lazy)]
    pub wait: Nullable<BetaBrowserWaitConfig>,
    /// `zoom`'s config overrides.
    #[wire(lazy)]
    pub zoom: Nullable<BetaBrowserZoomConfig>,
    pub(crate) rest: Rest,
}

impl BetaBrowserToolsetConfigs {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// `close_tab`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn close_tab(mut self, value: impl crate::IntoNullable<BetaBrowserCloseTabConfig>) -> Self {
        self.close_tab = value.into();
        self
    }

    /// `double_click`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn double_click(
        mut self,
        value: impl crate::IntoNullable<BetaBrowserDoubleClickConfig>,
    ) -> Self {
        self.double_click = value.into();
        self
    }

    /// `file_upload`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn file_upload(
        mut self,
        value: impl crate::IntoNullable<BetaBrowserFileUploadConfig>,
    ) -> Self {
        self.file_upload = value.into();
        self
    }

    /// `find`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn find(mut self, value: impl crate::IntoNullable<BetaBrowserFindConfig>) -> Self {
        self.find = value.into();
        self
    }

    /// `form_input`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn form_input(
        mut self,
        value: impl crate::IntoNullable<BetaBrowserFormInputConfig>,
    ) -> Self {
        self.form_input = value.into();
        self
    }

    /// `get_page_text`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn get_page_text(
        mut self,
        value: impl crate::IntoNullable<BetaBrowserGetPageTextConfig>,
    ) -> Self {
        self.get_page_text = value.into();
        self
    }

    /// `hold_key`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn hold_key(mut self, value: impl crate::IntoNullable<BetaBrowserHoldKeyConfig>) -> Self {
        self.hold_key = value.into();
        self
    }

    /// `hover`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn hover(mut self, value: impl crate::IntoNullable<BetaBrowserHoverConfig>) -> Self {
        self.hover = value.into();
        self
    }

    /// `javascript_exec`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn javascript_exec(
        mut self,
        value: impl crate::IntoNullable<BetaBrowserJavaScriptExecConfig>,
    ) -> Self {
        self.javascript_exec = value.into();
        self
    }

    /// `key`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn key(mut self, value: impl crate::IntoNullable<BetaBrowserKeyConfig>) -> Self {
        self.key = value.into();
        self
    }

    /// `left_click`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn left_click(
        mut self,
        value: impl crate::IntoNullable<BetaBrowserLeftClickConfig>,
    ) -> Self {
        self.left_click = value.into();
        self
    }

    /// `left_click_drag`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn left_click_drag(
        mut self,
        value: impl crate::IntoNullable<BetaBrowserLeftClickDragConfig>,
    ) -> Self {
        self.left_click_drag = value.into();
        self
    }

    /// `left_mouse_down`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn left_mouse_down(
        mut self,
        value: impl crate::IntoNullable<BetaBrowserLeftMouseDownConfig>,
    ) -> Self {
        self.left_mouse_down = value.into();
        self
    }

    /// `left_mouse_up`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn left_mouse_up(
        mut self,
        value: impl crate::IntoNullable<BetaBrowserLeftMouseUpConfig>,
    ) -> Self {
        self.left_mouse_up = value.into();
        self
    }

    /// `list_tabs`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn list_tabs(mut self, value: impl crate::IntoNullable<BetaBrowserListTabsConfig>) -> Self {
        self.list_tabs = value.into();
        self
    }

    /// `middle_click`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn middle_click(
        mut self,
        value: impl crate::IntoNullable<BetaBrowserMiddleClickConfig>,
    ) -> Self {
        self.middle_click = value.into();
        self
    }

    /// `mouse_move`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn mouse_move(
        mut self,
        value: impl crate::IntoNullable<BetaBrowserMouseMoveConfig>,
    ) -> Self {
        self.mouse_move = value.into();
        self
    }

    /// `navigate`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn navigate(mut self, value: impl crate::IntoNullable<BetaBrowserNavigateConfig>) -> Self {
        self.navigate = value.into();
        self
    }

    /// `new_tab`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn new_tab(mut self, value: impl crate::IntoNullable<BetaBrowserNewTabConfig>) -> Self {
        self.new_tab = value.into();
        self
    }

    /// `read_console`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn read_console(
        mut self,
        value: impl crate::IntoNullable<BetaBrowserReadConsoleConfig>,
    ) -> Self {
        self.read_console = value.into();
        self
    }

    /// `read_network`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn read_network(
        mut self,
        value: impl crate::IntoNullable<BetaBrowserReadNetworkConfig>,
    ) -> Self {
        self.read_network = value.into();
        self
    }

    /// `read_page`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn read_page(mut self, value: impl crate::IntoNullable<BetaBrowserReadPageConfig>) -> Self {
        self.read_page = value.into();
        self
    }

    /// `right_click`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn right_click(
        mut self,
        value: impl crate::IntoNullable<BetaBrowserRightClickConfig>,
    ) -> Self {
        self.right_click = value.into();
        self
    }

    /// `screenshot`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn screenshot(
        mut self,
        value: impl crate::IntoNullable<BetaBrowserScreenshotConfig>,
    ) -> Self {
        self.screenshot = value.into();
        self
    }

    /// `scroll`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn scroll(mut self, value: impl crate::IntoNullable<BetaBrowserScrollConfig>) -> Self {
        self.scroll = value.into();
        self
    }

    /// `scroll_to`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn scroll_to(mut self, value: impl crate::IntoNullable<BetaBrowserScrollToConfig>) -> Self {
        self.scroll_to = value.into();
        self
    }

    /// `switch_tab`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn switch_tab(
        mut self,
        value: impl crate::IntoNullable<BetaBrowserSwitchTabConfig>,
    ) -> Self {
        self.switch_tab = value.into();
        self
    }

    /// `triple_click`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn triple_click(
        mut self,
        value: impl crate::IntoNullable<BetaBrowserTripleClickConfig>,
    ) -> Self {
        self.triple_click = value.into();
        self
    }

    /// `type`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn type_tool(mut self, value: impl crate::IntoNullable<BetaBrowserTypeConfig>) -> Self {
        self.type_tool = value.into();
        self
    }

    /// `wait`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn wait(mut self, value: impl crate::IntoNullable<BetaBrowserWaitConfig>) -> Self {
        self.wait = value.into();
        self
    }

    /// `zoom`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn zoom(mut self, value: impl crate::IntoNullable<BetaBrowserZoomConfig>) -> Self {
        self.zoom = value.into();
        self
    }
}

impl<T: Into<BetaBrowserToolsetConfigs>> From<T> for Nullable<BetaBrowserToolsetConfigs> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

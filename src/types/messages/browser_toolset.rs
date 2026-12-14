// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Per-member configuration for `browser_toolset_20260801`: one optional field per member tool, keyed
/// by the member name — the same name the member's `tool_use` blocks carry. Every member is an accepted
/// key, and a member's defaults apply wherever its key is absent. Unknown keys are rejected: the field
/// set is this toolset version's complete member set.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BrowserToolsetConfigs {
    /// `close_tab`'s config overrides.
    pub close_tab: Nullable<BrowserCloseTabConfig>,
    /// `double_click`'s config overrides.
    pub double_click: Nullable<BrowserDoubleClickConfig>,
    /// `file_upload`'s config overrides.
    pub file_upload: Nullable<BrowserFileUploadConfig>,
    /// `find`'s config overrides.
    pub find: Nullable<BrowserFindConfig>,
    /// `form_input`'s config overrides.
    pub form_input: Nullable<BrowserFormInputConfig>,
    /// `get_page_text`'s config overrides.
    pub get_page_text: Nullable<BrowserGetPageTextConfig>,
    /// `hold_key`'s config overrides.
    pub hold_key: Nullable<BrowserHoldKeyConfig>,
    /// `hover`'s config overrides.
    pub hover: Nullable<BrowserHoverConfig>,
    /// `javascript_exec`'s config overrides.
    pub javascript_exec: Nullable<BrowserJavaScriptExecConfig>,
    /// `key`'s config overrides.
    pub key: Nullable<BrowserKeyConfig>,
    /// `left_click`'s config overrides.
    pub left_click: Nullable<BrowserLeftClickConfig>,
    /// `left_click_drag`'s config overrides.
    pub left_click_drag: Nullable<BrowserLeftClickDragConfig>,
    /// `left_mouse_down`'s config overrides.
    pub left_mouse_down: Nullable<BrowserLeftMouseDownConfig>,
    /// `left_mouse_up`'s config overrides.
    pub left_mouse_up: Nullable<BrowserLeftMouseUpConfig>,
    /// `list_tabs`'s config overrides.
    pub list_tabs: Nullable<BrowserListTabsConfig>,
    /// `middle_click`'s config overrides.
    pub middle_click: Nullable<BrowserMiddleClickConfig>,
    /// `mouse_move`'s config overrides.
    pub mouse_move: Nullable<BrowserMouseMoveConfig>,
    /// `navigate`'s config overrides.
    pub navigate: Nullable<BrowserNavigateConfig>,
    /// `new_tab`'s config overrides.
    pub new_tab: Nullable<BrowserNewTabConfig>,
    /// `read_console`'s config overrides.
    pub read_console: Nullable<BrowserReadConsoleConfig>,
    /// `read_network`'s config overrides.
    pub read_network: Nullable<BrowserReadNetworkConfig>,
    /// `read_page`'s config overrides.
    pub read_page: Nullable<BrowserReadPageConfig>,
    /// `right_click`'s config overrides.
    pub right_click: Nullable<BrowserRightClickConfig>,
    /// `screenshot`'s config overrides.
    pub screenshot: Nullable<BrowserScreenshotConfig>,
    /// `scroll`'s config overrides.
    pub scroll: Nullable<BrowserScrollConfig>,
    /// `scroll_to`'s config overrides.
    pub scroll_to: Nullable<BrowserScrollToConfig>,
    /// `switch_tab`'s config overrides.
    pub switch_tab: Nullable<BrowserSwitchTabConfig>,
    /// `triple_click`'s config overrides.
    pub triple_click: Nullable<BrowserTripleClickConfig>,
    /// `type`'s config overrides.
    #[wire(rename = "type")]
    pub type_tool: Nullable<BrowserTypeConfig>,
    /// `wait`'s config overrides.
    pub wait: Nullable<BrowserWaitConfig>,
    /// `zoom`'s config overrides.
    pub zoom: Nullable<BrowserZoomConfig>,
    pub(crate) rest: Rest,
}

impl BrowserToolsetConfigs {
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
    pub fn close_tab(mut self, value: impl crate::IntoNullable<BrowserCloseTabConfig>) -> Self {
        self.close_tab = value.into();
        self
    }

    /// `double_click`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn double_click(
        mut self,
        value: impl crate::IntoNullable<BrowserDoubleClickConfig>,
    ) -> Self {
        self.double_click = value.into();
        self
    }

    /// `file_upload`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn file_upload(mut self, value: impl crate::IntoNullable<BrowserFileUploadConfig>) -> Self {
        self.file_upload = value.into();
        self
    }

    /// `find`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn find(mut self, value: impl crate::IntoNullable<BrowserFindConfig>) -> Self {
        self.find = value.into();
        self
    }

    /// `form_input`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn form_input(mut self, value: impl crate::IntoNullable<BrowserFormInputConfig>) -> Self {
        self.form_input = value.into();
        self
    }

    /// `get_page_text`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn get_page_text(
        mut self,
        value: impl crate::IntoNullable<BrowserGetPageTextConfig>,
    ) -> Self {
        self.get_page_text = value.into();
        self
    }

    /// `hold_key`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn hold_key(mut self, value: impl crate::IntoNullable<BrowserHoldKeyConfig>) -> Self {
        self.hold_key = value.into();
        self
    }

    /// `hover`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn hover(mut self, value: impl crate::IntoNullable<BrowserHoverConfig>) -> Self {
        self.hover = value.into();
        self
    }

    /// `javascript_exec`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn javascript_exec(
        mut self,
        value: impl crate::IntoNullable<BrowserJavaScriptExecConfig>,
    ) -> Self {
        self.javascript_exec = value.into();
        self
    }

    /// `key`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn key(mut self, value: impl crate::IntoNullable<BrowserKeyConfig>) -> Self {
        self.key = value.into();
        self
    }

    /// `left_click`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn left_click(mut self, value: impl crate::IntoNullable<BrowserLeftClickConfig>) -> Self {
        self.left_click = value.into();
        self
    }

    /// `left_click_drag`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn left_click_drag(
        mut self,
        value: impl crate::IntoNullable<BrowserLeftClickDragConfig>,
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
        value: impl crate::IntoNullable<BrowserLeftMouseDownConfig>,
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
        value: impl crate::IntoNullable<BrowserLeftMouseUpConfig>,
    ) -> Self {
        self.left_mouse_up = value.into();
        self
    }

    /// `list_tabs`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn list_tabs(mut self, value: impl crate::IntoNullable<BrowserListTabsConfig>) -> Self {
        self.list_tabs = value.into();
        self
    }

    /// `middle_click`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn middle_click(
        mut self,
        value: impl crate::IntoNullable<BrowserMiddleClickConfig>,
    ) -> Self {
        self.middle_click = value.into();
        self
    }

    /// `mouse_move`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn mouse_move(mut self, value: impl crate::IntoNullable<BrowserMouseMoveConfig>) -> Self {
        self.mouse_move = value.into();
        self
    }

    /// `navigate`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn navigate(mut self, value: impl crate::IntoNullable<BrowserNavigateConfig>) -> Self {
        self.navigate = value.into();
        self
    }

    /// `new_tab`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn new_tab(mut self, value: impl crate::IntoNullable<BrowserNewTabConfig>) -> Self {
        self.new_tab = value.into();
        self
    }

    /// `read_console`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn read_console(
        mut self,
        value: impl crate::IntoNullable<BrowserReadConsoleConfig>,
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
        value: impl crate::IntoNullable<BrowserReadNetworkConfig>,
    ) -> Self {
        self.read_network = value.into();
        self
    }

    /// `read_page`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn read_page(mut self, value: impl crate::IntoNullable<BrowserReadPageConfig>) -> Self {
        self.read_page = value.into();
        self
    }

    /// `right_click`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn right_click(mut self, value: impl crate::IntoNullable<BrowserRightClickConfig>) -> Self {
        self.right_click = value.into();
        self
    }

    /// `screenshot`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn screenshot(mut self, value: impl crate::IntoNullable<BrowserScreenshotConfig>) -> Self {
        self.screenshot = value.into();
        self
    }

    /// `scroll`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn scroll(mut self, value: impl crate::IntoNullable<BrowserScrollConfig>) -> Self {
        self.scroll = value.into();
        self
    }

    /// `scroll_to`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn scroll_to(mut self, value: impl crate::IntoNullable<BrowserScrollToConfig>) -> Self {
        self.scroll_to = value.into();
        self
    }

    /// `switch_tab`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn switch_tab(mut self, value: impl crate::IntoNullable<BrowserSwitchTabConfig>) -> Self {
        self.switch_tab = value.into();
        self
    }

    /// `triple_click`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn triple_click(
        mut self,
        value: impl crate::IntoNullable<BrowserTripleClickConfig>,
    ) -> Self {
        self.triple_click = value.into();
        self
    }

    /// `type`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn type_tool(mut self, value: impl crate::IntoNullable<BrowserTypeConfig>) -> Self {
        self.type_tool = value.into();
        self
    }

    /// `wait`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn wait(mut self, value: impl crate::IntoNullable<BrowserWaitConfig>) -> Self {
        self.wait = value.into();
        self
    }

    /// `zoom`'s config overrides.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn zoom(mut self, value: impl crate::IntoNullable<BrowserZoomConfig>) -> Self {
        self.zoom = value.into();
        self
    }
}

impl<T: Into<BrowserToolsetConfigs>> From<T> for Nullable<BrowserToolsetConfigs> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

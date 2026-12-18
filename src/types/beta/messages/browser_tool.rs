// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Carried by the [`BetaToolsetToolUseBlock::BrowserToolUse`] variant.
///
/// [`BetaToolsetToolUseBlock::BrowserToolUse`]: variant@crate::types::beta::messages::BetaToolsetToolUseBlock::BrowserToolUse
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "name")]
#[non_exhaustive]
pub enum BetaBrowserToolUseBlock {
    /// `"name": "navigate"`
    #[wire("navigate")]
    Navigate(BetaBrowserNavigateToolUseBlock),
    /// `"name": "list_tabs"`
    #[wire("list_tabs")]
    ListTabs(BetaBrowserListTabsToolUseBlock),
    /// `"name": "new_tab"`
    #[wire("new_tab")]
    NewTab(BetaBrowserNewTabToolUseBlock),
    /// `"name": "switch_tab"`
    #[wire("switch_tab")]
    SwitchTab(BetaBrowserSwitchTabToolUseBlock),
    /// `"name": "close_tab"`
    #[wire("close_tab")]
    CloseTab(BetaBrowserCloseTabToolUseBlock),
    /// `"name": "read_page"`
    #[wire("read_page")]
    ReadPage(BetaBrowserReadPageToolUseBlock),
    /// `"name": "get_page_text"`
    #[wire("get_page_text")]
    GetPageText(BetaBrowserGetPageTextToolUseBlock),
    /// `"name": "read_console"`
    #[wire("read_console")]
    ReadConsole(BetaBrowserReadConsoleToolUseBlock),
    /// `"name": "read_network"`
    #[wire("read_network")]
    ReadNetwork(BetaBrowserReadNetworkToolUseBlock),
    /// `"name": "find"`
    #[wire("find")]
    Find(BetaBrowserFindToolUseBlock),
    /// `"name": "form_input"`
    #[wire("form_input")]
    FormInput(BetaBrowserFormInputToolUseBlock),
    /// `"name": "file_upload"`
    #[wire("file_upload")]
    FileUpload(BetaBrowserFileUploadToolUseBlock),
    /// `"name": "scroll_to"`
    #[wire("scroll_to")]
    ScrollTo(BetaBrowserScrollToToolUseBlock),
    /// `"name": "screenshot"`
    #[wire("screenshot")]
    Screenshot(BetaBrowserScreenshotToolUseBlock),
    /// `"name": "zoom"`
    #[wire("zoom")]
    Zoom(BetaBrowserZoomToolUseBlock),
    /// `"name": "left_click"`
    #[wire("left_click")]
    LeftClick(BetaBrowserLeftClickToolUseBlock),
    /// `"name": "right_click"`
    #[wire("right_click")]
    RightClick(BetaBrowserRightClickToolUseBlock),
    /// `"name": "middle_click"`
    #[wire("middle_click")]
    MiddleClick(BetaBrowserMiddleClickToolUseBlock),
    /// `"name": "double_click"`
    #[wire("double_click")]
    DoubleClick(BetaBrowserDoubleClickToolUseBlock),
    /// `"name": "triple_click"`
    #[wire("triple_click")]
    TripleClick(BetaBrowserTripleClickToolUseBlock),
    /// `"name": "hover"`
    #[wire("hover")]
    Hover(BetaBrowserHoverToolUseBlock),
    /// `"name": "left_click_drag"`
    #[wire("left_click_drag")]
    LeftClickDrag(BetaBrowserLeftClickDragToolUseBlock),
    /// `"name": "left_mouse_down"`
    #[wire("left_mouse_down")]
    LeftMouseDown(BetaBrowserLeftMouseDownToolUseBlock),
    /// `"name": "left_mouse_up"`
    #[wire("left_mouse_up")]
    LeftMouseUp(BetaBrowserLeftMouseUpToolUseBlock),
    /// `"name": "mouse_move"`
    #[wire("mouse_move")]
    MouseMove(BetaBrowserMouseMoveToolUseBlock),
    /// `"name": "scroll"`
    #[wire("scroll")]
    Scroll(BetaBrowserScrollToolUseBlock),
    /// `"name": "type"`
    #[wire("type")]
    Type(BetaBrowserTypeToolUseBlock),
    /// `"name": "key"`
    #[wire("key")]
    Key(BetaBrowserKeyToolUseBlock),
    /// `"name": "hold_key"`
    #[wire("hold_key")]
    HoldKey(BetaBrowserHoldKeyToolUseBlock),
    /// `"name": "wait"`
    #[wire("wait")]
    Wait(BetaBrowserWaitToolUseBlock),
    /// `"name": "javascript_exec"`
    #[wire("javascript_exec", getter_name = "as_javascript_exec")]
    JavaScriptExec(BetaBrowserJavaScriptExecToolUseBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaBrowserToolUseBlock {
    /// Returns the `name` of the variant. For `Unknown`, returns the `name` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Navigate(_) => "navigate",
            Self::ListTabs(_) => "list_tabs",
            Self::NewTab(_) => "new_tab",
            Self::SwitchTab(_) => "switch_tab",
            Self::CloseTab(_) => "close_tab",
            Self::ReadPage(_) => "read_page",
            Self::GetPageText(_) => "get_page_text",
            Self::ReadConsole(_) => "read_console",
            Self::ReadNetwork(_) => "read_network",
            Self::Find(_) => "find",
            Self::FormInput(_) => "form_input",
            Self::FileUpload(_) => "file_upload",
            Self::ScrollTo(_) => "scroll_to",
            Self::Screenshot(_) => "screenshot",
            Self::Zoom(_) => "zoom",
            Self::LeftClick(_) => "left_click",
            Self::RightClick(_) => "right_click",
            Self::MiddleClick(_) => "middle_click",
            Self::DoubleClick(_) => "double_click",
            Self::TripleClick(_) => "triple_click",
            Self::Hover(_) => "hover",
            Self::LeftClickDrag(_) => "left_click_drag",
            Self::LeftMouseDown(_) => "left_mouse_down",
            Self::LeftMouseUp(_) => "left_mouse_up",
            Self::MouseMove(_) => "mouse_move",
            Self::Scroll(_) => "scroll",
            Self::Type(_) => "type",
            Self::Key(_) => "key",
            Self::HoldKey(_) => "hold_key",
            Self::Wait(_) => "wait",
            Self::JavaScriptExec(_) => "javascript_exec",
            Self::Unknown(value) => value.as_json()["name"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn id(&self) -> Option<&str> {
        match self {
            Self::Navigate(value) => Some(value.id.as_str()),
            Self::ListTabs(value) => Some(value.id.as_str()),
            Self::NewTab(value) => Some(value.id.as_str()),
            Self::SwitchTab(value) => Some(value.id.as_str()),
            Self::CloseTab(value) => Some(value.id.as_str()),
            Self::ReadPage(value) => Some(value.id.as_str()),
            Self::GetPageText(value) => Some(value.id.as_str()),
            Self::ReadConsole(value) => Some(value.id.as_str()),
            Self::ReadNetwork(value) => Some(value.id.as_str()),
            Self::Find(value) => Some(value.id.as_str()),
            Self::FormInput(value) => Some(value.id.as_str()),
            Self::FileUpload(value) => Some(value.id.as_str()),
            Self::ScrollTo(value) => Some(value.id.as_str()),
            Self::Screenshot(value) => Some(value.id.as_str()),
            Self::Zoom(value) => Some(value.id.as_str()),
            Self::LeftClick(value) => Some(value.id.as_str()),
            Self::RightClick(value) => Some(value.id.as_str()),
            Self::MiddleClick(value) => Some(value.id.as_str()),
            Self::DoubleClick(value) => Some(value.id.as_str()),
            Self::TripleClick(value) => Some(value.id.as_str()),
            Self::Hover(value) => Some(value.id.as_str()),
            Self::LeftClickDrag(value) => Some(value.id.as_str()),
            Self::LeftMouseDown(value) => Some(value.id.as_str()),
            Self::LeftMouseUp(value) => Some(value.id.as_str()),
            Self::MouseMove(value) => Some(value.id.as_str()),
            Self::Scroll(value) => Some(value.id.as_str()),
            Self::Type(value) => Some(value.id.as_str()),
            Self::Key(value) => Some(value.id.as_str()),
            Self::HoldKey(value) => Some(value.id.as_str()),
            Self::Wait(value) => Some(value.id.as_str()),
            Self::JavaScriptExec(value) => Some(value.id.as_str()),
            Self::Unknown(value) => value.as_json()["id"].as_str(),
        }
    }

    /// Returns the variant's `caller` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn caller(&self) -> Option<Cow<'_, BetaToolUseCaller>> {
        match self {
            Self::Navigate(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::ListTabs(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::NewTab(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::SwitchTab(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::CloseTab(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::ReadPage(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::GetPageText(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::ReadConsole(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::ReadNetwork(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::Find(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::FormInput(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::FileUpload(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::ScrollTo(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::Screenshot(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::Zoom(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::LeftClick(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::RightClick(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::MiddleClick(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::DoubleClick(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::TripleClick(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::Hover(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::LeftClickDrag(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::LeftMouseDown(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::LeftMouseUp(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::MouseMove(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::Scroll(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::Type(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::Key(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::HoldKey(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::Wait(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::JavaScriptExec(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["caller"]).map(Cow::Owned)
            }
        }
    }
}

impl From<BetaBrowserNavigateToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserNavigateToolUseBlock) -> Self {
        Self::Navigate(value)
    }
}

impl From<BetaBrowserListTabsToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserListTabsToolUseBlock) -> Self {
        Self::ListTabs(value)
    }
}

impl From<BetaBrowserNewTabToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserNewTabToolUseBlock) -> Self {
        Self::NewTab(value)
    }
}

impl From<BetaBrowserSwitchTabToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserSwitchTabToolUseBlock) -> Self {
        Self::SwitchTab(value)
    }
}

impl From<BetaBrowserCloseTabToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserCloseTabToolUseBlock) -> Self {
        Self::CloseTab(value)
    }
}

impl From<BetaBrowserReadPageToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserReadPageToolUseBlock) -> Self {
        Self::ReadPage(value)
    }
}

impl From<BetaBrowserGetPageTextToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserGetPageTextToolUseBlock) -> Self {
        Self::GetPageText(value)
    }
}

impl From<BetaBrowserReadConsoleToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserReadConsoleToolUseBlock) -> Self {
        Self::ReadConsole(value)
    }
}

impl From<BetaBrowserReadNetworkToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserReadNetworkToolUseBlock) -> Self {
        Self::ReadNetwork(value)
    }
}

impl From<BetaBrowserFindToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserFindToolUseBlock) -> Self {
        Self::Find(value)
    }
}

impl From<BetaBrowserFormInputToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserFormInputToolUseBlock) -> Self {
        Self::FormInput(value)
    }
}

impl From<BetaBrowserFileUploadToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserFileUploadToolUseBlock) -> Self {
        Self::FileUpload(value)
    }
}

impl From<BetaBrowserScrollToToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserScrollToToolUseBlock) -> Self {
        Self::ScrollTo(value)
    }
}

impl From<BetaBrowserScreenshotToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserScreenshotToolUseBlock) -> Self {
        Self::Screenshot(value)
    }
}

impl From<BetaBrowserZoomToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserZoomToolUseBlock) -> Self {
        Self::Zoom(value)
    }
}

impl From<BetaBrowserLeftClickToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserLeftClickToolUseBlock) -> Self {
        Self::LeftClick(value)
    }
}

impl From<BetaBrowserRightClickToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserRightClickToolUseBlock) -> Self {
        Self::RightClick(value)
    }
}

impl From<BetaBrowserMiddleClickToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserMiddleClickToolUseBlock) -> Self {
        Self::MiddleClick(value)
    }
}

impl From<BetaBrowserDoubleClickToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserDoubleClickToolUseBlock) -> Self {
        Self::DoubleClick(value)
    }
}

impl From<BetaBrowserTripleClickToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserTripleClickToolUseBlock) -> Self {
        Self::TripleClick(value)
    }
}

impl From<BetaBrowserHoverToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserHoverToolUseBlock) -> Self {
        Self::Hover(value)
    }
}

impl From<BetaBrowserLeftClickDragToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserLeftClickDragToolUseBlock) -> Self {
        Self::LeftClickDrag(value)
    }
}

impl From<BetaBrowserLeftMouseDownToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserLeftMouseDownToolUseBlock) -> Self {
        Self::LeftMouseDown(value)
    }
}

impl From<BetaBrowserLeftMouseUpToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserLeftMouseUpToolUseBlock) -> Self {
        Self::LeftMouseUp(value)
    }
}

impl From<BetaBrowserMouseMoveToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserMouseMoveToolUseBlock) -> Self {
        Self::MouseMove(value)
    }
}

impl From<BetaBrowserScrollToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserScrollToolUseBlock) -> Self {
        Self::Scroll(value)
    }
}

impl From<BetaBrowserTypeToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserTypeToolUseBlock) -> Self {
        Self::Type(value)
    }
}

impl From<BetaBrowserKeyToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserKeyToolUseBlock) -> Self {
        Self::Key(value)
    }
}

impl From<BetaBrowserHoldKeyToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserHoldKeyToolUseBlock) -> Self {
        Self::HoldKey(value)
    }
}

impl From<BetaBrowserWaitToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserWaitToolUseBlock) -> Self {
        Self::Wait(value)
    }
}

impl From<BetaBrowserJavaScriptExecToolUseBlock> for BetaBrowserToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserJavaScriptExecToolUseBlock) -> Self {
        Self::JavaScriptExec(value)
    }
}

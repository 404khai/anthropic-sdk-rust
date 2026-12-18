// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Carried by the [`ToolsetToolUseBlock::BrowserToolUse`] variant.
///
/// [`ToolsetToolUseBlock::BrowserToolUse`]: variant@crate::types::messages::ToolsetToolUseBlock::BrowserToolUse
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "name")]
#[non_exhaustive]
pub enum BrowserToolUseBlock {
    /// `"name": "navigate"`
    #[wire("navigate")]
    Navigate(BrowserNavigateToolUseBlock),
    /// `"name": "list_tabs"`
    #[wire("list_tabs")]
    ListTabs(BrowserListTabsToolUseBlock),
    /// `"name": "new_tab"`
    #[wire("new_tab")]
    NewTab(BrowserNewTabToolUseBlock),
    /// `"name": "switch_tab"`
    #[wire("switch_tab")]
    SwitchTab(BrowserSwitchTabToolUseBlock),
    /// `"name": "close_tab"`
    #[wire("close_tab")]
    CloseTab(BrowserCloseTabToolUseBlock),
    /// `"name": "read_page"`
    #[wire("read_page")]
    ReadPage(BrowserReadPageToolUseBlock),
    /// `"name": "get_page_text"`
    #[wire("get_page_text")]
    GetPageText(BrowserGetPageTextToolUseBlock),
    /// `"name": "read_console"`
    #[wire("read_console")]
    ReadConsole(BrowserReadConsoleToolUseBlock),
    /// `"name": "read_network"`
    #[wire("read_network")]
    ReadNetwork(BrowserReadNetworkToolUseBlock),
    /// `"name": "find"`
    #[wire("find")]
    Find(BrowserFindToolUseBlock),
    /// `"name": "form_input"`
    #[wire("form_input")]
    FormInput(BrowserFormInputToolUseBlock),
    /// `"name": "file_upload"`
    #[wire("file_upload")]
    FileUpload(BrowserFileUploadToolUseBlock),
    /// `"name": "scroll_to"`
    #[wire("scroll_to")]
    ScrollTo(BrowserScrollToToolUseBlock),
    /// `"name": "screenshot"`
    #[wire("screenshot")]
    Screenshot(BrowserScreenshotToolUseBlock),
    /// `"name": "zoom"`
    #[wire("zoom")]
    Zoom(BrowserZoomToolUseBlock),
    /// `"name": "left_click"`
    #[wire("left_click")]
    LeftClick(BrowserLeftClickToolUseBlock),
    /// `"name": "right_click"`
    #[wire("right_click")]
    RightClick(BrowserRightClickToolUseBlock),
    /// `"name": "middle_click"`
    #[wire("middle_click")]
    MiddleClick(BrowserMiddleClickToolUseBlock),
    /// `"name": "double_click"`
    #[wire("double_click")]
    DoubleClick(BrowserDoubleClickToolUseBlock),
    /// `"name": "triple_click"`
    #[wire("triple_click")]
    TripleClick(BrowserTripleClickToolUseBlock),
    /// `"name": "hover"`
    #[wire("hover")]
    Hover(BrowserHoverToolUseBlock),
    /// `"name": "left_click_drag"`
    #[wire("left_click_drag")]
    LeftClickDrag(BrowserLeftClickDragToolUseBlock),
    /// `"name": "left_mouse_down"`
    #[wire("left_mouse_down")]
    LeftMouseDown(BrowserLeftMouseDownToolUseBlock),
    /// `"name": "left_mouse_up"`
    #[wire("left_mouse_up")]
    LeftMouseUp(BrowserLeftMouseUpToolUseBlock),
    /// `"name": "mouse_move"`
    #[wire("mouse_move")]
    MouseMove(BrowserMouseMoveToolUseBlock),
    /// `"name": "scroll"`
    #[wire("scroll")]
    Scroll(BrowserScrollToolUseBlock),
    /// `"name": "type"`
    #[wire("type")]
    Type(BrowserTypeToolUseBlock),
    /// `"name": "key"`
    #[wire("key")]
    Key(BrowserKeyToolUseBlock),
    /// `"name": "hold_key"`
    #[wire("hold_key")]
    HoldKey(BrowserHoldKeyToolUseBlock),
    /// `"name": "wait"`
    #[wire("wait")]
    Wait(BrowserWaitToolUseBlock),
    /// `"name": "javascript_exec"`
    #[wire("javascript_exec", getter_name = "as_javascript_exec")]
    JavaScriptExec(BrowserJavaScriptExecToolUseBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BrowserToolUseBlock {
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
    pub fn caller(&self) -> Option<Cow<'_, ToolUseCaller>> {
        match self {
            Self::Navigate(value) => Some(Cow::Borrowed(&value.caller)),
            Self::ListTabs(value) => Some(Cow::Borrowed(&value.caller)),
            Self::NewTab(value) => Some(Cow::Borrowed(&value.caller)),
            Self::SwitchTab(value) => Some(Cow::Borrowed(&value.caller)),
            Self::CloseTab(value) => Some(Cow::Borrowed(&value.caller)),
            Self::ReadPage(value) => Some(Cow::Borrowed(&value.caller)),
            Self::GetPageText(value) => Some(Cow::Borrowed(&value.caller)),
            Self::ReadConsole(value) => Some(Cow::Borrowed(&value.caller)),
            Self::ReadNetwork(value) => Some(Cow::Borrowed(&value.caller)),
            Self::Find(value) => Some(Cow::Borrowed(&value.caller)),
            Self::FormInput(value) => Some(Cow::Borrowed(&value.caller)),
            Self::FileUpload(value) => Some(Cow::Borrowed(&value.caller)),
            Self::ScrollTo(value) => Some(Cow::Borrowed(&value.caller)),
            Self::Screenshot(value) => Some(Cow::Borrowed(&value.caller)),
            Self::Zoom(value) => Some(Cow::Borrowed(&value.caller)),
            Self::LeftClick(value) => Some(Cow::Borrowed(&value.caller)),
            Self::RightClick(value) => Some(Cow::Borrowed(&value.caller)),
            Self::MiddleClick(value) => Some(Cow::Borrowed(&value.caller)),
            Self::DoubleClick(value) => Some(Cow::Borrowed(&value.caller)),
            Self::TripleClick(value) => Some(Cow::Borrowed(&value.caller)),
            Self::Hover(value) => Some(Cow::Borrowed(&value.caller)),
            Self::LeftClickDrag(value) => Some(Cow::Borrowed(&value.caller)),
            Self::LeftMouseDown(value) => Some(Cow::Borrowed(&value.caller)),
            Self::LeftMouseUp(value) => Some(Cow::Borrowed(&value.caller)),
            Self::MouseMove(value) => Some(Cow::Borrowed(&value.caller)),
            Self::Scroll(value) => Some(Cow::Borrowed(&value.caller)),
            Self::Type(value) => Some(Cow::Borrowed(&value.caller)),
            Self::Key(value) => Some(Cow::Borrowed(&value.caller)),
            Self::HoldKey(value) => Some(Cow::Borrowed(&value.caller)),
            Self::Wait(value) => Some(Cow::Borrowed(&value.caller)),
            Self::JavaScriptExec(value) => Some(Cow::Borrowed(&value.caller)),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["caller"]).map(Cow::Owned)
            }
        }
    }
}

impl From<BrowserNavigateToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserNavigateToolUseBlock) -> Self {
        Self::Navigate(value)
    }
}

impl From<BrowserListTabsToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserListTabsToolUseBlock) -> Self {
        Self::ListTabs(value)
    }
}

impl From<BrowserNewTabToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserNewTabToolUseBlock) -> Self {
        Self::NewTab(value)
    }
}

impl From<BrowserSwitchTabToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserSwitchTabToolUseBlock) -> Self {
        Self::SwitchTab(value)
    }
}

impl From<BrowserCloseTabToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserCloseTabToolUseBlock) -> Self {
        Self::CloseTab(value)
    }
}

impl From<BrowserReadPageToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserReadPageToolUseBlock) -> Self {
        Self::ReadPage(value)
    }
}

impl From<BrowserGetPageTextToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserGetPageTextToolUseBlock) -> Self {
        Self::GetPageText(value)
    }
}

impl From<BrowserReadConsoleToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserReadConsoleToolUseBlock) -> Self {
        Self::ReadConsole(value)
    }
}

impl From<BrowserReadNetworkToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserReadNetworkToolUseBlock) -> Self {
        Self::ReadNetwork(value)
    }
}

impl From<BrowserFindToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserFindToolUseBlock) -> Self {
        Self::Find(value)
    }
}

impl From<BrowserFormInputToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserFormInputToolUseBlock) -> Self {
        Self::FormInput(value)
    }
}

impl From<BrowserFileUploadToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserFileUploadToolUseBlock) -> Self {
        Self::FileUpload(value)
    }
}

impl From<BrowserScrollToToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserScrollToToolUseBlock) -> Self {
        Self::ScrollTo(value)
    }
}

impl From<BrowserScreenshotToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserScreenshotToolUseBlock) -> Self {
        Self::Screenshot(value)
    }
}

impl From<BrowserZoomToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserZoomToolUseBlock) -> Self {
        Self::Zoom(value)
    }
}

impl From<BrowserLeftClickToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserLeftClickToolUseBlock) -> Self {
        Self::LeftClick(value)
    }
}

impl From<BrowserRightClickToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserRightClickToolUseBlock) -> Self {
        Self::RightClick(value)
    }
}

impl From<BrowserMiddleClickToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserMiddleClickToolUseBlock) -> Self {
        Self::MiddleClick(value)
    }
}

impl From<BrowserDoubleClickToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserDoubleClickToolUseBlock) -> Self {
        Self::DoubleClick(value)
    }
}

impl From<BrowserTripleClickToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserTripleClickToolUseBlock) -> Self {
        Self::TripleClick(value)
    }
}

impl From<BrowserHoverToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserHoverToolUseBlock) -> Self {
        Self::Hover(value)
    }
}

impl From<BrowserLeftClickDragToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserLeftClickDragToolUseBlock) -> Self {
        Self::LeftClickDrag(value)
    }
}

impl From<BrowserLeftMouseDownToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserLeftMouseDownToolUseBlock) -> Self {
        Self::LeftMouseDown(value)
    }
}

impl From<BrowserLeftMouseUpToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserLeftMouseUpToolUseBlock) -> Self {
        Self::LeftMouseUp(value)
    }
}

impl From<BrowserMouseMoveToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserMouseMoveToolUseBlock) -> Self {
        Self::MouseMove(value)
    }
}

impl From<BrowserScrollToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserScrollToolUseBlock) -> Self {
        Self::Scroll(value)
    }
}

impl From<BrowserTypeToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserTypeToolUseBlock) -> Self {
        Self::Type(value)
    }
}

impl From<BrowserKeyToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserKeyToolUseBlock) -> Self {
        Self::Key(value)
    }
}

impl From<BrowserHoldKeyToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserHoldKeyToolUseBlock) -> Self {
        Self::HoldKey(value)
    }
}

impl From<BrowserWaitToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserWaitToolUseBlock) -> Self {
        Self::Wait(value)
    }
}

impl From<BrowserJavaScriptExecToolUseBlock> for BrowserToolUseBlock {
    #[inline]
    fn from(value: BrowserJavaScriptExecToolUseBlock) -> Self {
        Self::JavaScriptExec(value)
    }
}

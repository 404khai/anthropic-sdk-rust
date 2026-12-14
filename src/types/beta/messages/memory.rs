// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Carried by the [`BetaToolUnion::Memory20250818`], [`MessageCountTokensTool::Memory20250818`], and
/// [`BetaResponseToolUnion::Memory20250818`] variants.
///
/// On the wire: a JSON object with `"type": "memory_20250818"` and `"name": "memory"`.
///
/// [`BetaToolUnion::Memory20250818`]: variant@crate::types::beta::messages::BetaToolUnion::Memory20250818
/// [`BetaResponseToolUnion::Memory20250818`]: variant@crate::types::beta::messages::BetaResponseToolUnion::Memory20250818
/// [`MessageCountTokensTool::Memory20250818`]: variant@crate::types::beta::messages::MessageCountTokensTool::Memory20250818
#[derive(Clone, Default, Object)]
#[wire(both, tag = "memory_20250818", constant("name" = "memory"))]
#[non_exhaustive]
pub struct BetaMemoryTool20250818 {
    /// The `allowed_callers` field.
    pub allowed_callers: Option<Vec<BetaAllowedCaller>>,
    /// Create a cache control breakpoint at this content block.
    #[wire(lazy)]
    pub cache_control: Nullable<BetaCacheControl>,
    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    pub defer_loading: Option<bool>,
    /// The `input_examples` field.
    pub input_examples: Option<Vec<Value>>,
    /// When true, guarantees schema validation on tool names and inputs
    pub strict: Option<bool>,
    pub(crate) rest: Rest,
}

impl BetaMemoryTool20250818 {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets [`allowed_callers`](field@Self::allowed_callers).
    #[must_use]
    pub fn allowed_callers(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAllowedCaller>>,
    ) -> Self {
        self.allowed_callers = value.into_option();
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

    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    #[must_use]
    pub fn defer_loading(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.defer_loading = value.into_option();
        self
    }

    /// Sets [`input_examples`](field@Self::input_examples).
    #[must_use]
    pub fn input_examples(mut self, value: impl crate::IntoOption<Vec<Value>>) -> Self {
        self.input_examples = value.into_option();
        self
    }

    /// When true, guarantees schema validation on tool names and inputs
    #[must_use]
    pub fn strict(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.strict = value.into_option();
        self
    }

    /// Returns the `name` field. It is normally `memory`, but a newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }
}

/// Mirrors the API's `BetaMemoryTool_20250818_Command` schema. No params or response type in this version
/// of the SDK holds this type.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "command")]
#[non_exhaustive]
pub enum BetaMemoryTool20250818Command {
    /// `"command": "view"`
    #[wire("view")]
    View(BetaMemoryTool20250818ViewCommand),
    /// `"command": "create"`
    #[wire("create")]
    Create(BetaMemoryTool20250818CreateCommand),
    /// `"command": "str_replace"`
    #[wire("str_replace")]
    StrReplace(BetaMemoryTool20250818StrReplaceCommand),
    /// `"command": "insert"`
    #[wire("insert")]
    Insert(BetaMemoryTool20250818InsertCommand),
    /// `"command": "delete"`
    #[wire("delete")]
    Delete(BetaMemoryTool20250818DeleteCommand),
    /// `"command": "rename"`
    #[wire("rename")]
    Rename(BetaMemoryTool20250818RenameCommand),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaMemoryTool20250818Command {
    /// Returns the `command` of the variant. For `Unknown`, returns the `command` field of the JSON,
    /// or `""` if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::View(_) => "view",
            Self::Create(_) => "create",
            Self::StrReplace(_) => "str_replace",
            Self::Insert(_) => "insert",
            Self::Delete(_) => "delete",
            Self::Rename(_) => "rename",
            Self::Unknown(value) => value.as_json()["command"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `path` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn path(&self) -> Option<&str> {
        match self {
            Self::View(value) => Some(value.path.as_str()),
            Self::Create(value) => Some(value.path.as_str()),
            Self::StrReplace(value) => Some(value.path.as_str()),
            Self::Insert(value) => Some(value.path.as_str()),
            Self::Delete(value) => Some(value.path.as_str()),
            Self::Unknown(value) => value.as_json()["path"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaMemoryTool20250818ViewCommand> for BetaMemoryTool20250818Command {
    #[inline]
    fn from(value: BetaMemoryTool20250818ViewCommand) -> Self {
        Self::View(value)
    }
}

impl From<BetaMemoryTool20250818CreateCommand> for BetaMemoryTool20250818Command {
    #[inline]
    fn from(value: BetaMemoryTool20250818CreateCommand) -> Self {
        Self::Create(value)
    }
}

impl From<BetaMemoryTool20250818StrReplaceCommand> for BetaMemoryTool20250818Command {
    #[inline]
    fn from(value: BetaMemoryTool20250818StrReplaceCommand) -> Self {
        Self::StrReplace(value)
    }
}

impl From<BetaMemoryTool20250818InsertCommand> for BetaMemoryTool20250818Command {
    #[inline]
    fn from(value: BetaMemoryTool20250818InsertCommand) -> Self {
        Self::Insert(value)
    }
}

impl From<BetaMemoryTool20250818DeleteCommand> for BetaMemoryTool20250818Command {
    #[inline]
    fn from(value: BetaMemoryTool20250818DeleteCommand) -> Self {
        Self::Delete(value)
    }
}

impl From<BetaMemoryTool20250818RenameCommand> for BetaMemoryTool20250818Command {
    #[inline]
    fn from(value: BetaMemoryTool20250818RenameCommand) -> Self {
        Self::Rename(value)
    }
}

/// Carried by the [`BetaMemoryTool20250818Command::Create`] variant.
///
/// On the wire: a JSON object with `"command": "create"`.
///
/// [`BetaMemoryTool20250818Command::Create`]: variant@crate::types::beta::messages::BetaMemoryTool20250818Command::Create
#[derive(Clone, Object)]
#[wire(reply, constant("command" = "create"))]
#[non_exhaustive]
pub struct BetaMemoryTool20250818CreateCommand {
    /// Content to write to the file
    pub file_text: String,
    /// Path where the file should be created
    pub path: String,
    pub(crate) rest: Rest,
}

impl BetaMemoryTool20250818CreateCommand {
    /// Returns the `command` field. It is normally `create`, but a newer version of the API may send
    /// another value.
    #[must_use]
    #[inline]
    pub fn command(&self) -> &str {
        self.rest.constant(Self::SHAPE, "command")
    }
}

/// Carried by the [`BetaMemoryTool20250818Command::Delete`] variant.
///
/// On the wire: a JSON object with `"command": "delete"`.
///
/// [`BetaMemoryTool20250818Command::Delete`]: variant@crate::types::beta::messages::BetaMemoryTool20250818Command::Delete
#[derive(Clone, Object)]
#[wire(reply, constant("command" = "delete"))]
#[non_exhaustive]
pub struct BetaMemoryTool20250818DeleteCommand {
    /// Path to the file or directory to delete
    pub path: String,
    pub(crate) rest: Rest,
}

impl BetaMemoryTool20250818DeleteCommand {
    /// Returns the `command` field. It is normally `delete`, but a newer version of the API may send
    /// another value.
    #[must_use]
    #[inline]
    pub fn command(&self) -> &str {
        self.rest.constant(Self::SHAPE, "command")
    }
}

/// Carried by the [`BetaMemoryTool20250818Command::Insert`] variant.
///
/// On the wire: a JSON object with `"command": "insert"`.
///
/// [`BetaMemoryTool20250818Command::Insert`]: variant@crate::types::beta::messages::BetaMemoryTool20250818Command::Insert
#[derive(Clone, Object)]
#[wire(reply, constant("command" = "insert"))]
#[non_exhaustive]
pub struct BetaMemoryTool20250818InsertCommand {
    /// Line number where text should be inserted
    pub insert_line: i64,
    /// Text to insert at the specified line
    pub insert_text: String,
    /// Path to the file where text should be inserted
    pub path: String,
    pub(crate) rest: Rest,
}

impl BetaMemoryTool20250818InsertCommand {
    /// Returns the `command` field. It is normally `insert`, but a newer version of the API may send
    /// another value.
    #[must_use]
    #[inline]
    pub fn command(&self) -> &str {
        self.rest.constant(Self::SHAPE, "command")
    }
}

/// Carried by the [`BetaMemoryTool20250818Command::Rename`] variant.
///
/// On the wire: a JSON object with `"command": "rename"`.
///
/// [`BetaMemoryTool20250818Command::Rename`]: variant@crate::types::beta::messages::BetaMemoryTool20250818Command::Rename
#[derive(Clone, Object)]
#[wire(reply, constant("command" = "rename"))]
#[non_exhaustive]
pub struct BetaMemoryTool20250818RenameCommand {
    /// New path for the file or directory
    pub new_path: String,
    /// Current path of the file or directory
    pub old_path: String,
    pub(crate) rest: Rest,
}

impl BetaMemoryTool20250818RenameCommand {
    /// Returns the `command` field. It is normally `rename`, but a newer version of the API may send
    /// another value.
    #[must_use]
    #[inline]
    pub fn command(&self) -> &str {
        self.rest.constant(Self::SHAPE, "command")
    }
}

/// Carried by the [`BetaMemoryTool20250818Command::StrReplace`] variant.
///
/// On the wire: a JSON object with `"command": "str_replace"`.
///
/// [`BetaMemoryTool20250818Command::StrReplace`]: variant@crate::types::beta::messages::BetaMemoryTool20250818Command::StrReplace
#[derive(Clone, Object)]
#[wire(reply, constant("command" = "str_replace"))]
#[non_exhaustive]
pub struct BetaMemoryTool20250818StrReplaceCommand {
    /// Text to replace with
    pub new_str: Option<String>,
    /// Text to search for and replace
    pub old_str: String,
    /// Path to the file where text should be replaced
    pub path: String,
    pub(crate) rest: Rest,
}

impl BetaMemoryTool20250818StrReplaceCommand {
    /// Returns the `command` field. It is normally `str_replace`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn command(&self) -> &str {
        self.rest.constant(Self::SHAPE, "command")
    }
}

/// Carried by the [`BetaMemoryTool20250818Command::View`] variant.
///
/// On the wire: a JSON object with `"command": "view"`.
///
/// [`BetaMemoryTool20250818Command::View`]: variant@crate::types::beta::messages::BetaMemoryTool20250818Command::View
#[derive(Clone, Object)]
#[wire(reply, constant("command" = "view"))]
#[non_exhaustive]
pub struct BetaMemoryTool20250818ViewCommand {
    /// Path to directory or file to view
    pub path: String,
    /// Optional line range for viewing specific lines
    pub view_range: Option<Vec<i64>>,
    pub(crate) rest: Rest,
}

impl BetaMemoryTool20250818ViewCommand {
    /// Returns the `command` field. It is normally `view`, but a newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn command(&self) -> &str {
        self.rest.constant(Self::SHAPE, "command")
    }
}

// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::fmt::{self, Write as _};

pub(super) const EXCERPT_CHARS: usize = 1000;

/// Writes `text`, a part of `whole`, with control characters escaped, except line breaks and tabs.
/// It is truncated after `EXCERPT_CHARS`, with a note that `accessor` returns the full text.
pub(super) fn write_excerpt(
    f: &mut fmt::Formatter<'_>,
    text: &str,
    whole: &str,
    accessor: &str,
) -> fmt::Result {
    debug_assert!(
        whole.contains(text),
        "`text` is the part of `whole` to show"
    );
    let mut chars = text.chars().peekable();
    let mut shown = 0;
    while let Some(c) = chars.next() {
        if shown == EXCERPT_CHARS {
            let more = whole.chars().count().saturating_sub(shown);
            let noun = if more == 1 { "char" } else { "chars" };
            return write!(f, "… [{more} more {noun} in {accessor}]");
        }
        shown += 1;
        match c {
            '\n' | '\t' => f.write_char(c)?,
            // A CR stays unescaped only if it starts a CRLF pair that is shown in full.
            '\r' if chars.peek() == Some(&'\n') && shown < EXCERPT_CHARS => {
                f.write_char(c)?;
            }
            c if crate::dispatch::must_escape(c) => write!(f, "{}", c.escape_unicode())?,
            c => f.write_char(c)?,
        }
    }
    Ok(())
}

pub(crate) fn write_request_id(f: &mut fmt::Formatter<'_>, id: Option<&str>) -> fmt::Result {
    let Some(id) = id else { return Ok(()) };
    f.write_str(" (request_id: ")?;
    write_excerpt(f, id, id, "request_id()")?;
    f.write_str(")")
}

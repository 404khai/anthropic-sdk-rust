fix(helpers): return no structured output when the stop reason is `schema_enforcement_failed`

`parse` and `parse_output` returned the output of such a reply if it happened to deserialize into your type. They now return `OutputError::Stopped`.

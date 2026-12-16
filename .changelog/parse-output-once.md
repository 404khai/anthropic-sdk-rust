perf(helpers): parse a structured output once if its type has no limits

A signed field whose schema is unsigned, such as an `i32` with `#[schemars(with = "u32")]`, now accepts a negative number if the type has no other limits.

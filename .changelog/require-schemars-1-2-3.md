fix(helpers): require `schemars` 1.2.3, so that the model can pick the right enum variant

With an older version, the schema of an enum with `#[serde(tag = "…")]` listed the tag after the other fields of the variant. The model writes the keys in that order, so it could end up in the wrong variant, such as `approve` instead of `reject`. Cargo updates `schemars` together with this crate, unless your program pins an older version.

# Review instructions

## Report these as Important, as well as functional bugs

- A violation of this repository's `CLAUDE.md`. Quote the rule
- A new public name, parameter or option that the PR description does not list
- A new hand-written public name, parameter or option with a word in the wrong
  case, unless it overrides or implements an existing one, or is the same option
  on another client. In PascalCase and camelCase:
  - An initialism must be written like a word (`ApiKey`, `AwsClient`, `UserId`)
  - A product name that isn't an initialism must keep its capitals (`GitLab`)
- A behavior change that still applies with the PR's feature switched off
- A client-side copy of validation that the API does
- A new runtime check of an API response, including a model's tool input, or a
  new runtime type check of input the caller's types cover, even in a language
  that doesn't enforce them, where the code could go on without it. A clearer
  error for a value that would fail anyway isn't a reason, and neither is being
  more idiomatic or more robust. This rule doesn't cover a null check on an
  optional value, a value that decides a security or permission question, a tool
  runner parsing a model's tool input into the tool's declared type, or reading
  into an error body that may not be an object, where that read would otherwise
  throw, though the fields it reads still pass through as-is
- Code that validates, reorders, defaults or drops part of a request the caller
  built
- Code that fails on an enum member, union variant or field this version does
  not know
- A fix made to one copy of logic that exists more than once
- A behavior change with no test that fails before it and passes after
- A hand-written list of fields, variants or names that generated code also
  carries, where a missed member would cause a bug, with no tripwire test
- A comment that restates the code, or that runs past three lines on a symbol
  that is not public

## Don't report these

- A missing runtime check of an API response, a missing runtime type check of
  input the caller's types cover, or missing client-side validation. Don't
  suggest one as an idiom or for robustness. The exceptions are a value that
  decides a security or permission question, and reading into an error body that
  may not be an object, where that read would otherwise throw, though the fields
  it reads still pass through as-is
- What an application can do to its own process, credentials or telemetry

## This repository's own rules

The generator writes the rest of this file. Rules for reviewing this
repository's hand-written code go in this section, and a change anywhere else in
the file belongs in the generator.

### Report these as Important, as well as functional bugs

- `unwrap`, `expect`, indexing or `panic!` on what the API, the network, a file or
  the environment gives
- JSON from outside the program read with `serde_json::from_*` into a `Value` or
  a caller's type, where `crate::wire` has the reader
- A public struct or enum that cannot gain a field or a variant
- An option passed by position, or a trait method or closure for callers to write
  that has no request or context type to grow in
- A type of another crate in the public API that `CLAUDE.md` does not name and
  that is not behind a Cargo feature
- A future or stream that is not `Send`, or a lock held across an `.await`
- Blocking work, `std::time::Instant` or `tokio::time` where the client's timer
  or `crate::time` serve
- Code outside a feature that names what the feature brings
- A doc block marked `ignore`
- A helper that a `match`, a standard trait or a generated method already covers
- A `From` that can fail or drops data unsaid, or a new `macro_rules!` in `src`
- An error type with a variant that the function cannot return

### Don't report these

- A `_` arm that passes over kinds of block or event that the code has no use for
- `clone` of a `Client` or of a resource handle
- Reading a `serde_json::Value` by key, which gives `null` and does not panic

# Working in this repository

Context for contributors (human or AI) on how this repository is put together, plus the things reviews most often come back to.

## This repository's own rules

The generator writes the rest of this file. Rules about this repository's hand-written code go in this section, and a change anywhere else in the file belongs in the generator.

### Overview

- These rules cover all hand-written parts of the crate.
- Anthropic's client library for the Claude API. Programs import it as `anthropic`.
- `src/helpers/`, `src/platforms/`, `src/credentials/` (but for `cache`), the `custom` modules of `src/dispatch`, `src/error` and `src/telemetry`, `src/lib.md`, `examples/` and `README.md` are hand-written. A helper adds methods to a generated type from its own file, in an `impl` block.
- A file's path is its module's path, but for the stream types in `src/helpers/messages` and their beta aliases in `src/helpers/streams.rs`, which are public in `streaming`. Helpers for what is in beta are under `helpers::beta`. One with a stable twin has the twin's name with `Beta`, as `BetaMessageStream` has. Code that several helpers share is in `src/helpers/internal/`.
- Each cloud platform is a module under `platforms` with its own `Client`, behind a cargo feature. A maintainer lists in the generator's config the methods it supports. Features are additive, and the docs show the feature that each item needs.

### Layout and formatting

- A module that has a folder is `foo/mod.rs`, never `foo.rs` beside `foo/`.
- Imports from one crate are one `use` statement (rustfmt's `imports_granularity = "Crate"`).
- What is inside `json!` is formatted as JSON: `{ "a": 1 }` on one line if it fits, else one key or item on each line.
- No `#[path]`. An `allow(dead_code)` has a reason that says when it can go.

### Names and shapes

- A value is built with `new(required…)` and setters named after the field. `tools([…])` replaces a list, and `add_tool(…)` appends to it.
- Streams (`auto_pager()` and `pages()` too) are read with `try_next().await?`, and are `Stream`s too. Dropping one cancels it.
- A helper that sends one request returns a `Call`.
- A trait that callers implement has methods that return `impl Future + Send`, so that they write `async fn`. Its inputs come in one request or context value, which can gain fields. A trait that only this crate implements is sealed.
- What cannot be right does not compile. A setter is on the struct of a variant, never on the enum, and a state that callers can see is a type or an enum, never a private flag.
- No helper for what Rust can already say: no `as_x()` or `is_x()` for a variant of a union (callers `match`), and `From`, `TryFrom` or `Into` before a name of our own.
- `TryFrom` checks, and `from_raw` is the visible way not to. `From` cannot fail and loses nothing, unless its docs list what it drops. A stable request type and its beta copy have no public conversion.
- A helper does not clean up, guess or repair, unless its docs say so: a reply goes back into a request as it came, and one that does not fit its type is an error.
- A cost is asked for at the call, as with `accumulate()`. What clones or buffers says so in its docs.
- Leave room for the next option. A positional argument is something the call can't do without; a timeout, a limit or a switch is a setter on a builder or on the future. What a caller implements or passes (a trait method, a closure) takes one request or context type of ours that can grow, and returns a type of ours where the answer may grow. No tuples for values that may gain a part, and a `bool` only as the one argument of a setter named after it.
- Stable and beta share one generic type, whose type parameter never has to be written. What cannot be generic is written out twice, a long beta copy in a `beta.rs` beside it. New code does not use a macro for this, and has no `macro_rules!` where plain code will do, because users read it.
- Time comes from `crate::time`, which also works on wasm. Waits come from the client's `AsyncSleep`.

### Errors

- A function returns the narrowest error that it can fail with, without variants that it cannot return: `CallError` if it sends a request, `StreamError` or `BodyError` if it reads a response, `ParseJsonError` if it only parses. All convert into `anthropic::Error`.
- A separate family of failures is an enum that derives `thiserror::Error`, or an opaque `…Error` with `kind()`. It converts into `Error`, as `Other` unless a variant fits.
- A log event names one of the targets in `src/lib.md`. A duration is a number in a field that ends in `_ms`.
- A message may include its cause. `source()` then skips what the message repeats (`error::source_after`), and `Error::downcast_ref` still finds it.
- An error event in a stream is an `ErrorEvent`, which has no `status()`, but `kind()` follows its code or type. This takes the place of the shared rule that such an event never gets the class for a status.

### Docs and examples

- The repo has no guides. How to use the SDK is on its page of the docs site, and what a caller must know about an item is in the item's docs, in a line or two. Every code block compiles, and wrappers are hidden lines.
- Docs, comments and messages are written for two readers: an SDK engineer who knows little Rust, and a Rust engineer who is new to this API. Use full sentences and the standard technical terms (returns, deserialize, symlink, localhost, cancel safe), as the docs of tokio or reqwest do.
- Each public item's docs stand alone, because an editor's hover shows nothing else. Name or link a product term on first use ("message batch", not "the batch"). Repeat a noun where a pronoun could mean two things. Give each case its own sentence, list three or more conditions as bullets, and say what follows from a rule: what fails, and what to do instead.
- One word for one thing: a *response* answers an HTTP request, and a *reply* is the model's message. A *call* covers all its *attempts*. A field is *missing* or *has the wrong type*. The API *rejects* a request, and a *refusal* comes from the model. Write *directory*, *symlink*, *platform*, *supports* and *queued*.
- Examples are few and short, about one for each helper. An example opens with one `//!` sentence and the command that runs it, and has an entry in `Cargo.toml`.
- A new cargo feature gets a row in `src/lib.md`.

### Tests

- Hand-written tests are one binary, `tests/helpers.rs`, with a folder for each subject. A test gets a file of its own only if it sets process-wide state. Shared fakes and fixtures are in `tests/common`.
- A tripwire is a test that fails, never a build of the library that fails. Code treats a generated variant, field or enum value that it doesn't name like an unknown one (`_`, `..`), and `src/helpers/tripwires/mod.rs` checks the lists, or a test named `tripwire_…` beside a list that is private to its module.
- A tripwire that a change of the API can set off is marked `#[ignore]`, so that it doesn't fail a pull request or a branch with an early version of the API. Its name or module contains `tripwire`. `./scripts/tripwires` runs these, and CI runs it on `synced/published` only, so run it yourself when you change a list.

### What a release may change

- The crate follows SemVer as Cargo defines it. New fields, variants and methods are not breaking. Beta items, defaults, retry rules and the minimum Rust version may change in a minor release, and the changelog says so.
- The public API has types of `http`, `http-body`, `bytes`, `serde`, `serde_json` and `futures-core`. A type of any other crate appears only behind a Cargo feature.
- In this repository, `detect-breaking-changes` compiles a use of every public item of the base, hand-written ones too. It misses what a function does: changed defaults and newly rejected inputs. Call those out yourself.
- A value, variant or error code that gains a name silently stops matching `Unknown` or `Other`, so nothing may be readable only through that arm. New information about an error is a new method, or a new field of its variant; an existing kind or variant is never split.
- A trait that callers implement gains only methods with a default body that is safe to fall back on, since existing wrappers do not forward them. A new transport capability goes through `send`.

## Rules every generated repository shares

These rules don't depend on the language. The SDKs for this API in other languages carry the same text.

### Generated and hand-written code

- Most of this repository is generated from the OpenAPI spec, and hand-written code sits on top. Generated files carry no marker comment, and hand-written methods, imports, and whole blocks sit inside many of them. So a file's location doesn't tell you who owns a given line.
- Check whether a line is generated before you change it. A commit the generator produced carries a `Stainless-Generated-From: <sha>` trailer, and a hand-written commit has none. The SHA is the generator's own output for that commit, with no hand-written code in it. Find the latest one with `git log -1 --grep='^Stainless-Generated-From: ' --format='%(trailers:key=Stainless-Generated-From,valueonly)'`, fetch it with `git fetch origin <sha>`, and diff a file against it with `git diff <sha> -- <path>`. Lines that appear only on your side are hand-written. If the line you want to change is in the generated commit, the fix probably belongs in the generator.
- New generator output is merged with hand edits, so an edit to a generated file survives regeneration but can conflict with it. What matters is where the lines go, not how many there are. Changing lines the generator writes, such as a method's parameters or how it builds the request, is likely to conflict the next time the spec changes. Adding lines of your own, such as a new file, a new method, or a block in a method body, is usually fine, even a large one.
- When you resolve a conflict with a codegen push, don't bring back code the generator removed.
- Fix generator-owned behavior in the generator or the spec. If a local patch has to land first, say in the PR that the real fix is upstream. A real response the generated types can't represent (a missing field, an unknown enum member, a nullability mismatch) is a spec bug. Broken generated plumbing (request building, retries, SSE decoding, serialization) is a generator bug.
- The generator also writes `REVIEW.md`, and all of this file except "This repository's own rules".
- The generator writes workflows under `.github/workflows` as well. Avoid editing one, because a change tends to conflict with the next codegen push.
- Don't add a comment that marks code as hand-written or as generated. Remove one from a block you are already editing.
- Don't commit `.stats.yml`, `scripts/mock-spec.json.gz`, or any other file only the generator writes. They conflict with the next codegen push.

### Branches

- PRs target the repository's default branch. In the public repository that is `main`. Elsewhere, don't assume its name (`gh repo view --json defaultBranchRef` shows it).
- Rebase onto the current base before you ask for review. A stale base shows up as unrelated changed files.

### Running the checks

- `./scripts/lint` and `./scripts/test` are what CI runs, so run them before you push.
- It is fine to call the tools behind `./scripts/lint` and `./scripts/test` directly for a quick, targeted check while you work.
- Where `./scripts/mock` exists, `./scripts/test` starts a mock API server on port 4010, unless one is already up or `TEST_API_BASE_URL` is set. The mock server needs Node.
- `./scripts/mock` runs the mock server on its own. It serves `scripts/mock-spec.json.gz` unless you pass a spec path or URL, and `--daemon` runs it in the background.
- Nothing in a default run calls a real endpoint. A test that does is skipped unless an environment variable turns it on.
- Rarely silence a checker. A suppression usually means the code is doing something wrong, so fix the code or its types first. One that stays names its rule and has an obvious reason.

### Design

- Ask how the repository already does it. A new sibling follows the shape of the existing ones. Extend a shared helper rather than writing a copy in a feature's folder.
- Inline a helper that has one caller. When you extract a helper, move every existing caller to it in the same PR.
- Prefer generated types to hand-written copies. Where this language generates constants, use them instead of string literals.
- Prefer code that passes through what it doesn't handle, so that it needs no complete list of generated fields, variants, or names. A list needs a tripwire test (see Tests) only where a missed member would cause a bug, such as a new field dropped quietly.
- Add a cache only for a cost you have measured, and give the number in the PR.
- Type safety comes first. Going around the type system is occasionally necessary, but it is usually a sign that something should be restructured.
- Name things for what they mean, not how they are built.
- Order a file by importance. What a reader came for goes at the top, and small internal helpers go at the bottom.

### Comments and docs

- Write no comment by default. When one is needed, keep it to a line or two that states a non-obvious why. Prefer a clearer name to a comment.
- Never restate the code, narrate its history, record tracked work, or note what another SDK does.
- Public API gets a doc comment. Update it, and any Markdown guide that covers the feature, when the behavior changes.
- Don't add documentation to `README.md`, or links to individual docs pages or to Markdown guides in the repository. Its only documentation link is the one to the docs site, and documentation goes there.
- Check a claim such as "the API rejects X" against the official API docs before you write it in a comment, an error message, or a PR. A third-party page or a bug report isn't a source.

### Tests

- A behavior change comes with a test that fails before it and passes after. Test both sides of a guard, and check that the setup really reaches the path in the test's name.
- Test behavior through the public API with HTTP mocked. For code that shapes a request, assert on the wire request: method, path, headers, and body.
- The generated tests for API methods only check shapes against the mock server. A behavior test for hand-written code goes in a hand-written file.
- Cover every copy of logic that exists more than once.
- Build fixtures from what the server sends. Keep keys and IDs in them obviously fake.
- In a stream fixture, leave out a key the server omits rather than setting it to `null`.
- Cases that differ only in input share one parameterized test.
- A test that changes an environment variable or other process state puts it back.
- A tripwire test asserts no behavior. It compares a hand-written list with the generated type the list was derived from, and fails when the spec changes one without the other. Its failure message or comment names the hand-written code to update.
- The compiler or type checker can be the tripwire. A list that it already checks against the generated type needs no test.
- Tripwires are a stopgap. The goal is for the generator to emit anything that depends on generated output, and each tripwire goes away once it does.

### Commits and pull requests

- Commit subjects and PR titles follow Conventional Commits (`feat(scope):`, `fix(scope):`, `chore`, `docs`). A `!` or a `BREAKING CHANGE:` footer marks the release as breaking (a major version, or a minor one below 1.0). Only a maintainer adds one.
- If `.version-manifest.json` exists, every PR adds a changelog entry or carries the `skip-changelog` label, and CI fails it otherwise. An entry is a new file in `.changelog/`, the directory beside `CHANGELOG.md`, under any name such as `close-socket.md`. Its first line is a Conventional Commits subject such as `fix(client): close the socket on timeout`. What users need beyond that, such as migration notes, goes in a body: a blank line, then any Markdown. A footer in the body has no effect, so only a `!` marks an entry as breaking. Release automation moves the entry into `CHANGELOG.md` when it sets the version, with the body under the subject's line, so don't edit `CHANGELOG.md` by hand. If that manifest doesn't exist, release automation writes `CHANGELOG.md` and the version files from the commit subjects, and a manual edit is overwritten or conflicts with the release PR.
- Either way, release automation writes the version, so don't edit it by hand. Where PRs add entries, a maintainer sets the version of the next release by adding the file `.changelog/version`. It holds one line, a version higher than the current one, such as `2.0.0`. A PR that adds only that file needs no entry.
- Where PRs add entries and `.version-manifest.json` lists several packages, each package has its own `CHANGELOG.md` and `.changelog/`, and a PR adds an entry to every package it changes. A release leaves out a package whose `.changelog/` holds no file, so a change merged with `skip-changelog` ships only once another change has added an entry for that package.
- An entry's type is one of `feat`, `fix`, `perf`, `revert`, `chore`, `docs`, `style`, `refactor` and `build`. `test` and `ci` are hidden commit types, so CI fails a PR whose entry has one, with or without a `!`. Where release automation writes `CHANGELOG.md` from commit subjects, `release-please-config.json` lists the commit types, and a subject with no type doesn't reach the changelog.
- A change users will notice gets a changelog note, even when it fixes a bug, so don't give it a hidden commit type. Rejecting input that used to be accepted is one such change, and so is a different error type.
- Make one logical change per PR. Unrelated fixes, formatting churn, and incidental lockfile changes go elsewhere. Split a large feature into stacked PRs.
- When you replace a PR, close the old one with a link to the new one.
- Port a behavior change to the other SDKs and link the sibling PRs, or say why it is specific to this language.
- A PR description says what was wrong, with a short before and after, what changed, and how you know it works.
- It lists every new public name, parameter, and option. It calls out behavior changes, wire-level changes, breaks in hand-written API, divergence from the other SDKs, and anything you could not verify.
- Update the description when a later commit changes the scope.

## Rules every client library shares

These rules are about the design of a client library. They don't depend on the language either. A helper, below, is hand-written public code built on the generated client.

### Public API and compatibility

- Anything a user can reach without going through a private or internal name is public, documented or not. So new things start private, and are made public on purpose.
- Don't make something public unless users need it. Every public name has to be supported from then on. A helper, constant, or option stays private when only the SDK uses it, even if exposing it would be convenient.
- Runtime behavior is the contract. A runtime change users could depend on is breaking even when no signature changes, and no check sees it.
- With a new feature switched off, nothing changes: the requests, the responses, and the errors are the same as before the feature existed.
- New implicit behavior ships with a way to turn it off.
- A rename or removal keeps the old name as a deprecated alias. A behavior change users could depend on waits for a deprecation cycle or the next breaking release (a major version, or a minor one below 1.0).
- Retiring an option before a breaking release means keeping it working, marking it deprecated the way this language does, and removing it at the next one. Fail when it's passed only if the old behavior can't be honored at all.
- A deprecation names the replacement.
- Don't ship a deprecated alias for something that was never released. Rename it.
- A breaking release is rare and a maintainer's call. A small, technically breaking change doesn't warrant one. Describe the compatibility impact in the PR instead of asking for one.
- Where CI runs `detect-breaking-changes`, it checks the generated tests from a base against your branch. The base is the `breaking-change-baseline` tag when the repository has one, otherwise `main`. Where the repository also keeps a separate branch for the next release, a branch with commits of its own uses the commit where it left that branch instead, so a break that is already there doesn't fail it. If one of the branch's own commits has a `breaking-change-baseline-<name>` tag, that commit is the base. With neither a tag nor `main`, the job skips.
- Where CI runs `detect-breaking-changes`, it misses most breaks in hand-written API, and all changed defaults and newly rejected inputs. Call those out yourself.
- If your PR targets a branch other than the one for the next release and `detect-breaking-changes` fails the same way there, the break comes from that branch.
- Avoid a new runtime dependency unless it's absolutely necessary. An optional integration doesn't add its dependency for users who don't use it.
- Where an optional dependency can be missing at runtime, the code that needs it fails with an error that names the package to install.

### Options

- There is one way to do each thing. Don't add a second option or function that does what an existing one already does.
- An option name can't change after release, so get it reviewed before the helper ships.
- If two settings can contradict each other, look for one setting with more values that removes that state.
- An on/off option accepts both values, so that a caller can turn a client-level setting off for one request.
- The environment never overrides a value the caller set on purpose, unless the caller asks it to.
- The doc comment of an option that has a default says what the default is.

### Requests and responses

- Send what the caller passed. Don't hoist, merge, reorder, default, or drop parts of a request the caller built.
- Let the API validate. It rejects media types, lengths, and formats it doesn't support, and the caller gets an actionable error. A client-side check is for something the API never sees, such as the size of a local file. If the client needs a cap for its own safety, make the cap configurable.
- Parse, don't validate. Leave type checking to the language's type checker, and don't reject a response the SDK could hand to the user. Check a value's type at runtime only where the code can't go on without knowing it, such as an error code that must be a string to dispatch on. Otherwise pass the value along as-is, whether it came from the API, including a model's tool input, or from a caller whose types cover it, even in a language that doesn't enforce types. A clearer error for a value that would fail anyway isn't a reason.
- Before you add a runtime type check, such as `typeof`, `isinstance`, `is_a?`, `respond_to?`, `instanceof`, `is_string`, or a helper that takes an untyped value and narrows it, find what real input reaches it and whether the rest of the SDK checks the same value, and name both in the PR description. Being more idiomatic or more robust isn't a reason, and neither is a review bot's finding.
- The two rules above don't cover a `null` check on an optional value, a value that decides a security or permission question, a tool runner parsing a model's tool input into the tool's declared type, or reading into an error body that may not be an object, where that read would otherwise throw, though the fields it reads still pass through as-is.
- Never fail on data this version doesn't recognize. The API adds enum members, union variants, and fields, and a new one has to flow through the user's process. Handle the cases you know and pass the rest through untouched, above all in streaming and middleware code, where a failure tears down the caller's response.
- A permission or security decision is the exception. It treats an unrecognized value as a denial.
- When API output goes into a new request, carry the raw data across. Rebuilding it from typed properties drops whatever this version doesn't model.
- Don't send `null` for a value you mean to omit. Leave the key out, because the API can treat the two differently.
- An empty list is a real value. Don't treat it as absent.
- A helper never changes a list or map the caller passed. Copy it first.
- A header that holds a list is appended to and de-duplicated, not overwritten.
- A header that holds one value is replaced, not appended to, so that it is never sent twice.
- A retry loop in a helper follows the client's rules: 408, 409, 429, and 5xx are retryable, delays have jitter, and delays are capped.

### Errors

- A failure a caller may want to handle separately has a type or value they can match on, following this SDK's existing error design.
- Reuse the existing error types before you add one. A family of related failures can have its own type.
- Generated code maps a response to an error, by its HTTP status and, where the spec declares error codes, by its code. A code this version doesn't know gets the error for its status. Leave that mapping to it.
- The error for a status or a code is generated from the spec, so don't hand-write one. A new one is a spec change.
- Keep the original error as the cause.
- Error text is actionable. It names the option, where its value came from, and the fix. Each failed check has its own message, with the actual value in it unless that value is a secret.
- Two options that conflict are an error, not a warning. Rejecting an option the SDK used to ignore is a breaking change, so deprecate it first.
- Never tell failures apart by matching the text of an error. That text changes without notice.
- Keep secrets out of errors, logs, and debug output.
- Library code never prints to stdout.

### Library design

- Much of the hand-written logic exists more than once, for example once for each way to send the same request. A fix to one copy goes to the others in the same PR. Sharing the logic through an internal helper beats keeping copies in step.
- Match the other SDKs on behavior: helper and option names, defaults, wire values, retry rules, credential precedence, and environment variables. Take structure, naming style, and API shape from this language. Put a divergence in the PR description, not in a code comment.
- Something presented as immutable can't be changed by the caller. Don't hand out a reference that lets them.
- A helper that makes requests hangs off the resource it belongs to.

### Examples

- An example is a runnable program against a real backend. It uses only the public API, reads credentials and configuration from the environment, and has no debug output or workarounds.
- A new public helper usually comes with an example.

## Rust

### Overview

- `src/resources/` has a handle per resource, with its methods. `src/types/` mirrors it, with each method's params and the models.
- `src/dispatch/` is the one request loop: headers, retries, deadlines, redirects and error mapping. Every method goes through it.
- `src/transport/` is the seam to the HTTP client and the timer. The crate builds without reqwest and tokio, so nothing outside the `reqwest` and `rt-tokio` features names them.
- The version lives in `Cargo.toml` and `Cargo.lock`. A dependency of generated code is changed in the generator. Other features, dependencies and examples are added to `Cargo.toml`, with dependencies sorted by name; then run `./scripts/lock`.

### Build, test, lint

- For a quick check, the tools to call directly are `cargo fmt`, `cargo clippy` and `cargo test`. `./scripts/lint` and `./scripts/test` also run without the default features.
- `tests/resources` needs the mock server. With `SKIP_MOCK_TESTS=true`, its tests return at once and check nothing. Everything else in `tests/` needs nothing running.
- The README's examples compile as doc tests, and so do the ones in doc comments.
- The oldest compiler is `rust-version` in `Cargo.toml`. CI builds with it.

### Public API

- Anything with a public path from the crate root is public. New things start as `pub(crate)`.
- Public structs and enums are `#[non_exhaustive]`, or have private fields, so that a new field, variant or enum value is no break. An enum or a union keeps what it doesn't know in `Unknown` (`Other` where the spec allows any text).
- A reply is checked when it is read, since a plain field can't say that nothing came. For the generated types this takes the place of the shared rule against rejecting a response; helpers add no checks of their own, and a long-running one reads leniently. A field that the spec makes required on a released type goes in `kept_optional`.
- A type that requires two or more values has a `builder()`, which sets each by name, and no `new()`. A type whose only value is a boolean, a date or nullable has no `new()` either. A tagged union that callers send has a function for each variant that takes at most four values, no two of one type, such as `ContentBlockParam::text("Hi")`. The spec's `x-stainless-rust-positional-constructor` makes exceptions. `new()` takes what is required, as `impl Into<…>`, in the spec's order. JSON beside another value is exact. What is optional is a chained setter, which usually takes an `Option` too. A number or boolean that is sent takes its exact type, because `true` converts into a number. A method takes one argument, its params, so that an optional parameter can be added later.
- A public type is `Debug`, and `Clone`, `Send` and `Sync` where it can be. A future that a method returns is `Send`. `src/lib.rs` asserts the ones callers rely on.
- A method takes `impl IntoParams<Params>` and does not clone params that it only reads. One whose body is not JSON, such as an upload, takes `Params` or `impl Into<Params>`.
- Deprecate with `#[deprecated(note = "use …")]`.
- Types from another crate in the public API tie our major version to theirs. Add one only on purpose.

### Errors

- Library code doesn't panic on what the API, the network or the environment gives it.
- A message says what happened in lower case, without a full stop.
- `Debug` and `Display` never show a credential.

### Style notes

- A module with child modules is `foo/mod.rs`, not `foo.rs` beside `foo/`.
- One `use` for each crate, in examples too. `./scripts/format` combines them in code; a plain `cargo fmt` does not.
- `json!` is laid out like JSON: `json!({ "a": 1 })` on one line if it fits, else one key a line. rustfmt leaves it alone.
- In the library, `unsafe` is forbidden and `clippy::pedantic` is on. The crate's exceptions are in `src/lib.rs`, each with its reason. Another `allow` goes on the one item it is for.
- Public items have a doc comment whose first line stands alone, because an editor's hover shows it first. `# Errors` names what can go wrong.
- Doc links are written `` [`Type`] ``, so that rustdoc checks them.
- Examples use `?`, not `unwrap`.
- A value from a set that we know is an enum, not a string that code compares.
- Write a message where it is printed or returned, not in a `const`.

### Tests

- Generated code is tested by generated tests, so a test of it is added in the generator. Hand-written tests are for hand-written code.
- A test of what goes on the wire starts a scripted server from `tests/support` and asserts on the request it got.
- A test that must also run without reqwest uses `transport::mock`: `MockHttpClient` for the answers, and `InstantSleep` for the waits.

## Rules the Claude SDKs share

### Stable and beta

- Stable and beta are parallel copies: the generated types, and the hand-written helpers over them. When you change one, check whether its stable or beta twin needs the same change.
- The ways to create a message are copies too. Behavior added to `create` usually belongs on the streaming, parsing, and tool-runner entry points.

### Headers

- The headers that hold a list are `anthropic-beta` and `x-stainless-helper`, both comma-joined. Merge `x-stainless-helper` through the existing helper.
- A method for a beta API adds that API's `anthropic-beta` value by default, joined with the caller's betas. A helper that needs a beta adds it the same way. It doesn't ask the caller to add it.
- The `x-stainless-helper` values are shared with the other SDKs, and telemetry matches on them, so don't rename one.
- Matching the other SDKs also covers header semantics, model-visible strings, and helper shapes such as the accumulated stream returning the non-streaming `Message`. Where this SDK has them, it covers client-side policies such as the non-streaming `max_tokens`/timeout guard too.

### Errors

- An error body has `error.type`, `error.message`, and `error.details`, and `error.details.error_code` names the specific failure. Every error for an API response exposes all four, whichever class it is.
- An `error` event in a stream arrives after a 200 response, so it never gets the class for a status or a code. Tell those failures apart by the `error.type` in the event.

### Models

- Examples use a current model ID, or the generated constant for one. Bedrock examples use an inference-profile model ID (a `global.` prefix, or a regional one such as `us.`).

### Platform clients

- Protocol translation for a platform (`model` into the URL, `anthropic_version` and `anthropic_beta` into the body) is mapping, not rewriting the request.
- A platform client never sends a first-party credential (`ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN`, a profile) to the platform's host.
- A resource a platform doesn't serve is left off the client's type, or fails with an error that says so.
- The platform clients each resolve credentials and translate requests, so they are copies as well.

### Streaming and tools

- The accumulators copy the `message_delta` fields by hand, and a missed field is dropped quietly, so that list needs a tripwire test. When codegen adds a field, handle it for stable and for beta, then update the tripwire.
- Apply a `message_delta` field only when it is present. An omitted key keeps the earlier value, and a present one replaces it, even an empty list. A `null` usage counter counts as omitted.
- Not every block has deltas. Some arrive complete in `content_block_start` (`redacted_thinking`, server-tool and MCP tool results), others as a placeholder plus one delta (compaction), and new block types keep appearing. So default to passing a whole block through.
- A failure inside a tool isn't an SDK failure. The tool runner sends it to the model as an `is_error` tool result.

## Rules the Claude SDKs and the CLI share

- An unreleased API feature has its own branch, and hand-written work for that feature targets it. Those branches get force-pushed, so rebase with `git rebase --onto <new-base> <old-base-sha>`.

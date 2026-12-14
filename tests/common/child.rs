// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Runs part of a test in a child process that has its own environment variables.

use std::{
    cell::Cell,
    ffi::OsStr,
    panic::Location,
    path::Path,
    process::{Command, exit},
};

use tempfile::TempDir;

/// Set in a child process, to the number and place of the call of [`Child::run`] that it is for.
const CALL: &str = "TEST_CHILD_CALL";
/// A test that was not found, or that ended before its call, exits with 0.
const PASSED: i32 = 42;

thread_local! {
    /// The calls of [`Child::run`] so far. Each test has its own thread.
    static CALLS: Cell<usize> = const { Cell::new(0) };
}

/// Runs `case` in a child process whose environment holds `variables`. See [`Child`].
#[track_caller]
pub fn in_env(variables: &[(&str, &str)], case: impl AsyncFnOnce()) {
    Child::new().envs(variables.iter().copied()).run(case);
}

/// A process that runs the calling test again, up to the end of one call of [`Child::run`]. It has
/// only the variables set here, `PATH`, `SYSTEMROOT` and those of a temporary directory.
/// Only a plain `#[test]` can use it, not a `#[tokio::test]`, and calls cannot be nested.
#[must_use]
pub struct Child {
    command: Command,
    temporary: TempDir,
}

impl Child {
    pub fn new() -> Self {
        let temporary = tempfile::tempdir().unwrap();
        let mut command = Command::new(std::env::current_exe().unwrap());
        command.env_clear();
        for name in ["PATH", "SYSTEMROOT"] {
            if let Some(value) = std::env::var_os(name) {
                command.env(name, value);
            }
        }
        for name in ["TMPDIR", "TMP", "TEMP"] {
            command.env(name, temporary.path());
        }
        Self { command, temporary }
    }

    pub fn env(mut self, name: impl AsRef<OsStr>, value: impl AsRef<OsStr>) -> Self {
        self.command.env(name, value);
        self
    }

    pub fn envs<N: AsRef<OsStr>, V: AsRef<OsStr>>(
        mut self,
        variables: impl IntoIterator<Item = (N, V)>,
    ) -> Self {
        self.command.envs(variables);
        self
    }

    /// Sets a variable to a path in the temporary directory.
    pub fn env_path(self, name: impl AsRef<OsStr>, path: impl AsRef<Path>) -> Self {
        let path = self.temporary.path().join(path);
        self.env(name, path)
    }

    /// Starts the child process through another program, which is given with its arguments.
    pub fn through(mut self, program: &[&str]) -> Self {
        let mut command = Command::new(program[0]);
        command.args(&program[1..]).arg(self.command.get_program());
        command.env_clear();
        for (name, value) in self.command.get_envs() {
            command.env(name, value.unwrap_or_default());
        }
        self.command = command;
        self
    }

    /// Runs `case` in the child process, and panics with its output if it fails.
    #[track_caller]
    pub fn run(mut self, case: impl AsyncFnOnce()) {
        assert!(
            tokio::runtime::Handle::try_current().is_err(),
            "async code cannot start a child, so calls cannot be nested",
        );
        CALLS.set(CALLS.get() + 1);
        let call = format!("{} {}", CALLS.get(), Location::caller());
        if let Ok(wanted) = std::env::var(CALL) {
            if wanted == call {
                let mut runtime = tokio::runtime::Builder::new_current_thread();
                runtime.enable_all().build().unwrap().block_on(case());
                exit(PASSED);
            }
            return;
        }

        let thread = std::thread::current();
        let test = thread.name().expect("a test's thread has its name");
        self.command
            .args([test, "--exact", "--include-ignored", "--nocapture"])
            .env(CALL, call);
        let output = self.command.output().unwrap();
        assert!(
            output.status.code() == Some(PASSED),
            "the child failed ({}):\n{}{}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        );
    }
}

#[test]
fn each_case_has_its_own_environment() {
    for value in ["first", "second"] {
        let child = Child::new().env_path("TEST_FILE", "file");
        child.env("TEST_VALUE", value).run(async || {
            assert_eq!(std::env::var("TEST_VALUE").unwrap(), value);
            // Cargo sets this one for the parent.
            assert_eq!(std::env::var_os("CARGO_MANIFEST_DIR"), None);
            std::fs::write(std::env::var("TEST_FILE").unwrap(), value).unwrap();
        });
    }
    assert_eq!(std::env::var_os("TEST_VALUE"), None);
}

#[test]
#[should_panic(expected = "the child failed")]
fn a_case_that_fails_fails_its_test() {
    in_env(&[], async || panic!("the reason"));
}

#[test]
#[should_panic(expected = "the child failed")]
fn a_nested_call_fails_its_test() {
    in_env(&[], async || in_env(&[], async || {}));
}

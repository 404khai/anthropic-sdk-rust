# Contributing to the Anthropic SDK for Rust

Thank you for your interest in contributing. This document explains the process and what to expect.

## Contributor License Agreement

Before we can accept your contribution, you must sign our [Contributor License Agreement](CLA.md).
The CLA bot will prompt you on your first pull request; sign by replying to the bot's comment.
This is a one-time requirement per contributor.

If you are contributing on behalf of your employer and your employer may have rights in your contribution, your employer should sign our Corporate CLA.
Contact opensource-cla@anthropic.com to arrange this.

## Getting started

### Prerequisites

[Rust](https://rustup.rs) 1.94.1 or later, and a C compiler.
On Linux, you also need pkg-config and the OpenSSL headers (`pkg-config` and `libssl-dev` on Debian and Ubuntu).
The tests need [Node.js](https://nodejs.org).

### Development setup

```sh
./scripts/bootstrap
cargo build
```

### Running tests

```sh
./scripts/test
```

## How to contribute

### Reporting issues

Open an issue on GitHub. When reporting a bug, include steps to reproduce, expected behavior, actual behavior, environment details, and relevant logs or error messages.

### Submitting pull requests

1. Fork the repository and create a branch from `main`.
2. Make your changes, following the code style guidelines below.
3. Add or update tests as appropriate.
4. Update documentation if your change affects public APIs or user-facing behavior.
5. Run the test suite and confirm all tests pass.
6. Open a pull request with a clear description of the change and its motivation.

Add a changelog entry: a new file in `.changelog/`, such as `.changelog/close-socket.md`, with a line such as `fix(client): close the socket on timeout`.

## Code style

We use rustfmt for formatting and Clippy for linting. Run `./scripts/format` and `./scripts/lint` before submitting.

## Review process

All pull requests require review from at least one maintainer before merging.

## Questions

Open an issue on GitHub.

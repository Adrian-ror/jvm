# Contributing to jvm

Thank you for your interest in contributing! This document describes how to get set up and submit changes.

---

## Prerequisites

- [Rust 1.75+](https://rustup.rs/)
- `cargo`, `cargo fmt`, `cargo clippy` (all included with Rust)

---

## Getting Started

```bash
git clone https://github.com/Adrian-ror/jvm.git
cd jvm

# Verify everything builds and passes
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt -- --check
```

---

## Development Workflow

### Run locally

```bash
cargo run -- ls-remote
cargo run -- install 21
cargo run -- use 21
```

### Run tests

```bash
cargo test                   # All tests
cargo test -- --nocapture    # With stdout output
```

### Check code quality

```bash
cargo fmt                    # Auto-format
cargo clippy -- -D warnings  # Lint (warnings are errors)
```

---

## Pull Request Guidelines

1. **Open an issue first** for significant changes so the approach can be discussed.
2. **One PR per feature or fix** — keep changes focused.
3. **All CI checks must pass** — fmt, clippy, and tests on all platforms.
4. **Update `CHANGELOG.md`** — add your change under `[Unreleased]`.
5. **No unsafe code** without a documented justification and prior discussion.

### Branch naming

| Type          | Pattern                        | Example                      |
| ------------- | ------------------------------ | ---------------------------- |
| Feature       | `feat/<short-description>`     | `feat/graalvm-vendor`        |
| Bug fix       | `fix/<short-description>`      | `fix/windows-path-separator` |
| Documentation | `docs/<short-description>`     | `docs/improve-readme`        |
| Refactor      | `refactor/<short-description>` | `refactor/api-module`        |

---

## Project Structure

```
src/
├── main.rs        CLI entry point and argument parsing (clap)
├── commands.rs    One public function per CLI subcommand
├── api.rs         HTTP clients for Adoptium / Corretto / Zulu APIs
├── install.rs     Download, verify, and extract JDK archives
├── config.rs      Paths and persistent JSON config (~/.jvm/)
├── shell.rs       Shell integration script generators
├── arch.rs        Compile-time OS/CPU detection
└── i18n.rs        Locale detection and translated strings
```

---

## Adding a New JDK Vendor

1. Add fetch logic in `src/api.rs` (follow the pattern of `fetch_adoptium_versions`).
2. Wire it into `fetch_available_versions` and `fetch_release`.
3. Add the vendor name to the `--vendor` argument docs in `src/main.rs`.
4. Add integration test coverage in `tests/integration_test.rs`.

---

## Reporting Bugs

Use the [bug report template](https://github.com/Adrian-ror/jvm/issues/new?template=bug_report.yml).
Please include:

- `jvm --version` output
- OS and architecture (`uname -a` on Unix, `systeminfo` on Windows)
- Steps to reproduce
- Expected vs actual behaviour

---

## License

By contributing you agree that your contributions will be licensed under the [MIT License](LICENSE).

# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [Unreleased]

### Added

- Cross-platform cloud installer (`install.sh` / `install.ps1`) — no Rust required
- GitHub Actions CI pipeline (fmt, clippy, tests on Linux/macOS/Windows)
- GitHub Actions release pipeline — builds and publishes binaries for all platforms
- SHA-256 checksum verification in install scripts
- `--vendor` flag on `jvm install` and `jvm ls-remote`

---

## [0.1.0] — 2026-05-27

### Added

- `jvm install <version>` — download and install a JDK (Temurin default)
- `jvm use <version>` — switch the active JDK
- `jvm current` — print the active JDK version
- `jvm ls` — list locally installed JDKs
- `jvm ls-remote [--lts] [--vendor]` — list available JDK versions
- `jvm uninstall <version>` — remove a JDK
- `jvm default <version>` — set the default JDK for new shells
- `jvm which <version>` — print the install path of a JDK
- `jvm init <shell>` — emit shell integration script (bash, zsh, fish, PowerShell)
- Multi-vendor support: Temurin (Adoptium), Corretto (AWS), Zulu (Azul)
- Per-project `.java-version` file support
- Auto shell integration with `JAVA_HOME` / `PATH` configuration
- Internationalization (i18n) framework
- `~/.jvm/config.json` persistent configuration

[Unreleased]: https://github.com/Adrian-ror/jvm/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Adrian-ror/jvm/releases/tag/v0.1.0

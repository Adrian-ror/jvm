<div align="center">

# jvm — Java Version Manager

**A fast, modern JDK version manager written in Rust, inspired by nvm.**

[![CI](https://img.shields.io/github/actions/workflow/status/Adrian-ror/jvm/ci.yml?branch=main&style=flat-square&label=CI)](https://github.com/Adrian-ror/jvm/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Adrian-ror/jvm?style=flat-square&color=brightgreen)](https://github.com/Adrian-ror/jvm/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/Adrian-ror/jvm/total?style=flat-square)](https://github.com/Adrian-ror/jvm/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue?style=flat-square)](LICENSE)
[![Rust 1.75+](https://img.shields.io/badge/rust-1.75%2B-orange?style=flat-square&logo=rust)](https://www.rust-lang.org)

</div>

---

## Install

### Linux / macOS

```bash
curl -fsSL https://raw.githubusercontent.com/Adrian-ror/jvm/main/scripts/install.sh | bash
```

### Windows (PowerShell)

```powershell
irm https://raw.githubusercontent.com/Adrian-ror/jvm/main/scripts/install.ps1 | iex
```

> Restart your terminal after installation, then run `jvm --version` to verify.

---

## Quick Start

```bash
jvm ls-remote            # List available JDK versions
jvm install 21           # Install JDK 21 (Temurin)
jvm use 21               # Switch to JDK 21
jvm current              # Show active JDK
```

---

## Features

| Feature                       | Description                                           |
| ----------------------------- | ----------------------------------------------------- |
| ⚡ **Instant**                | Written in Rust — sub-millisecond startup time        |
| 📦 **Multi-vendor**           | Temurin (Adoptium), Corretto (AWS), Zulu (Azul)       |
| 🖥️ **Cross-platform**         | Linux (x64, arm64), macOS (x64, arm64), Windows (x64) |
| 🔀 **Per-project versions**   | `.java-version` file support (like `.nvmrc`)          |
| 🔒 **Checksum verified**      | SHA-256 verification on every download                |
| 🌐 **Auto shell integration** | bash, zsh, fish, PowerShell                           |

---

## Commands

```
jvm ls-remote [--lts] [--vendor <name>]   List available JDK versions for download
jvm install <version> [--vendor <name>]   Install a JDK version
jvm use <version>                          Switch to an installed JDK
jvm current                                Show the active JDK version
jvm ls                                     List all installed JDK versions
jvm default <version>                      Set the default JDK for new shells
jvm which <version>                        Print the install path of a JDK
jvm uninstall <version>                    Remove an installed JDK
jvm init <shell>                           Print shell integration script
```

### Supported Vendors

| Flag                  | Vendor                                              | Description                     |
| --------------------- | --------------------------------------------------- | ------------------------------- |
| `temurin` _(default)_ | [Eclipse Adoptium](https://adoptium.net)            | Community TCK-certified OpenJDK |
| `corretto`            | [Amazon Corretto](https://aws.amazon.com/corretto/) | AWS production-grade OpenJDK    |
| `zulu`                | [Azul Zulu](https://www.azul.com/downloads/)        | Azul's OpenJDK distribution     |

---

## Shell Integration

Add the jvm hook to your shell for automatic version switching based on `.java-version` files:

```bash
# bash
jvm init bash >> ~/.bashrc && exec $SHELL

# zsh
jvm init zsh >> ~/.zshrc && exec $SHELL

# fish
jvm init fish >> ~/.config/fish/config.fish

# PowerShell
jvm init powershell >> $PROFILE
```

Place a `.java-version` file in any project directory:

```bash
echo "21" > .java-version
cd my-java-project   # jvm automatically activates JDK 21
```

---

## Environment Variables

| Variable          | Description                                   | Default      |
| ----------------- | --------------------------------------------- | ------------ |
| `JVM_INSTALL_DIR` | Override the jvm binary install location      | `~/.jvm/bin` |
| `JVM_VERSION`     | Pin the cloud installer to a specific release | latest       |
| `JAVA_HOME`       | Set automatically when running `jvm use`      | —            |

---

## Building from Source

Requires [Rust 1.75+](https://rustup.rs/).

```bash
git clone https://github.com/Adrian-ror/jvm.git
cd jvm
cargo build --release
./target/release/jvm --version
```

---

## Project Layout

```
jvm/
├── .github/
│   ├── workflows/        # CI and release pipelines
│   └── ISSUE_TEMPLATE/   # Bug report & feature request templates
├── src/
│   ├── main.rs           # CLI entry point
│   ├── commands.rs       # Command handlers
│   ├── config.rs         # Configuration & paths
│   ├── api.rs            # JDK vendor API clients
│   ├── install.rs        # Download & extract logic
│   ├── shell.rs          # Shell integration scripts
│   ├── arch.rs           # OS/CPU detection
│   └── i18n.rs           # Localization
├── scripts/
│   ├── install.sh        # Linux/macOS cloud installer
│   └── install.ps1       # Windows cloud installer
├── docs/
│   ├── ARCHITECTURE.md
│   ├── INSTALLATION.md
│   └── TECHNICAL.md
├── tests/
│   └── integration_test.rs
├── Cargo.toml
└── LICENSE
```

---

## Documentation

- [Installation Guide](docs/INSTALLATION.md) — Setup & troubleshooting
- [Architecture](docs/ARCHITECTURE.md) — Code structure & design decisions
- [Technical Reference](docs/TECHNICAL.md) — Module documentation
- [Changelog](CHANGELOG.md) — Release history
- [Contributing](CONTRIBUTING.md) — How to contribute

---

## Alternatives

| Tool                                     | Language | Focus                                      |
| ---------------------------------------- | -------- | ------------------------------------------ |
| [sdkman](https://sdkman.io/)             | bash     | JVM ecosystem (Java, Kotlin, Groovy…)      |
| [jabba](https://github.com/shyiko/jabba) | Go       | Java version manager                       |
| [jenv](https://www.jenv.be/)             | bash     | Switch between existing Java installations |
| **jvm**                                  | **Rust** | **Fast, modern, install + switch**         |

---

## Support

- 🐛 [Report a bug](https://github.com/Adrian-ror/jvm/issues/new?template=bug_report.yml)
- 💡 [Request a feature](https://github.com/Adrian-ror/jvm/issues/new?template=feature_request.yml)
- 💬 [Discussions](https://github.com/Adrian-ror/jvm/discussions)

---

## License

[MIT](LICENSE) © [Adrian-ror](https://github.com/Adrian-ror)

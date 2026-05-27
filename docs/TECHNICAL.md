# Technical Architecture

## Overview

jvm is built with Rust using a modular architecture that separates concerns clearly:

```
┌─────────────────────────────────────────────────────────┐
│                      main.rs                             │
│             (CLI entry point & argument parsing)         │
└──────────────────────┬──────────────────────────────────┘
                       │
                       ▼
        ┌──────────────────────────────┐
        │      commands.rs             │
        │  (Command implementations)   │
        └──────┬──────────┬──────┬─────┘
               │          │      │
       ┌───────▼──┐ ┌────▼──┐ ┌─▼──────┐
       │ api.rs   │ │arch.rs│ │config.rs
       │ (Fetch) │ │       │ │(Mgmt)
       └───────┬──┘ └────┬──┘ └─┬──────┘
               │         │      │
       ┌───────▼─────────▼──────▼──┐
       │   install.rs             │
       │  (Download & Extract)     │
       └─────────┬─────────────────┘
                 │
       ┌─────────▼────────┐
       │    shell.rs      │
       │   (Integration)  │
       └──────────────────┘
```

## Module Descriptions

### `main.rs` (50 lines)

**Purpose**: CLI entry point using clap for argument parsing

**Responsibilities**:

- Define CLI structure with subcommands
- Parse command-line arguments
- Dispatch to appropriate command handler
- Manage async runtime with tokio

**Dependencies**: clap, tokio, console, anyhow

**Key Functions**:

- `main()` - Entry point with async support
- `dispatch()` - Route commands to handlers

### `commands.rs` (350 lines)

**Purpose**: Implement all user-facing commands

**Commands**:

- `install <version>` - Download and install a JDK
- `use <version>` - Switch active JDK
- `current` - Show active version
- `ls` / `list` - List installed versions
- `ls-remote` - Show available versions
- `uninstall <version>` - Remove a version
- `default <version>` - Set default version
- `which <version>` - Show installation path
- `init <shell>` - Generate shell integration

**Key Functions**:

- `install()` - Download and extract JDK
- `use_version()` - Activate a version
- `list()` - Show installed versions
- `list_remote()` - Show available versions
- `resolve_local()` - Resolve version aliases

### `config.rs` (80 lines)

**Purpose**: Configuration file management and directory paths

**Directories**:

- `~/.jvm/` - Root installation directory
- `~/.jvm/bin/` - Executable binary location
- `~/.jvm/versions/` - Installed JDK versions
- `~/.jvm/current` - Symlink to active version
- `~/.jvm/config.json` - Configuration file

**Key Structs**:

- `Config` - Persistent user configuration

**Key Functions**:

- `jvm_dir()` - Get jvm root directory
- `versions_dir()` - Get versions directory
- `version_dir(version)` - Get path for specific version
- `current_link()` - Get symlink path
- `config_file()` - Get config file path

### `api.rs` (400 lines)

**Purpose**: Fetch JDK metadata and download URLs from vendors

**Supported Vendors**:

1. **Adoptium/Temurin** - Official Eclipse Adoptium
   - Uses Adoptium API v3
   - Supports x64, aarch64, x32
   - Available on Linux, macOS, Windows

2. **AWS Corretto** - Amazon's OpenJDK distribution
   - Uses GitHub releases API
   - LTS versions only
   - Precompiled for common platforms

3. **Azul Zulu** - Azul's OpenJDK distribution
   - Uses Azul API
   - Community and commercial versions
   - Wide platform support

**Key Functions**:

- `fetch_release()` - Get download info for specific version
- `fetch_available_versions()` - List available versions
- `fetch_adoptium_versions()` - Query Adoptium API
- `fetch_corretto_versions()` - Query Corretto (GitHub)
- `fetch_zulu_versions()` - Query Zulu API

**Data Structures**:

- `ReleaseInfo` - Complete release metadata
- `VersionData` - Semantic version information
- `Binary` - Binary package info
- `Package` - Download URL and size
- `RemoteVersion` - Summary for `ls-remote`

### `install.rs` (200 lines)

**Purpose**: Download and extract JDK packages

**Archive Formats**:

- `.tar.gz` - Unix/Linux/macOS
- `.zip` - Windows

**Key Functions**:

- `download_and_extract()` - Main download and extract logic
- `set_current()` - Update symlink to active version
- `extract_tar_gz()` - Decompress tar.gz
- `extract_zip()` - Decompress zip
- `find_single_dir()` - Locate JDK root in archive

**Features**:

- Progress bar with indicatif
- Streaming download with reqwest
- Cross-platform symlink/junction handling
- Automatic cleanup of temp files

### `arch.rs` (40 lines)

**Purpose**: Detect platform and map to API identifiers

**Platform Detection**:

- OS: linux, mac, windows
- Architecture: x64, aarch64, x32

**Key Structs**:

- `Platform` - Contains OS and architecture info

**Key Functions**:

- `Platform::detect()` - Auto-detect current platform
- `detect_os()` - Get OS identifier
- `detect_arch()` - Get CPU architecture

### `shell.rs` (100 lines)

**Purpose**: Generate shell integration scripts

**Supported Shells**:

1. **bash / zsh** - POSIX shells
   - Uses `PROMPT_COMMAND` (bash) or `chpwd` hook (zsh)
   - Auto-switches on directory change
   - Supports `.java-version` files

2. **fish** - Modern shell
   - Uses `fish_add_path` for PATH management
   - Event-based directory change detection

3. **PowerShell** - Windows shell
   - Hooks into prompt function
   - Supports Windows-style paths

**Key Functions**:

- `integration_script()` - Generate shell code
- `bash_zsh_script()` - Bash/Zsh integration
- `fish_script()` - Fish integration
- `powershell_script()` - PowerShell integration

### `i18n.rs` (100 lines)

**Purpose**: Internationalization support

**Languages**:

- English (En) - Default
- Spanish (Es) - Fallback to English for missing keys

**System Locale Detection**:

- Reads `LANG` or `LC_ALL` environment variables
- Auto-selects appropriate language
- Falls back to English if detection fails

**Key Structs**:

- `I18n` - Translation context
- `Lang` - Supported languages
- `StringTable` - Internal translation storage

**Key Functions**:

- `I18n::detect()` - Auto-detect system language
- `I18n::t()` - Get translated string

### `lib.rs` (25 lines)

**Purpose**: Expose public API for library usage

**Exports**:

- All modules as public
- Version information
- Public function `version()`

**Usage**:

```rust
use jvm::{api, arch, commands, config, i18n};
```

## Data Flow

### Install Command Flow

```
User: jvm install 21
  ↓
commands::install("21", "temurin", i18n)
  ↓
api::fetch_release("21", &Platform)
  ├─ Detect platform (Linux/macOS/Windows, x64/aarch64)
  ├─ Query Adoptium API for version 21
  └─ Return download URL + metadata
  ↓
install::download_and_extract(&package, "21")
  ├─ Create temp directory
  ├─ Download with progress bar
  ├─ Extract archive (.tar.gz or .zip)
  ├─ Move to ~/.jvm/versions/21
  └─ Return path
  ↓
Success: Print confirmation message
```

### Use Command Flow

```
User: jvm use 21
  ↓
commands::use_version("21", i18n)
  ├─ Check if version 21 is installed
  └─ Fail if not found
  ↓
install::set_current(&version_path)
  ├─ Remove old symlink
  ├─ Create new symlink (Unix) or junction (Windows)
  └─ Update PATH in shell
  ↓
shell::integration_script() (optional)
  ├─ Generate shell code
  ├─ User adds to .bashrc/.zshrc
  └─ Auto-switch on cd
```

## Error Handling

Uses `anyhow::Result<T>` throughout for ergonomic error handling:

```rust
pub async fn install(version: &str) -> Result<()> {
    let pkg = api::fetch_release(version, &platform)
        .with_context(|| format!("Cannot find version '{}'", version))?;

    install::download_and_extract(&pkg)
        .context("Installation failed")?;

    Ok(())
}
```

**Error Contexts**:

- Network errors → API failure messages
- File system errors → Path-specific messages
- Configuration errors → Config file issues
- Extraction errors → Archive extraction failures

## Dependencies

| Crate                    | Version | Purpose                        |
| ------------------------ | ------- | ------------------------------ |
| `clap`                   | 4       | CLI argument parsing           |
| `tokio`                  | 1       | Async runtime                  |
| `reqwest`                | 0.12    | Async HTTP client              |
| `serde`                  | 1       | Serialization                  |
| `anyhow`                 | 1       | Error handling                 |
| `thiserror`              | 1       | Custom error types             |
| `indicatif`              | 0.17    | Progress bars                  |
| `console`                | 0.15    | Terminal styling               |
| `tar` / `zip` / `flate2` | latest  | Archive extraction             |
| `dirs`                   | 5       | Cross-platform paths           |
| `sys-locale`             | 0.3     | Locale detection               |
| `fs_extra`               | 1       | Cross-platform file operations |
| `tempfile`               | 3       | Temporary files                |
| `semver`                 | 1       | Version parsing                |
| `futures-util`           | 0.3     | Async utilities                |
| `junction`               | 1       | Windows junctions              |

## Compilation

**Debug Build** (fast, for development):

```bash
cargo build
# Output: target/debug/jvm
# Size: ~30MB
```

**Release Build** (optimized):

```bash
cargo build --release
# Output: target/release/jvm
# Size: ~5MB (with optimizations)
```

**Optimizations** (rustfmt.toml + Cargo.toml [profile.release]):

- `opt-level = "z"` - Optimize for size
- `lto = true` - Link-time optimization
- `codegen-units = 1` - Better optimization
- `strip = true` - Strip debug symbols
- `panic = "abort"` - Smaller panic handling

## Extending jvm

### Adding a New Vendor

1. **Add to `api.rs`**:

   ```rust
   async fn fetch_newvendor_versions() -> Result<Vec<RemoteVersion>> {
       // Query API, parse response, return versions
   }
   ```

2. **Update `fetch_available_versions()`** to call new vendor

3. **Test with**:
   ```bash
   cargo run -- ls-remote --vendor newvendor
   ```

### Adding a New Shell

1. **Update `shell.rs`**:

   ```rust
   "newshell" => Some(newshell_script(&current_str))

   fn newshell_script(current: &str) -> String {
       // Generate shell-specific integration code
   }
   ```

2. **Test with**:
   ```bash
   cargo run -- init newshell
   ```

### Adding i18n for New Language

1. **Add language enum in `i18n.rs`**:

   ```rust
   pub enum Lang {
       En, Es, Fr, // Add new language
   }
   ```

2. **Add translation table**:

   ```rust
   static FR: StringTable = StringTable(&[
       ("run_help", "Exécutez..."),
       // ... translations
   ]);
   ```

3. **Update detection**:
   ```rust
   let lang = if locale.starts_with("fr") {
       Lang::Fr
   } else { ... }
   ```

## Performance

- **Binary size**: ~5MB (stripped, optimized)
- **Startup time**: <100ms
- **Download speed**: Limited by network, shows progress
- **Extraction speed**: Typically <30s for JDK

## Testing

**Run all tests**:

```bash
cargo test
```

**Run with output**:

```bash
cargo test -- --nocapture
```

**Test specific module**:

```bash
cargo test api::
```

**Integration tests** are in `tests/integration_test.rs`

---

See also: [Installation Guide](INSTALLATION.md) | [Contributing](../CONTRIBUTING.md)

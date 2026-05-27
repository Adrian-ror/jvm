# Architecture

## Project Structure

```
jvm/
├── src/
│   ├── main.rs           # CLI entry point & argument parsing
│   ├── commands.rs       # Command implementations
│   ├── config.rs         # Configuration management
│   ├── api.rs            # JDK API client (download URLs, versions)
│   ├── install.rs        # Installation logic (download, extract, symlink)
│   ├── shell.rs          # Shell integration (shims, completion)
│   ├── arch.rs           # Architecture detection (OS, CPU)
│   └── i18n.rs           # Internationalization (not implemented yet)
├── docs/                 # Documentation
├── scripts/              # Installation & helper scripts
├── .github/workflows/    # CI/CD pipelines
├── Cargo.toml            # Dependencies & metadata
└── LICENSE               # MIT License
```

## Module Overview

### `main.rs`

- CLI definition using `clap`
- Argument parsing
- Top-level command routing

### `commands.rs`

- Implementations of all commands:
  - `install <version>` - Download & install JDK
  - `use <version>` - Switch active JDK
  - `default <version>` - Set default version
  - `list` - Show installed versions
  - `list-remote` - Show available versions
  - `current` - Show active version
  - `uninstall <version>` - Remove version

### `config.rs`

- Configuration file management (`~/.config/jvm/config.toml`)
- User preferences (default JDK version, cache settings)
- Directory paths (`JAVA_HOME`, installation directory)

### `api.rs`

- HTTP client for fetching JDK metadata
- Sources: Temurin, Adoptium, etc.
- Version resolution and release discovery

### `install.rs`

- Download logic (with progress bars)
- Archive extraction (tar.gz, zip)
- Symlink management
- Permission handling

### `shell.rs`

- Shell initialization (`jvm init bash|zsh|fish|powershell`)
- Environment variable setup
- Completion script generation

### `arch.rs`

- OS detection (Linux, macOS, Windows)
- CPU architecture (x86_64, aarch64, etc.)
- Target triple generation

### `i18n.rs`

- Localization strings
- Error messages in multiple languages
- (Not fully implemented yet)

## Execution Flow

```
User Input
    ↓
main.rs (parse args)
    ↓
commands.rs (match command)
    ├─→ install → api.rs → install.rs → shell.rs
    ├─→ use → config.rs → shell.rs
    ├─→ list → config.rs (read versions)
    ├─→ list-remote → api.rs (fetch versions)
    ├─→ current → shell.rs (read JAVA_HOME)
    ├─→ default → config.rs (write config)
    └─→ uninstall → install.rs (remove files)
    ↓
Output / Side Effects
```

## Key Design Decisions

### Async Runtime (Tokio)

- Non-blocking downloads and system operations
- Efficient resource usage
- Future-proof for concurrent operations

### Archive Handling

- Supports `.tar.gz` (Unix) and `.zip` (Windows)
- Automatic detection based on file extension
- Streaming extraction for large files

### Platform Abstraction

- Conditional compilation for Windows-specific code
- Cross-platform path handling using `dirs` crate
- Consistent API across OS boundaries

### Dependency Minimization

- Uses standard library where possible
- Well-maintained, audited dependencies
- Optimized release build (LTO, strip symbols)

## Dependencies

| Crate              | Version | Purpose                     |
| ------------------ | ------- | --------------------------- |
| clap               | 4       | CLI argument parsing        |
| reqwest            | 0.12    | HTTP client (async)         |
| tokio              | 1       | Async runtime               |
| serde / serde_json | 1       | Configuration serialization |
| indicatif          | 0.17    | Progress bars               |
| console            | 0.15    | Terminal styling            |
| flate2, tar, zip   | latest  | Archive extraction          |
| dirs               | 5       | Cross-platform paths        |
| anyhow, thiserror  | 1       | Error handling              |
| semver             | 1       | Version parsing             |
| sys-locale         | 0.3     | System locale detection     |

## Build Profiles

### Debug

```
cargo build
```

- Faster compilation
- No optimizations
- Symbols included
- Useful for development

### Release

```
cargo build --release
```

- Optimized for size (`opt-level = "z"`)
- Link-time optimization (LTO)
- Debug symbols stripped
- Binary is ~10MB smaller
- Single compilation unit

## Performance Considerations

- **Async downloads**: Non-blocking concurrent JDK downloads
- **Lazy loading**: Version lists fetched on-demand
- **Caching**: Local cache of version information
- **Parallel extraction**: Future opportunity for concurrent file extraction

## Error Handling

- Uses `anyhow` for context-rich errors
- `thiserror` for custom error types
- User-friendly error messages
- Proper exit codes for CI/CD integration

## Testing Strategy

Currently minimal, but future tests should cover:

- Version resolution logic
- Archive extraction
- Configuration parsing
- Cross-platform path handling
- Shell initialization scripts

---

See also: [Installation Guide](INSTALLATION.md) | [Contributing](../CONTRIBUTING.md)

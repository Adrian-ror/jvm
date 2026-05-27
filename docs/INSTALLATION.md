# Installation Guide

## Quick Start

### Prerequisites

Ensure **Rust** is installed:

```bash
rustc --version
cargo --version
```

If not, install from [rustup.rs](https://rustup.rs/).

### Install from Source

**Linux / macOS:**

```bash
git clone https://github.com/yourname/jvm.git
cd jvm
./scripts/install.sh
```

**Windows (PowerShell):**

```powershell
git clone https://github.com/yourname/jvm.git
cd jvm
.\scripts\install.ps1
```

The installer will:

- ✅ Compile the project
- ✅ Install to `~/.jvm/bin` (Unix) or `%USERPROFILE%\.jvm\bin` (Windows)
- ✅ Add to PATH automatically
- ✅ Test the installation

**Reload your shell:**

```bash
exec $SHELL  # or open a new terminal
```

## Installation Flow

### Step-by-Step Process

```
Rust Check → Clone/Enter → Compile → Create Dir → Copy Binary → Update PATH → Reload
```

### Directory Structure After Installation

**Linux / macOS:**

```
$HOME
└── .jvm/
    ├── bin/
    │   └── jvm              ← Executable
    └── versions/
        ├── java-21-temurin/
        ├── java-17-temurin/
        └── java-11-temurin/
```

**Windows:**

```
%USERPROFILE%
└── .jvm\
    ├── bin\
    │   └── jvm.exe          ← Executable
    └── versions\
        ├── java-21-temurin\
        ├── java-17-temurin\
        └── java-11-temurin\
```

## Installation Details

### Default Locations

- **Linux / macOS**: `~/.jvm/bin/jvm`
- **Windows**: `%USERPROFILE%\.jvm\bin\jvm.exe`

### Custom Location

Use `JVM_INSTALL_DIR` environment variable:

```bash
# Unix
JVM_INSTALL_DIR=$HOME/custom/path ./scripts/install.sh

# Windows
$env:JVM_INSTALL_DIR = "C:\Custom\Path"
.\scripts\install.ps1
```

### What Gets Installed

```
~/.jvm/
├── bin/
│   └── jvm              # Executable binary
└── versions/            # JDK installations
    └── java-*/
```

## Manual Installation

If the script fails:

```bash
# 1. Build
cargo build --release

# 2. Install
mkdir -p ~/.jvm/bin
cp target/release/jvm ~/.jvm/bin/

# 3. Update PATH (add to ~/.bashrc, ~/.zshrc, or ~/.config/fish/config.fish)
export PATH="$HOME/.jvm/bin:$PATH"

# 4. Reload
exec $SHELL
```

## Verify Installation

```bash
jvm --version
jvm --help
```

## Troubleshooting

| Problem                  | Solution                                          |
| ------------------------ | ------------------------------------------------- |
| `jvm: command not found` | Open a **new terminal** or run `source ~/.bashrc` |
| `Rust not found`         | Install from [rustup.rs](https://rustup.rs/)      |
| Build fails              | Run `rustup update` and try again                 |
| Permission denied        | Run `chmod +x scripts/install.sh`                 |

## Update

Simply re-run the installer:

```bash
cd /path/to/jvm
./scripts/install.sh  # or .\scripts\install.ps1
```

## Uninstall

**Unix:**

```bash
rm -rf ~/.jvm
# Remove PATH entry from ~/.bashrc, ~/.zshrc, or ~/.config/fish/config.fish
```

**Windows:**

```powershell
Remove-Item -Path "$env:USERPROFILE\.jvm" -Recurse -Force
# Remove from PATH via Settings > Environment Variables
```

## Development Build

For local development without installation:

```bash
cargo build        # Debug build
cargo run -- --help

# Or release build
cargo build --release
./target/release/jvm --help
```

## See Also

- [Architecture](ARCHITECTURE.md)
- [Contributing](../CONTRIBUTING.md)

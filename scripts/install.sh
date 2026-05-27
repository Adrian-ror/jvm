#!/usr/bin/env bash
# jvm — Java Version Manager
# Cloud installer for Linux and macOS
#
# Downloads a pre-built binary from GitHub Releases — no Rust required.
#
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/Adrian-ror/jvm/main/scripts/install.sh | bash
#
# Environment variables:
#   JVM_INSTALL_DIR   Override install directory (default: ~/.jvm/bin)
#   JVM_VERSION       Install a specific version (default: latest)
#   JVM_SKIP_TEST     Skip post-install verification (default: false)
#
set -euo pipefail

# ── Configuration ─────────────────────────────────────────────────────────────

GITHUB_REPO="Adrian-ror/jvm"
BIN_NAME="jvm"
INSTALL_DIR="${JVM_INSTALL_DIR:-$HOME/.jvm/bin}"
VERSION="${JVM_VERSION:-}"
SKIP_TEST="${JVM_SKIP_TEST:-false}"

# ── Colors ────────────────────────────────────────────────────────────────────

RED='\033[0;31m'; GREEN='\033[0;32m'; YELLOW='\033[1;33m'
CYAN='\033[0;36m'; BOLD='\033[1m'; NC='\033[0m'

log_info()    { echo -e "${CYAN}→${NC} $1"; }
log_success() { echo -e "  ${GREEN}✓${NC} $1"; }
log_warn()    { echo -e "  ${YELLOW}⚠${NC} $1"; }
log_error()   { echo -e "  ${RED}✗${NC} $1" >&2; exit 1; }

# ── Dependency checks ─────────────────────────────────────────────────────────

for dep in curl tar; do
  if ! command -v "$dep" &>/dev/null; then
    log_error "Required command not found: $dep"
  fi
done

# ── Detect platform ───────────────────────────────────────────────────────────

log_info "Detecting platform…"

case "$(uname -s)" in
  Linux*)  OS="linux"  ;;
  Darwin*) OS="darwin" ;;
  *)       log_error "Unsupported OS: $(uname -s)" ;;
esac

case "$(uname -m)" in
  x86_64|amd64)  ARCH="x86_64" ;;
  aarch64|arm64) ARCH="aarch64" ;;
  *)             log_error "Unsupported architecture: $(uname -m)" ;;
esac

if [[ "$OS" == "linux" ]]; then
  TARGET="${ARCH}-unknown-linux-gnu"
else
  TARGET="${ARCH}-apple-darwin"
fi

log_success "${OS} / ${ARCH} → ${TARGET}"

# ── Resolve version ───────────────────────────────────────────────────────────

if [[ -z "$VERSION" ]]; then
  log_info "Fetching latest release from GitHub…"
  VERSION=$(curl -fsSL "https://api.github.com/repos/${GITHUB_REPO}/releases/latest" \
    | grep '"tag_name"' \
    | sed 's/.*"tag_name": *"\([^"]*\)".*/\1/')
  if [[ -z "$VERSION" ]]; then
    log_error "Could not determine latest version. Set JVM_VERSION=v0.1.0 to override."
  fi
fi

log_success "Version: ${VERSION}"

# ── Download ──────────────────────────────────────────────────────────────────

ARCHIVE="${BIN_NAME}-${VERSION}-${TARGET}.tar.gz"
BASE_URL="https://github.com/${GITHUB_REPO}/releases/download/${VERSION}"

log_info "Downloading ${ARCHIVE}…"

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

curl -fsSL --retry 3 --retry-delay 2 \
  "${BASE_URL}/${ARCHIVE}" \
  -o "${TMP_DIR}/${ARCHIVE}"

# ── Verify checksum ───────────────────────────────────────────────────────────

if curl -fsSL --retry 3 \
    "${BASE_URL}/${ARCHIVE}.sha256" \
    -o "${TMP_DIR}/${ARCHIVE}.sha256" 2>/dev/null; then
  log_info "Verifying SHA-256 checksum…"
  (cd "$TMP_DIR" && sha256sum -c "${ARCHIVE}.sha256" --quiet)
  log_success "Checksum OK"
else
  log_warn "No checksum file found — skipping verification"
fi

# ── Extract ───────────────────────────────────────────────────────────────────

tar -xzf "${TMP_DIR}/${ARCHIVE}" -C "$TMP_DIR"
BIN="${TMP_DIR}/${BIN_NAME}"

if [[ ! -f "$BIN" ]]; then
  log_error "Binary not found in archive (expected: ${BIN_NAME})"
fi
chmod +x "$BIN"

# ── Install ───────────────────────────────────────────────────────────────────

log_info "Installing to ${INSTALL_DIR}…"
mkdir -p "$INSTALL_DIR"
cp "$BIN" "${INSTALL_DIR}/${BIN_NAME}"
log_success "Installed: ${INSTALL_DIR}/${BIN_NAME}"

# ── Configure shell ───────────────────────────────────────────────────────────

SHELL_NAME="$(basename "${SHELL:-bash}")"
case "$SHELL_NAME" in
  zsh)  SHELL_RC="${HOME}/.zshrc" ;;
  fish) SHELL_RC="${HOME}/.config/fish/config.fish" ;;
  *)    SHELL_RC="${HOME}/.bashrc" ;;
esac

if echo "$PATH" | grep -q "$INSTALL_DIR"; then
  log_success "Already in PATH"
else
  if [[ "$SHELL_NAME" == "fish" ]]; then
    PATH_LINE="fish_add_user_paths ${INSTALL_DIR}"
  else
    PATH_LINE="export PATH=\"\$PATH:${INSTALL_DIR}\""
  fi

  if ! grep -qF "$INSTALL_DIR" "$SHELL_RC" 2>/dev/null; then
    mkdir -p "$(dirname "$SHELL_RC")"
    {
      printf '\n'
      printf '# jvm — Java Version Manager\n'
      printf '%s\n' "$PATH_LINE"
    } >> "$SHELL_RC"
    log_success "PATH configured in ${SHELL_RC}"
  fi

  export PATH="$PATH:$INSTALL_DIR"
fi

# ── Verify ────────────────────────────────────────────────────────────────────

if [[ "$SKIP_TEST" != "true" ]] && command -v "$BIN_NAME" &>/dev/null; then
  INSTALLED_VER="$("$BIN_NAME" --version 2>/dev/null || true)"
  log_success "${INSTALLED_VER}"
fi

# ── Summary ───────────────────────────────────────────────────────────────────

echo ""
echo -e "${BOLD}${GREEN}jvm ${VERSION} installed successfully!${NC}"
echo ""
echo "  Reload your shell:    exec \$SHELL"
echo "  List JDK versions:    jvm ls-remote"
echo "  Install JDK 21:       jvm install 21"
echo "  Switch to JDK 21:     jvm use 21"
echo ""

fi

# ══════════════════════════════════════════════════════════════════════════════
# Verification
# ══════════════════════════════════════════════════════════════════════════════

echo ""
log_info "Verifying installation…"

if [[ "$SKIP_TEST" == "false" ]]; then
  if command -v "$BIN_NAME" &>/dev/null; then
    VERSION="$($BIN_NAME --version 2>/dev/null || echo "unknown")"
    log_success "$VERSION"
  else
    log_warn "jvm not in PATH yet. Reload your shell with: source $SHELL_RC"
  fi
fi

# ══════════════════════════════════════════════════════════════════════════════
# Summary
# ══════════════════════════════════════════════════════════════════════════════

echo ""
echo -e "${GREEN}✓ Installation successful!${NC}"
echo ""
echo "Next steps:"
echo -e "  ${CYAN}1.${NC} Start a new terminal to load the new PATH"
echo -e "  ${CYAN}2.${NC} Run ${GRAY}jvm --help${NC} to see available commands"
echo -e "  ${CYAN}3.${NC} Run ${GRAY}jvm list-remote${NC} to see available JDK versions"
echo ""

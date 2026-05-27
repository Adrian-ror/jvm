#!/usr/bin/env bash
# jvm — Java Version Manager
# Uninstaller for Linux and macOS
#
# Usage:
#   ./scripts/uninstall.sh
#   # or
#   bash <(curl -fsSL https://raw.githubusercontent.com/yourname/jvm/main/scripts/uninstall.sh)
#
set -euo pipefail

BIN_NAME="jvm"
JVM_HOME="${HOME}/.jvm"
JVM_BIN="${JVM_HOME}/bin"

# ── Colors ────────────────────────────────────────────────────────────────────
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

# ── Confirmation ──────────────────────────────────────────────────────────────
echo -e "${CYAN}→ Uninstalling jvm…${NC}"
echo ""
echo -e "This will remove:"
echo -e "  • ${RED}$JVM_HOME${NC} (all JDK installations and configurations)"
echo -e "  • ${RED}jvm${NC} command from PATH"
echo -e "  • Shell integration from ${RED}.bashrc${NC}, ${RED}.zshrc${NC}, ${RED}config.fish${NC}"
echo ""
read -p "Are you sure? (yes/no) " -r CONFIRM

if [[ "$CONFIRM" != "yes" ]]; then
  echo -e "${YELLOW}Uninstall cancelled.${NC}"
  exit 0
fi

# ── Remove jvm directory ──────────────────────────────────────────────────────
if [[ -d "$JVM_HOME" ]]; then
  echo "→ Removing $JVM_HOME…"
  rm -rf "$JVM_HOME"
  echo -e "  ${GREEN}✓ Removed jvm directory${NC}"
else
  echo -e "  ${YELLOW}⚠ jvm directory not found at $JVM_HOME${NC}"
fi

# ── Clean bashrc ──────────────────────────────────────────────────────────────
BASHRC="$HOME/.bashrc"
if [[ -f "$BASHRC" ]]; then
  if grep -q "jvm" "$BASHRC" 2>/dev/null; then
    echo "→ Cleaning $BASHRC…"
    grep -v "jvm" "$BASHRC" > "$BASHRC.tmp" || true
    mv "$BASHRC.tmp" "$BASHRC"
    echo -e "  ${GREEN}✓ Removed jvm integration from .bashrc${NC}"
  fi
fi

# ── Clean zshrc ───────────────────────────────────────────────────────────────
ZSHRC="$HOME/.zshrc"
if [[ -f "$ZSHRC" ]]; then
  if grep -q "jvm" "$ZSHRC" 2>/dev/null; then
    echo "→ Cleaning $ZSHRC…"
    grep -v "jvm" "$ZSHRC" > "$ZSHRC.tmp" || true
    mv "$ZSHRC.tmp" "$ZSHRC"
    echo -e "  ${GREEN}✓ Removed jvm integration from .zshrc${NC}"
  fi
fi

# ── Clean config.fish ─────────────────────────────────────────────────────────
FISH_CONFIG="$HOME/.config/fish/config.fish"
if [[ -f "$FISH_CONFIG" ]]; then
  if grep -q "jvm" "$FISH_CONFIG" 2>/dev/null; then
    echo "→ Cleaning $FISH_CONFIG…"
    grep -v "jvm" "$FISH_CONFIG" > "$FISH_CONFIG.tmp" || true
    mv "$FISH_CONFIG.tmp" "$FISH_CONFIG"
    echo -e "  ${GREEN}✓ Removed jvm integration from config.fish${NC}"
  fi
fi

# ── Summary ───────────────────────────────────────────────────────────────────
echo ""
echo -e "${GREEN}✓ jvm has been successfully uninstalled!${NC}"
echo ""
echo "Note: Start a new terminal to verify the jvm command is no longer available."

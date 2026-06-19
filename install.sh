#!/usr/bin/env bash
#
# install.sh — one-command installer for the "transferable" toolkit.
#
# What this does (safe to run more than once):
#   1. Copies the curated agent "skills" into your AI coding agent's skills folder
#      (Claude Code and/or Codex).
#   2. Makes sure Rust is available, then builds & installs the "wiki" CLI — a small,
#      agent-friendly Wikipedia tool that four of the skills depend on.
#   3. Verifies everything and prints a friendly summary with next steps.
#
# It only talks to the public Wikipedia API. There are NO API keys, tokens, logins,
# or secrets involved anywhere.
#
# Usage:
#   ./install.sh                 # installs skills for Claude Code (the default)
#   ./install.sh claude          # same as above
#   ./install.sh codex           # installs skills for Codex
#   ./install.sh both            # installs for whichever of Claude/Codex you already use
#   SKILLS_DIR=/some/dir ./install.sh   # override the destination skills folder entirely
#
set -euo pipefail

# ---------------------------------------------------------------------------
# Resolve our own location so the script works no matter where it's run from.
# ---------------------------------------------------------------------------
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# ---------------------------------------------------------------------------
# Pretty, sectioned output. Colors auto-disable when not writing to a terminal.
# ---------------------------------------------------------------------------
if [ -t 1 ]; then
  BOLD="$(printf '\033[1m')"; DIM="$(printf '\033[2m')"; RESET="$(printf '\033[0m')"
  BLUE="$(printf '\033[34m')"; GREEN="$(printf '\033[32m')"
  YELLOW="$(printf '\033[33m')"; RED="$(printf '\033[31m')"
else
  BOLD=""; DIM=""; RESET=""; BLUE=""; GREEN=""; YELLOW=""; RED=""
fi

section() { printf '\n%s%s== %s ==%s\n' "$BOLD" "$BLUE" "$1" "$RESET"; }
info()    { printf '%s•%s %s\n' "$BLUE" "$RESET" "$1"; }
ok()      { printf '%s✓%s %s\n' "$GREEN" "$RESET" "$1"; }
warn()    { printf '%s!%s %s\n' "$YELLOW" "$RESET" "$1"; }
err()     { printf '%s✗%s %s\n' "$RED" "$RESET" "$1" >&2; }

# The 6 skills shipped in this repo. The four wiki-* skills need the 'wiki' binary.
SKILLS=(tufte-viz shadcn wiki-search wiki-resolve wiki-extract wiki-query)

printf '%s%sTransferable toolkit installer%s\n' "$BOLD" "$GREEN" "$RESET"
printf '%sRepo: %s%s\n' "$DIM" "$ROOT" "$RESET"

# ---------------------------------------------------------------------------
# 1. Figure out where the skills should go.
# ---------------------------------------------------------------------------
section "Choosing where to install skills"

AGENT="${1:-claude}"   # claude | codex | both (default: claude)

# Collect one or more destination skills directories into TARGETS.
TARGETS=()

if [ -n "${SKILLS_DIR:-}" ]; then
  # Explicit override always wins. If a stray agent arg was also passed, say so
  # instead of silently ignoring it.
  if [ -n "${1:-}" ] && [ "$1" != "claude" ] && [ "$1" != "codex" ] && [ "$1" != "both" ]; then
    warn "Ignoring agent argument '$1' because SKILLS_DIR is set (it overrides the agent target)."
  fi
  info "SKILLS_DIR override detected."
  TARGETS=("$SKILLS_DIR")
else
  case "$AGENT" in
    claude)
      TARGETS=("$HOME/.claude/skills")
      ;;
    codex)
      TARGETS=("$HOME/.codex/skills")
      ;;
    both)
      # Install to whichever agent home(s) already exist; if neither exists,
      # fall back to Claude Code so we always do something sensible.
      # NOTE: use full if-blocks (not `&&` short-circuits) so this stays correct
      # under `set -e` regardless of statement position / future refactors.
      if [ -d "$HOME/.claude" ]; then TARGETS+=("$HOME/.claude/skills"); fi
      if [ -d "$HOME/.codex" ];  then TARGETS+=("$HOME/.codex/skills");  fi
      if [ "${#TARGETS[@]}" -eq 0 ]; then
        warn "Neither ~/.claude nor ~/.codex exists yet — defaulting to Claude Code."
        TARGETS=("$HOME/.claude/skills")
      fi
      ;;
    *)
      err "Unknown agent '$AGENT'. Use: claude | codex | both"
      exit 1
      ;;
  esac
fi

for t in "${TARGETS[@]}"; do
  info "Target skills folder: $t"
done

# ---------------------------------------------------------------------------
# 2. Copy the skill directories. Re-runs are clean (we remove the old copy first).
# ---------------------------------------------------------------------------
section "Installing skills"

if [ ! -d "$ROOT/skills" ]; then
  err "Could not find '$ROOT/skills'. Are you running this from inside the repo?"
  exit 1
fi

for target in "${TARGETS[@]}"; do
  mkdir -p "$target"
  for skill in "${SKILLS[@]}"; do
    src="$ROOT/skills/$skill"
    if [ ! -d "$src" ]; then
      warn "Skipping '$skill' — not found at $src"
      continue
    fi
    rm -rf "$target/$skill"          # clean slate so re-running is idempotent
    cp -R "$src" "$target/$skill"
    ok "Installed skill '$skill' -> $target/$skill"
  done
done

# ---------------------------------------------------------------------------
# 3. Make sure Rust (cargo) is available, then build & install the 'wiki' CLI.
#    The wiki edition is 2024, which needs Rust >= 1.85. The default 'stable'
#    toolchain in 2026 is well past that.
# ---------------------------------------------------------------------------
section "Setting up the 'wiki' command (Rust CLI)"

# If cargo was installed earlier in this same shell session, make sure it's loaded.
if ! command -v cargo >/dev/null 2>&1 && [ -f "$HOME/.cargo/env" ]; then
  # shellcheck disable=SC1091
  source "$HOME/.cargo/env"
fi

if ! command -v cargo >/dev/null 2>&1; then
  warn "Rust isn't installed yet. Installing it now via rustup (the official installer)."
  info "This downloads from https://sh.rustup.rs and installs into ~/.cargo (no admin/sudo needed)."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
  # Load cargo into THIS shell. Guard the source so a partial/changed rustup
  # layout fails with a clear message instead of a bare `set -e` abort.
  if [ -f "$HOME/.cargo/env" ]; then
    # shellcheck disable=SC1091
    source "$HOME/.cargo/env"
  else
    export PATH="$HOME/.cargo/bin:$PATH"
  fi
  if ! command -v cargo >/dev/null 2>&1; then
    err "Rust install finished but 'cargo' still isn't available."
    err "Open a new terminal (or run: source \"\$HOME/.cargo/env\") and re-run this installer."
    exit 1
  fi
  ok "Rust installed."
else
  ok "Rust is already installed ($(cargo --version))."
fi

# If rustup is present, make sure the stable toolchain is current enough for
# edition 2024. This is a no-op if you're already up to date.
if command -v rustup >/dev/null 2>&1; then
  info "Ensuring the stable Rust toolchain is up to date (needed for edition 2024)..."
  rustup update stable >/dev/null 2>&1 || warn "Couldn't update the stable toolchain; continuing with what you have."
fi

info "Building and installing the 'wiki' binary (this can take a few minutes the first time)..."
cargo install --path "$ROOT/wiki-cli" --force
ok "'wiki' binary installed into ~/.cargo/bin."

# ---------------------------------------------------------------------------
# 4. Make sure ~/.cargo/bin is on PATH so the 'wiki' command is found.
# ---------------------------------------------------------------------------
CARGO_BIN="$HOME/.cargo/bin"
case ":${PATH}:" in
  *":$CARGO_BIN:"*)
    : ;;  # already on PATH — nothing to do
  *)
    PATH="$CARGO_BIN:$PATH"   # add for the rest of THIS run so verification works
    warn "'$CARGO_BIN' is not on your PATH."
    printf '   To make the %swiki%s command available in new terminals, add this line\n' "$BOLD" "$RESET"
    printf '   to your shell profile (e.g. %s~/.zshrc%s or %s~/.bashrc%s):\n\n' "$BOLD" "$RESET" "$BOLD" "$RESET"
    printf '       %sexport PATH="$HOME/.cargo/bin:$PATH"%s\n\n' "$BOLD" "$RESET"
    ;;
esac

# ---------------------------------------------------------------------------
# 5. Verify and summarize.
# ---------------------------------------------------------------------------
section "Verifying the install"

WIKI_OK=0
if command -v wiki >/dev/null 2>&1 && wiki --help >/dev/null 2>&1; then
  ok "'wiki --help' runs correctly."
  WIKI_OK=1
else
  err "'wiki' didn't run. If PATH was just updated, open a new terminal (or run:"
  err "    export PATH=\"\$HOME/.cargo/bin:\$PATH\"  ) and try 'wiki --help' again."
fi

section "Done"

printf '%s%sInstallation complete.%s\n\n' "$BOLD" "$GREEN" "$RESET"

printf '%sSkills installed:%s\n' "$BOLD" "$RESET"
for target in "${TARGETS[@]}"; do
  for skill in "${SKILLS[@]}"; do
    [ -d "$target/$skill" ] && printf '   • %s  %s(%s)%s\n' "$skill" "$DIM" "$target/$skill" "$RESET"
  done
done

printf '\n%sThe wiki CLI:%s\n' "$BOLD" "$RESET"
if [ "$WIKI_OK" -eq 1 ]; then
  printf '   • Try it:  %swiki search "Edward Tufte" --limit 5%s\n' "$BOLD" "$RESET"
  printf '   • Other commands: wiki resolve / wiki page / wiki extract tables / wiki extract series\n'
else
  printf '   • Open a new terminal so PATH picks up ~/.cargo/bin, then run: %swiki --help%s\n' "$BOLD" "$RESET"
fi

printf '\n%sNext steps:%s\n' "$BOLD" "$RESET"
printf '   • Restart your AI coding agent (Claude Code / Codex) so it discovers the new skills.\n'
printf '   • The four wiki-* skills use the %swiki%s command you just installed.\n' "$BOLD" "$RESET"
printf '   • Re-running this installer anytime is safe — it simply refreshes everything.\n\n'


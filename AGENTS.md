# AGENTS.md

Machine-readable install runbook for AI coding agents (Claude Code, Codex). Installs the `wiki` Rust CLI and 6 agent skills from `stat-guy/transferable` onto the current machine. Execute the steps below verbatim; they are deterministic and idempotent. No secrets, API keys, or credentials are involved anywhere.

## Preconditions

Verify before starting. Do not proceed past a failed required check.

```bash
# REQUIRED: git must be available (only if you still need to clone)
command -v git >/dev/null 2>&1 && echo "git: OK" || echo "git: MISSING (install git or obtain repo another way)"

# REQUIRED: detect OS (script supports macOS 'Darwin' and Linux 'Linux')
uname -s

# REQUIRED: a POSIX shell with bash (install.sh uses #!/usr/bin/env bash)
command -v bash >/dev/null 2>&1 && echo "bash: OK" || echo "bash: MISSING"

# INFORMATIONAL: is Rust/cargo already present? (installed in Step 2 if missing)
command -v cargo >/dev/null 2>&1 && cargo --version || echo "cargo: not yet installed (will install via rustup)"
```

Requirements summary:
- `git` (only if the repo is not already on disk).
- macOS or Linux. Windows is not supported by `install.sh`.
- Internet access. The build downloads crates from crates.io; the `wiki` binary at runtime hits ONLY the public Wikipedia API (no key, no auth).
- Rust toolchain `>= 1.85` because `wiki-cli/Cargo.toml` declares `edition = "2024"`. In 2026 the default `stable` toolchain satisfies this.

## Preferred path (one command does everything)

`./install.sh` performs Steps 1–5 below: ensures Rust, builds + installs the `wiki` binary, and copies all 6 skills into the chosen agent's skills directory. Prefer this over manual steps.

```bash
# Run from the repo root (~/transferable). Optional arg selects the agent target.
#   claude  -> ~/.claude/skills   (DEFAULT)
#   codex   -> ~/.codex/skills
#   both    -> installs into whichever of ~/.claude / ~/.codex exist (else claude)
# Env override: SKILLS_DIR=/custom/path forces the skills destination.
cd ~/transferable
chmod +x install.sh
./install.sh claude     # or: ./install.sh codex   |   ./install.sh both
```

If `./install.sh` succeeds (it ends by running `wiki --help` and listing installed skills), installation is complete — you may skip the manual procedure. The manual steps below are the exact equivalent for environments where running the script is not desired.

## Install procedure (manual, deterministic)

### Step 1 — Locate or clone the repo

```bash
# If already staged on disk, use it:
if [ -d ~/transferable/wiki-cli ]; then
  REPO=~/transferable
else
  # Otherwise clone the PUBLIC repo:
  git clone https://github.com/stat-guy/transferable.git ~/transferable
  REPO=~/transferable
fi
echo "REPO=$REPO"
```

### Step 2 — Ensure the Rust toolchain (cargo, rustc >= 1.85)

```bash
# Install Rust non-interactively only if cargo is missing.
if ! command -v cargo >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
  # shellcheck disable=SC1091
  [ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
fi

# Make ~/.cargo/bin available in THIS shell session (covers fresh installs).
export PATH="$HOME/.cargo/bin:$PATH"

# Ensure the stable toolchain is current enough for edition 2024 (>= 1.85).
if command -v rustup >/dev/null 2>&1; then
  rustup update stable
fi

cargo --version
rustc --version   # confirm >= 1.85.0
```

### Step 3 — Build and install the `wiki` CLI

Installs the binary named `wiki` into `~/.cargo/bin`. `--force` makes re-runs idempotent (overwrites any prior install).

```bash
cargo install --path "$REPO/wiki-cli" --force

# Verify the binary is installed and on PATH:
export PATH="$HOME/.cargo/bin:$PATH"
wiki --help
```

If `wiki` is not found, add cargo's bin dir to PATH and re-check. Add this exact line to your shell profile (`~/.zshrc` on macOS default zsh, or `~/.bashrc` on Linux):

```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

### Step 4 — Copy the 6 skill directories into the agent's skills dir

Pick the target by which agent you are running. Claude Code reads `~/.claude/skills`; Codex reads `~/.codex/skills`. `rm -rf` before `cp -R` keeps re-runs clean (idempotent).

For Claude Code:

```bash
SKILLS_DIR="$HOME/.claude/skills"
mkdir -p "$SKILLS_DIR"
for s in tufte-viz shadcn wiki-search wiki-resolve wiki-extract wiki-query; do
  rm -rf "$SKILLS_DIR/$s"
  cp -R "$REPO/skills/$s" "$SKILLS_DIR/$s"
done
```

For Codex (identical, only the destination changes):

```bash
SKILLS_DIR="$HOME/.codex/skills"
mkdir -p "$SKILLS_DIR"
for s in tufte-viz shadcn wiki-search wiki-resolve wiki-extract wiki-query; do
  rm -rf "$SKILLS_DIR/$s"
  cp -R "$REPO/skills/$s" "$SKILLS_DIR/$s"
done
```

To install for BOTH agents, run both blocks above (or use `./install.sh both`).

### Step 5 — Verify

```bash
export PATH="$HOME/.cargo/bin:$PATH"

# 5a. Binary works:
wiki --help

# 5b. Skills copied (lists the 6 skill dirs in the chosen target):
ls -1 "$SKILLS_DIR"

# 5c. Each installed skill has its SKILL.md:
for s in tufte-viz shadcn wiki-search wiki-resolve wiki-extract wiki-query; do
  test -f "$SKILLS_DIR/$s/SKILL.md" && echo "OK   $s" || echo "FAIL $s"
done

# 5d. End-to-end sample: search Wikipedia (JSON output, no key required):
wiki search "Alan Turing" --limit 3
```

A successful run prints `wiki` help text, lists all 6 skill directories, shows `OK` for every skill, and returns JSON search results from `wiki search`.

## Skill dependency note

The four `wiki-*` skills (`wiki-search`, `wiki-resolve`, `wiki-extract`, `wiki-query`) contain only a `SKILL.md` and CALL the `wiki` binary at runtime. The `wiki` binary (Step 3) MUST be installed and on PATH before these skills can function. The two pure-documentation skills (`tufte-viz`, `shadcn`) have no binary dependency and work immediately after copying.

Command surface of the `wiki` binary (JSON output by default, non-interactive):

```text
wiki search "QUERY" [--limit N]   # candidate pages; default limit 10
wiki resolve "TITLE"              # canonical title, page_id, redirects
wiki page "TITLE"                 # raw wikitext source
wiki extract tables "TITLE"       # structured HTML tables (sports standings/box scores)
wiki extract series "TITLE"       # structured series extraction
```

Runtime cache: OS cache dir (`~/Library/Caches/wiki` on macOS; XDG cache dir on Linux). Network: public Wikipedia API only, no credentials.

## Idempotency & re-runs

- Step 3 uses `cargo install --force` — re-running overwrites the existing `wiki` binary cleanly.
- Step 4 does `rm -rf "$SKILLS_DIR/<skill>"` before each `cp -R` — re-running fully refreshes each skill directory with no stale files.
- Step 2 installs Rust only when `cargo` is absent; `rustup update stable` is a no-op when already current.
- `./install.sh` is safe to run repeatedly; it wraps all of the above with the same guarantees.

## Machine-parseable inventory

```yaml
repo: stat-guy/transferable
wiki_cli_path: wiki-cli            # cargo install --path wiki-cli --force  -> binary 'wiki'
binary_name: wiki
binary_install_dir: ~/.cargo/bin
rust_min_version: "1.85"           # required by edition 2024
skills_dir:
  claude: ~/.claude/skills
  codex: ~/.codex/skills
skills:
  - name: tufte-viz      # pure-doc; no binary dependency
  - name: shadcn         # pure-doc; no binary dependency
  - name: wiki-search    # requires 'wiki' binary
  - name: wiki-resolve   # requires 'wiki' binary
  - name: wiki-extract   # requires 'wiki' binary
  - name: wiki-query     # requires 'wiki' binary
skill_count: 6
network: wikipedia-public-api-only
secrets: none
```


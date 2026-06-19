# transferable

## What is this?

This repo is a portable toolkit you can drop onto a fresh laptop to make your AI coding assistant (Claude Code or Codex) noticeably more capable. It bundles two things. First, a set of **skills** — think of a skill as a one-page playbook you hand your AI assistant; it teaches the assistant a specific job (how to critique a chart like Edward Tufte, how to build UI with shadcn/ui, how to pull facts off Wikipedia) and the assistant picks the right playbook up automatically when it's relevant. Second, a small **wiki command-line tool** — a tidy little program that fetches clean, structured data straight from Wikipedia (think of it as a librarian your assistant can send to look things up and bring back neatly organized answers, including sports tables and standings). Together they let you import the same trusted setup onto any approved machine and share it with teammates, technical or not.

## What's inside

| Item | What it does |
|------|--------------|
| `skills/tufte-viz` | Critiques and improves charts using Edward Tufte's data-visualization principles. |
| `skills/shadcn` | Guidance for building and composing UI with shadcn/ui components. |
| `skills/wiki-search` | Finds candidate Wikipedia pages for a topic (search-first discovery). |
| `skills/wiki-resolve` | Pins down the exact, canonical Wikipedia page (handles redirects and page IDs). |
| `skills/wiki-extract` | Pulls structured content and HTML tables from a page (great for sports data). |
| `skills/wiki-query` | Orchestrates multi-step Wikipedia research (search → resolve → extract). |
| `wiki-cli` | The `wiki` command-line tool the four wiki skills rely on. Talks only to the public Wikipedia API. |

The four `wiki-*` skills depend on the `wiki` tool being installed first.

## Quickest install (recommended)

You have two easy paths. Pick whichever fits you.

**Let your AI assistant do it.** Open this folder in Claude Code or Codex and paste a prompt like:

> read AGENTS.md and install everything

The assistant reads the machine-readable instructions in `AGENTS.md` and installs the skills and the `wiki` tool for you.

**Run one command yourself.** In a terminal:

```bash
git clone https://github.com/stat-guy/transferable && cd transferable && ./install.sh
```

`install.sh` copies the skills into place, installs Rust if it's missing, and builds the `wiki` tool.

By default it installs skills for Claude Code. To target Codex instead (or both), pass an argument:

```bash
./install.sh codex     # install for Codex
./install.sh both      # install for whichever of Claude Code / Codex you already use
```

## Manual install

Prefer to do it step by step? Here's everything the installer does.

**1. Copy the skills** into your assistant's skills folder.

For Claude Code:

```bash
cp -R skills/* ~/.claude/skills/
```

For Codex:

```bash
cp -R skills/* ~/.codex/skills/
```

(Create the destination folder first if it doesn't exist, e.g. `mkdir -p ~/.claude/skills`.)

If you're re-installing and want a perfectly clean copy, remove the old skill folders first, e.g. `rm -rf ~/.claude/skills/wiki-search` before copying. (The `install.sh` script does this for you automatically.)

**2. Install Rust if you don't have it.** The `wiki` tool is written in Rust (2024 edition, needs Rust 1.85 or newer; the default `stable` toolchain is fine).

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

(rustup will ask you to confirm; press Enter to accept the defaults. After it finishes, open a new terminal or run `source "$HOME/.cargo/env"` so the `cargo` command is available.)

**3. Build and install the `wiki` tool.** This puts the `wiki` program into `~/.cargo/bin`, which needs to be on your `PATH`.

```bash
cargo install --path wiki-cli
```

If your shell can't find `wiki` afterward, add `~/.cargo/bin` to your `PATH` by putting this line in your shell profile (`~/.zshrc` on macOS, `~/.bashrc` on Linux):

```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

Confirm it worked:

```bash
wiki search "hello world" --limit 3
```

## Using the wiki CLI

The `wiki` tool is non-interactive and prints JSON by default, so it's easy for both people and AI assistants to use.

```bash
# Find pages that match a topic (default limit is 10)
wiki search "Chicago Bears" --limit 5
# → a JSON list of matching page titles

# Resolve a title to its canonical page, ID, and any redirects
wiki resolve "Bears"
# → the exact page it points to, with page_id and redirect info

# Pull structured tables off a page (great for standings / box scores)
wiki extract tables "2023 NFL season"
# → the page's HTML tables as structured JSON
```

Other commands: `wiki page "TITLE"` returns the raw article source, and `wiki extract series "TITLE"` returns a structured series extraction.

## For non-technical teammates

**No coding required.** You do not need to understand Rust, terminals, or any of the commands above. Open this folder in your AI assistant (Claude Code or Codex) and paste:

> read AGENTS.md and install everything

That's it — the assistant handles the rest, then you can ask it normal questions and it will use the new skills automatically. If anything looks unclear, just ask your assistant to walk you through it.

## What it touches / safety

This toolkit is deliberately small and transparent:

- It **copies skill folders** into your assistant's skills directory (`~/.claude/skills` or `~/.codex/skills`) and **installs one command-line tool** (`wiki`) into `~/.cargo/bin`. Nothing else.
- It contains **no secrets, no API keys, no tokens, and no credentials** — and it never asks for any.
- The `wiki` tool **only reads the public Wikipedia API**. It does not log in anywhere, send your data anywhere, or touch private systems. It caches results to your computer's standard cache folder so repeat lookups are fast.

## Requirements

- `git`
- macOS or Linux
- Rust 1.85+ (auto-installed by `install.sh` if missing)


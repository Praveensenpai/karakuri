---
name: cli-builder
description: >-
  Build or refactor agent-facing CLI tools with non-interactive commands, stable
  --help and --json contracts, idempotent operations, and --dry-run previews.
  Use for CLI design, agent-friction refactors, output/exit-code debugging, or
  automation safety. Do not use for GUI/TUI design, conversational tools, or MCP
  server design.
license: MIT
compatibility: Requires bash, Python 3.8+, jq, and standard Unix CLI environment.
metadata:
  tags: cli, agent-tooling, design-patterns, automation
---

# CLI Builder

Treat a CLI as a strict contract between the tool and the caller (human or AI agent). The contract covers command names, `--help`, flags, `--json` output schemas, exit codes, stderr diagnostics, and `--dry-run` previews.

## When to Use

- Build a new CLI that an agent or script will discover and call.
- Refactor interactive prompts, ambiguous commands, parser-hostile output, or false `0` exit codes.
- Add or audit `--json`, `--dry-run`, `--yes`, idempotency, or lazy authentication.

## Workflow

### 1. Discover the Real Contract

Define one CLI per service. For API clients, inspect real non-health endpoints before coding, verify exact authentication headers and response shapes, and capture failure cases rather than guessing flags from docs alone.

- Choose **Bash** (`set -euo pipefail`) for lightweight local wrappers and filesystem pipelines.
- Choose **Python / Rust / Go** for HTTP, JSON manipulation, auth state, or multi-level subcommand trees.

### 2. Build a Predictable Surface

- **Verb/resource convention**: Use consistent `<tool> <resource> <verb>` or `<tool> <verb>` naming.
- **Non-interactive by default**: Reject unknown flags, read options from flags or env vars (never interactive stdin prompts unless explicitly requested), and provide concrete examples in `--help`.
- **Dual output (`--json`)**: Keep normal stdout human-readable, and support `--json` with a stable schema, deterministic key ordering, typed values, and zero extra stdout noise.
- **Stderr & exit codes**: Send warnings, progress, and errors strictly to stderr, and return truthful non-zero exit codes (`0` ok, `1` runtime failure, `2` usage/validation failure).
- **Safe mutations**: Support `--dry-run` before mutating state (performing zero writes or prerequisite lookups), require `--yes`/`--force` for destructive actions, and make create/update/delete operations idempotent so reruns are safe.
- **Lazy authentication**: `--help`, `--version`, and offline `--dry-run` must succeed without credentials.

### 3. Verify the Contract

Before declaring a CLI done:
1. Run static syntax/type/lint checks (`shellcheck`, `ruff` + `mypy`, or `cargo clippy`).
2. Test every command's `--help` and `--json` output (parse with `jq`).
3. Verify missing arguments and unknown flags return exit code `2` with clear stderr messages.
4. Exercise `--dry-run` without credentials and confirm zero disk/remote mutations.
5. Run the same mutating command twice to verify idempotency (second run is a clean no-op).

## Core Contracts

- `--help` is the discoverable schema and includes realistic usage examples.
- `--json` is parseable on stdout alone; errors have stable machine-readable codes.
- `--dry-run` prints exact intended changes with zero writes.
- Destructive mutations require `--yes`/`--force` and are idempotent on rerun.
- Exit status distinguishes success (`0`), runtime failure (`1`), and usage/validation error (`2`).

## When Not to Use

Do not use this skill for GUI/TUI or web UI design (use `opendesignmd` or `tui-design`), conversational bots (use `kuroko`), or MCP server architecture.

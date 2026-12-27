<div align="center">

<img src="https://api.iconify.design/lucide/cog.svg?color=%23cba6f7" width="48" height="48" alt="karakuri icon" />

# からくり (karakuri)

**Keeps codebases clean, documented, and synced with AI coding skills.**

[![Latest Release](https://img.shields.io/github/v/release/Praveensenpai/karakuri?style=for-the-badge&logo=github&color=89b4fa)](https://github.com/Praveensenpai/karakuri/releases/latest)
[![Quick Start](https://img.shields.io/badge/Quick_Start-Install-a6e3a1?style=for-the-badge&logo=terminal&logoColor=1e1e2e)](#-quick-start)
[![Skills](https://img.shields.io/badge/Skills-23_Included-cba6f7?style=for-the-badge&logo=sparkles&logoColor=1e1e2e)](#-skill-catalog)
[![License](https://img.shields.io/badge/License-MIT_%2F_Apache--2.0-DEA584?style=for-the-badge)](LICENSE)

</div>

<p align="center">
  <img src="assets/demo.gif" alt="Karakuri CLI Showcase" width="850">
</p>

---

## <img src="https://api.iconify.design/lucide/sparkles.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Features

| | Feature | What it does |
| :---: | :--- | :--- |
| <img src="https://api.iconify.design/lucide/shield-check.svg?color=%23a6e3a1" width="16" height="16" /> | **Code Audit** | Checks file length, function size, nesting depth, and warnings in seconds. |
| <img src="https://api.iconify.design/lucide/file-text.svg?color=%2389b4fa" width="16" height="16" /> | **Auto Index** | Generates and updates `CODEBASE.md` for Rust, Kotlin, Java, and TypeScript/JS projects. |
| <img src="https://api.iconify.design/lucide/layers.svg?color=%23f9e2af" width="16" height="16" /> | **Stack Detection** | Installs only the skills that match your project's language and tools. |
| <img src="https://api.iconify.design/lucide/refresh-cw.svg?color=%2394e2d5" width="16" height="16" /> | **Multi-Agent Sync** | Keeps skills identical across Antigravity, OpenCode, Claude, and Codex. |
| <img src="https://api.iconify.design/lucide/download.svg?color=%23cba6f7" width="16" height="16" /> | **Self-Updating** | Updates to the latest release in one command with checksum verification. |

---

## <img src="https://api.iconify.design/lucide/download.svg?color=%2389b4fa" width="18" height="18" align="absmiddle" /> Quick Start

[![Download Linux x86_64](https://img.shields.io/badge/Download-Linux_x86__64-FCC624?style=for-the-badge&logo=linux&logoColor=black)](https://github.com/Praveensenpai/karakuri/releases/latest)

```bash
curl -fsSL https://raw.githubusercontent.com/Praveensenpai/karakuri/main/install.sh | bash
```

<details>
<summary>Build from source (developers)</summary>

```bash
git clone https://github.com/Praveensenpai/karakuri.git
cd karakuri && cargo build --release
install -Dm 755 target/release/karakuri ~/.local/bin/karakuri
```

</details>

---

## <img src="https://api.iconify.design/lucide/terminal.svg?color=%23a6e3a1" width="18" height="18" align="absmiddle" /> Usage

```bash
# Open interactive installer menu
karakuri

# Install matching skills for the current project
karakuri ensure .

# Check code quality rules
karakuri audit .

# Update CODEBASE.md
karakuri digest .

# Update karakuri and embedded skills
karakuri update

# Run full workflow (update, ensure, rules install, digest, audit)
karakuri full --yes
```

---

## <img src="https://api.iconify.design/lucide/book-open.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Skill Catalog

Karakuri ships **23** embedded skills across generic, language, mobile, shell, and UI workflows:

| Skill | Scope | Purpose |
| :--- | :--- | :--- |
| [`karakuri`](skills/build-tooling/karakuri/SKILL.md) | `generic` | Audits clean-code limits, builds `CODEBASE.md`, and syncs skills. |
| [`systematic-code-verification`](skills/build-tooling/systematic-code-verification/SKILL.md) | `generic` | Requires real app/binary/UI verification of changed behavior before completion. |
| [`codebase-digest`](skills/build-tooling/codebase-digest/SKILL.md) | `generic` | Maintains a compact `CODEBASE.md` map of modules and symbols. |
| [`aesthetic-readme-craft`](skills/build-tooling/aesthetic-readme-craft/SKILL.md) | `generic` | Crafts minimal, non-dev-friendly READMEs with icons and clickable buttons. |
| [`git-release-craft`](skills/build-tooling/git-release-craft/SKILL.md) | `generic` | Automates semver bumps, release notes, tags, and CI verification. |
| [`git-repo-craft`](skills/build-tooling/git-repo-craft/SKILL.md) | `generic` | Audits GitHub descriptions, topics, and repo metadata. |
| [`opendesignmd`](skills/web-dev/opendesignmd/SKILL.md) | `generic` | Recommends and pins an `opendesignmd.com` design system before UI work. |
| [`unslop`](skills/writing/unslop/SKILL.md) | `generic` | Keeps prose direct and free of AI filler and decorative emojis. |
| [`rust-clean-code`](skills/build-tooling/rust-clean-code/SKILL.md) | `rust` | Enforces Rust size limits, zero warning suppressions, and modular layout. |
| [`rbuild`](skills/build-tooling/rbuild/SKILL.md) | `rust` | Offloads Rust checks, tests, and builds to GitHub Codespaces. |
| [`python-clean-code`](skills/build-tooling/python-clean-code/SKILL.md) | `python` | Enforces `uv`, modern type hints, `ruff`, and `mypy`. |
| [`rust-style-python`](skills/build-tooling/rust-style-python/SKILL.md) | `python` | Enforces typed `Result` error handling and boundary-only `try/except`. |
| [`compose-clean-code`](skills/mobile-dev/compose-clean-code/SKILL.md) | `mobile` | Enforces Jetpack Compose state separation, Material 3, and limits. |
| [`android-app-testing`](skills/mobile-dev/android-app-testing/SKILL.md) | `mobile` | Full device + emulator QA verification with defect tracking. |
| [`bash-clean-code`](skills/system-ops/bash-clean-code/SKILL.md) | `shell` | Enforces `set -euo pipefail`, ShellCheck clean, and cleanup traps. |
| [`tayori`](skills/ai-agents/tayori/SKILL.md) | `optional` | Telegram interactive approval prompts and task alerts. |
| [`kuroko`](skills/ai-agents/kuroko/SKILL.md) | `optional` | Declarative Telegram bots, commands, channels, and groups via CLI. |
| [`telegram-bot`](skills/ai-agents/telegram-bot/SKILL.md) | `optional` | Systems-first (Rust/Go) Telegram bots with MTProto large-file support. |
| [`xerj`](skills/ai-agents/xerj/SKILL.md) | `optional` | Local AST code search and persistent agent memory via MCP. |
| [`cli-builder`](skills/build-tooling/cli-builder/SKILL.md) | `optional` | Non-interactive CLI design with `--json` and `--dry-run` contracts. |
| [`frontend-design`](skills/web-dev/frontend-design/SKILL.md) | `optional` | Visual direction and layout craft within pinned design tokens. |
| [`web-design-guidelines`](skills/web-dev/web-design-guidelines/SKILL.md) | `optional` | Audits web UI accessibility, focus, and UX guidelines. |
| [`tui-design`](skills/tui-dev/tui-design/SKILL.md) | `optional` | Terminal UI layouts, keybindings, and rendering across TUI frameworks. |

---

## <img src="https://api.iconify.design/lucide/scale.svg?color=%2389b4fa" width="18" height="18" align="absmiddle" /> License

Dual-licensed under [Apache-2.0](LICENSE) or [MIT](LICENSE). Copyright Praveen Senpai ([@Praveensenpai](https://github.com/Praveensenpai)).

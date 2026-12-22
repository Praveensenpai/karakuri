---
name: telegram-bot
description: >-
  Builds low-memory, polished Telegram bots in Rust or Go first (Python only if requested),
  with MTProto large-file support, throttled live progress bars, clean HTML cards, inline
  pagination, deep links, and kuroko metadata/command sync.
---

# `telegram-bot` Skill: Systems-First Telegram Bot Engineering

Builds fast, low-RAM, good-looking Telegram bots without bloat. Delegates BotFather metadata/commands to `kuroko`, and simple agent alerts/approvals to `tayori`.

---

## 1. Language & Transport Selection

### Language Priority (Strict Order)
Choose compiled systems languages first for minimal RAM and zero runtime overhead:
1. **Rust (Preferred)**: `teloxide` (Bot API) or `grammers` (MTProto). Follow `rust-clean-code`.
2. **Go (Second Choice)**: `telebot` / `telego` (Bot API) or `gotd/td` (MTProto).
3. **Python (Last Resort)**: Only when the repo is already Python or explicitly requested (`aiogram` v3 / `telethon` via `uv` and `rust-style-python`).

### Bot API vs. MTProto (Large Files)
- **Standard Bot API**: Commands, inline keyboards, notifications, and small media (`<= 20 MB` download, `<= 50 MB` upload).
- **MTProto Bot Client (Mandatory for Large Files)**: If the bot transfers files `> 20 MB` (download) or `> 50 MB` (upload) up to `2 GB` / `4 GB`, **prefer MTProto directly** (`grammers` in Rust or `gotd/td` in Go) using `API_ID`, `API_HASH`, and `BOT_TOKEN` instead of heavy local Bot API server containers.
- **Hybrid + Cache Reuse**: Pair `teloxide` (rich UI) with `grammers` (heavy transfer), cache `(source_key -> chat_id, msg_id, file_id)` in SQLite WAL for instant future forwards, and delete temp files immediately after upload.

---

## 2. Bot Identity, Description & Commands (`kuroko`)

Always configure a complete bot profile and command menu via `kuroko` (never manually edit `bots.toml` or ask users to click through `@BotFather`):
- **Login Gate First**: Before running MTProto `kuroko` actions (`kuroko new`, `kuroko apply` without `--http-only`, `kuroko send`, `kuroko read`), check that `${KUROKO_CONFIG_DIR:-$HOME/.config/kuroko}/kuroko.session` exists. If logged out or `kuroko` reports `not authorized` / `Run \`kuroko login\` first`, **stop and tell the user to run `kuroko login` first**.
- Provision new bots: `kuroko new`
- Set display name, full description (`--desc`), and short about bio (`--short-desc`):
  ```bash
  kuroko bot set <bot_id> \
    --name "<Display Name>" \
    --token "env:BOT_TOKEN" \
    --desc "<Clear 1-2 sentence description shown on empty chat>" \
    --short-desc "<Short bio shown on bot profile (max 120 chars)>"
  ```
- Sync `/commands` whenever handlers change in code:
  ```bash
  kuroko cmd add <bot_id> start "Start the bot"
  kuroko cmd add <bot_id> help "Show usage and commands"
  kuroko diff
  kuroko apply --http-only
  ```
- If you only need agent/script alerts or interactive approval prompts, use **`tayori`** (`tayori send`, `tayori ask -i`, `tayori done`, `tayori alert`) instead of building a bot.

---

## 3. Polished UI, Progress Bars & Interactive UX

### Clean HTML Cards (Never Legacy `Markdown`)
- Always use `HTML` (`parse_mode="HTML"`) and escape all dynamic text (`&`, `<`, `>`). Legacy `Markdown` breaks on `_` and `*` inside URLs and filenames.
- Use Telegram's native `<blockquote>` and `<blockquote expandable>` for compact, scannable cards instead of long walls of text:
  ```html
  <b>Archive Ready</b>
  <blockquote><b>File:</b> <code>archive.tar.gz</code>
  <b>Size:</b> 184.2 MB · <b>Source:</b> Cache</blockquote>
  ```
- Split messages over **4096 chars** (captions over **1024 chars**); keep logs/code free of decorative emoji spam.

### Live Progress Bar UX (Throttled In-Place Edits)
- Send **one** status message and update it with `editMessageText` (never spam new messages per chunk).
- Render a clean, compact bar with percentage, size, speed, and ETA, plus an optional `Cancel` button:
  ```html
  <b>Downloading</b> <code>video.mp4</code>
  <blockquote>[██████░░░░] 62%
  124.0 / 200.0 MB · 18.4 MB/s · 4s left</blockquote>
  ```
- **Throttle Edits**: Update only every **2–3 seconds** (or on `>= 5–10%` progress jumps) and skip when the rendered string is unchanged to prevent `429` flood errors and `message is not modified`.
- **Phase Transitions**: `Resolving` -> `Downloading` -> `Uploading` -> delete or replace the status message when sending the final media.

### Feature-Rich Interactive Controls (Zero Bloat)
- **Inline Keyboards**: Keep rows compact (2–3 buttons/row) with `<= 64-byte` structured `callback_data` (`act:id`, `page:2`). Always call `answerCallbackQuery` immediately to clear the spinner, then update in place via `editMessageText` / `editMessageReplyMarkup`.
- **Pagination**: For multi-item results, render a clean `Prev | 2/5 | Next` button bar and store heavy state in SQLite/memory keyed by short ID.
- **Instant Feedback**: Send `sendChatAction` (`typing`, `upload_document`, `upload_video`) for fast operations (`< 3s`).
- **Deep Links & Albums**: Support `/start <payload>` for one-tap deep links, `sendMediaGroup` (2–10 items) for multi-file galleries, and `MenuButtonCommands` so `/` commands stay one tap away.

---

## 4. Security, Reliability & Shutdown

- **Secrets & Auth**: Load `BOT_TOKEN`, `API_ID`, `API_HASH` from env vars; gate privileged or heavy commands against `ALLOWED_USER_IDS` / `ADMIN_IDS` before parsing payloads or downloading.
- **Input & Temp Safety**: Validate URLs/paths/sizes up front; stream downloads to temp files with guaranteed cleanup on both `Ok` and `Err`.
- **Rate Limits & Shutdown**: Respect `429 retry_after` backoff; handle `SIGINT` / `SIGTERM` cleanly, cancel active tasks, flush SQLite WAL, and clean up temp files.

---

## 5. Verification Before Completion

Follow `systematic-code-verification`:
1. **Static & Test Gates (not verification)**: `rbuild --clippy` / `cargo clippy --all-targets -- -D warnings` + `cargo fmt --check` (or `go vet ./...`), plus unit tests for command parsing, HTML escaping, progress-bar formatting/throttling, `callback_data` (`<= 64` bytes), and auth checks.
2. **Live Verification (mandatory)**: Run the real bot against Telegram and exercise the changed behavior: verify connectivity (`getMe` or MTProto `sign_in_bot`), send real commands and inspect replies, confirm command handling, progress edits, and temp-file cleanup. Unit tests and linters alone are not verification.

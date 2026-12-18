---
name: telegram-bot
description: >-
  Builds production Telegram bots with Rust or Go first (Python only if requested), preferring
  MTProto (grammers / gotd) for large file transfers, HTML/MarkdownV2 safe formatting, kuroko
  command sync, rate-limit handling, and typed callbacks.
---

# `telegram-bot` Skill: Systems-First Telegram Bot Engineering

Builds low-memory, production-grade Telegram bots. Delegates BotFather setup and command menus to `kuroko`, and agent alerts/approvals to `tayori`.

---

## 1. Language & Transport Selection

### Language Priority (Strict Order)
When starting a new Telegram bot, choose compiled systems languages first for minimal RAM and zero runtime bloat:
1. **Rust (Preferred)**: `teloxide` (Bot API) or `grammers` (MTProto). Follow `rust-clean-code`.
2. **Go (Second Choice)**: `telebot` / `telego` (Bot API) or `gotd/td` (MTProto).
3. **Python (Last Resort)**: Only when the repo is already Python or explicitly requested (`aiogram` v3 or `telethon`, via `uv` and `rust-style-python`).

### Bot API vs. MTProto (Large Files)
- **Standard Bot API** (`teloxide` / `telebot`): Best for commands, inline keyboards, notifications, and small media (`<= 20 MB` download, `<= 50 MB` upload).
- **MTProto Bot Client (Mandatory for Large Files)**: If the bot downloads or uploads large media, archives, or streams (`> 20 MB` download or `> 50 MB` upload, up to `2 GB` / `4 GB` Premium), **prefer MTProto directly** (`grammers` in Rust or `gotd/td` in Go) authenticated with `API_ID`, `API_HASH`, and `BOT_TOKEN`—avoid running bloated local Bot API server containers unless strictly needed.
- **Hybrid Pattern**: Use `teloxide` for crisp command/callback UX and `grammers` (or a cache channel + `file_id` / message forwarding) for heavy file transfers, deleting temp files immediately after upload.

---

## 2. BotFather Setup & Command Sync (`kuroko`)

Never manually edit `bots.toml` or ask the user to click through `@BotFather` when `kuroko` is available:
- Provision new bots: `kuroko new`
- Update display name, bio, and description: `kuroko bot set <bot_id> --token "env:BOT_TOKEN" ...`
- Sync `/commands` whenever handlers change in code:
  ```bash
  kuroko cmd add <bot_id> start "Start the bot"
  kuroko cmd add <bot_id> help "Show usage and commands"
  kuroko diff
  kuroko apply --http-only
  ```
- If the user only wants one-way notifications or approval prompts from an agent/script, use **`tayori`** (`tayori send`, `tayori ask -i`, `tayori done`, `tayori alert`) instead of building a custom bot.

---

## 3. Core Architecture & Production Rules

### Security & Access Control
- **Secrets**: Load `BOT_TOKEN`, `API_ID`, `API_HASH` strictly from environment variables. Never hardcode tokens or `.session` files in git.
- **Authorization Middleware**: Gate admin or resource-heavy commands against `ALLOWED_USER_IDS` / `ADMIN_IDS` before parsing payloads or starting downloads.
- **Input & URL Validation**: Validate URLs, file sizes, and filenames before downloading; stream chunks to temp files with deterministic cleanup on both `Ok` and `Err`.

### Formatting & Telegram Limits
- **Use HTML (or MarkdownV2), Never Legacy `Markdown`**: Legacy `parse_mode="Markdown"` breaks on `_` and `*` inside URLs and filenames. Use `HTML` and escape all dynamic text (`&`, `<`, `>`).
- **Message Length Limits**: Split or paginate messages above **4096 characters** (and captions above **1024 characters**); never let a long output fail with `MESSAGE_TOO_LONG`.
- **Clean Output**: Avoid decorative emoji spam in logs, errors, and source code.

### Inline Keyboards & Callbacks
- **64-Byte `callback_data` Budget**: Use compact, deterministic prefixes (`act:id`, `page:2`) under 64 bytes; store large payloads in SQLite/memory keyed by short ID.
- **Always Ack Callbacks**: Call `answerCallbackQuery` immediately on receipt to dismiss the client loading spinner, then update the UI in place with `editMessageText` / `editMessageReplyMarkup`.

### Rate Limits, Reliability & Shutdown
- **Flood / `429` Handling**: Respect `retry_after` from Telegram `429` errors with bounded backoff; throttle group broadcasts (~1 msg/s per chat, ~30 msg/s global).
- **Graceful Shutdown**: Handle `SIGINT` / `SIGTERM` cleanly, finish or cancel in-flight transfers, flush SQLite WAL state, and avoid leaving partial temp files.

---

## 4. Verification Before Completion

Follow `systematic-code-verification`:
1. **Static**: `rbuild --clippy` / `cargo clippy --all-targets -- -D warnings` + `cargo fmt --check` (or `go vet ./...`).
2. **Unit Tests**: Test command routing, HTML escaping, `callback_data` encode/decode (`<= 64` bytes), and auth gating.
3. **Live Smoke Test**: Verify token/connectivity (`getMe` or MTProto `sign_in_bot`) and confirm live handler behavior + clean temp-file cleanup.

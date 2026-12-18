---
name: kuroko
description: >-
  Manages, configures, and reconciles Telegram bots, channels, and groups via the Kuroko (黒子) CLI.
  Use whenever provisioning bots via @BotFather, managing bot commands/bios/descriptions/avatars,
  diffing or syncing bots.toml against Telegram, smoke-testing a live bot with kuroko send/read,
  creating, listing, or deleting Telegram channels and groups, or managing admins and members.
---

# `kuroko` (黒子) — Declarative Telegram Fleet & Space Orchestrator

`kuroko` is "Terraform for Telegram Bots": a Rust CLI that reconciles a declarative `bots.toml` spec and manages Telegram spaces using a dual engine:
- **HTTP Bot API**: Fast, headless sync for bot names, descriptions, short bios, and `/command` menus (`--http-only`).
- **MTProto User Session (`@BotFather` & Account Dialogs)**: Automates bot creation (`kuroko new`), avatars, video covers, privacy/group-join flags, live bot messaging (`kuroko send` / `kuroko read`), and channel/supergroup management (`kuroko channel` / `kuroko group`).

---

## 1. When to Use (vs. `telegram-bot` / `tayori`)

- **Use `kuroko`** when managing bot identity, `@BotFather` provisioning, command menus, descriptions, avatars, privacy flags, fleet diffs, sending live test messages to a bot, creating/listing/deleting Telegram channels and groups (including `CACHE_CHANNEL_ID` setup), or promoting/demoting admins and adding/removing members.
- **Use `telegram-bot`** when writing the bot's application code (Rust `teloxide`/`grammers`, Go `telebot`/`gotd`, live progress bars, inline keyboards).
- **Use `tayori`** when you only want an agent/script to send notifications or interactive `[Approve]`/`[Reject]` prompts to your own Telegram.

---

## 2. Setup & Config Resolution

### Install (if `kuroko` is missing)
```bash
curl -fsSL https://raw.githubusercontent.com/Praveensenpai/kuroko/main/install.sh | bash
```

### `bots.toml` Resolution Order
1. Explicit `-c <path>` / `--config <path>` flag.
2. `./bots.toml` in the current working directory (if it exists).
3. `${KUROKO_CONFIG_DIR:-$HOME/.config/kuroko}/bots.toml` (if it exists), otherwise `./bots.toml`.

Create a starter file with `kuroko init` (or `kuroko init -o bots.toml`).

---

## 3. Core Workflows

### A. Login & Provision New Bots (MTProto)
```bash
# 1. Authenticate MTProto user session (interactive phone/OTP/2FA; user runs this)
kuroko login

# 2. Provision a new bot via @BotFather and save credentials to bots.toml
kuroko new --name "My Bot" --username "my_example_bot"
```

### B. Manage Bots & Commands (Never Edit `bots.toml` by Hand)
```bash
# Set bot metadata, avatar, cover, privacy, or group join flags
kuroko bot set <bot_id> \
  --name "<Display Name>" \
  --token "env:BOT_TOKEN" \
  --desc "<Full description shown before starting chat>" \
  --short-desc "<Short bio (max 120 chars)>" \
  --avatar "~/assets/avatar.png" \
  --privacy true \
  --join-groups false

# Remove a bot entry from bots.toml
kuroko bot rm <bot_id>

# Add, list, or remove slash commands
kuroko cmd add <bot_id> start "Start the bot"
kuroko cmd add <bot_id> help "Show usage and commands"
kuroko cmd list <bot_id>
kuroko cmd rm <bot_id> old_cmd
```

### C. Import Existing Bots
```bash
# Auto-discover local bot configs (~/.config/ryoiki, ~/.config/tayori)
kuroko import --auto

# Import a single bot by token (or env:VAR)
kuroko import --token "env:BOT_TOKEN" --id <bot_id>
```

### D. Diff, Preview, Apply & Inspect
```bash
# 1. Inspect fleet status and compare local bots.toml vs live Telegram
kuroko list
kuroko diff [bot_id]
kuroko apply --dry-run

# 2. Apply HTTP Bot API changes headlessly (names, bios, descriptions, commands)
kuroko apply --http-only

# 3. Full apply including MTProto (@BotFather avatars, covers, privacy, join_groups)
kuroko apply
```

### E. Smoke-Test a Live Bot (MTProto)
```bash
# Send a message/command through the logged-in user session and print the bot's reply
kuroko send @my_example_bot "/start" --timeout 20

# Read recent messages without sending anything
kuroko read @my_example_bot -n 5
```

### F. Channels & Groups (MTProto User Session)
Requires an authenticated session (`kuroko login`). All `channel` and `group` subcommands support `--json`, and all mutating actions (`create`, `delete`, `promote`, `demote`, `add`, `remove`) support `--dry-run`.

Space targets resolve by invite link (`https://t.me/+<hash>`, `t.me/joinchat/<hash>`), `@username`, `https://t.me/<username>`, bare numeric ID, `-100...` Bot API ID (`-...` for basic groups), or exact title. User targets accept `@username`, `https://t.me/<username>`, or a positive dialog numeric ID.

```bash
# Create a private channel (default; outputs ID, -100... Bot API ID, and invite link)
kuroko channel create "<Title>" --private --about "<Description>" --json

# Create a public channel or supergroup with @username
kuroko channel create "<Title>" --public <username> --about "<Description>" --json
kuroko group create "<Title>" --public <username> --json

# Create a private supergroup
kuroko group create "<Title>" --private --json

# List channels or groups from account dialogs
kuroko channel list --json
kuroko group list --json

# Preview or confirm permanent deletion
kuroko channel delete -1001234567890 --dry-run --json
kuroko channel delete -1001234567890 --yes --json
kuroko group delete @my_community --dry-run --json
kuroko group delete @my_community --yes --json

# Promote or demote bots/users as channel or group admins
# Default --rights: `post` for channels; `delete,invite,pin` for groups
# Valid --rights: post, edit, delete, ban, invite, pin, change-info, add-admins, anonymous, manage-call
# `--all` grants all standard rights (excluding `anonymous`); `--rank` sets a custom admin title
kuroko channel promote "https://t.me/+<invite_hash>" @<bot_username> --json
kuroko channel promote @<channel> @<bot_username> --rights post,edit,delete --rank Publisher --json
kuroko group promote "<Title>" @<bot_username> --all --json
kuroko channel demote @<channel> @<bot_username> --dry-run --json
kuroko channel demote @<channel> @<bot_username> --yes --json

# Add or remove members
# Groups accept users and bots; broadcast channels accept users (add bots via `promote`)
kuroko group add "<Title>" @alice @<bot_username> --json
kuroko channel add @<channel> @alice --json
kuroko group remove "<Title>" @alice --dry-run --json
kuroko group remove "<Title>" @alice --yes --json
```

---

## 4. Operational Rules for AI Agents

1. **Login Gate (Mandatory Before MTProto)**: Before running MTProto commands (`kuroko new`, `kuroko apply` without `--http-only`, `kuroko send`, `kuroko read`, `kuroko channel`, `kuroko group`), check whether `${KUROKO_CONFIG_DIR:-$HOME/.config/kuroko}/kuroko.session` exists. If the session is missing, or any `kuroko` command reports `not authorized` / `Run \`kuroko login\` first`, **stop immediately and tell the user to run `kuroko login` first**—never hang on interactive phone, OTP, or 2FA prompts.
2. **Safe Space Deletion, Demotion & Removal**: Always run `--dry-run` first and get explicit user confirmation before passing `--yes` to `kuroko channel|group delete`, `demote`, or `remove`.
3. **Zero Manual TOML Editing**: Never hand-edit `bots.toml`. Always mutate it via `kuroko init`, `kuroko bot set/rm`, `kuroko cmd add/rm`, or `kuroko import`.
4. **Safe Secrets**: Store tokens as `env:VAR_NAME` (e.g. `env:RYOIKI_BOT_TOKEN`), never plaintext tokens in committed files.
5. **Reconcile `kuroko diff` Drift Before Applying**: Always run `kuroko diff` (and `kuroko apply --dry-run`) before mutating Telegram state. If `kuroko diff` shows unexpected differences between `bots.toml` and live Telegram:
   - **Never blindly overwrite live state.** Show the diff and ask the user whether to:
     - **Push local -> Telegram** (`kuroko apply --http-only` or `kuroko apply`), or
     - **Pull live -> local `bots.toml`** (`kuroko import --auto` / `kuroko import --token ... --id <bot_id>`, or update via `kuroko bot set` / `kuroko cmd add`).
   - Re-run `kuroko diff` afterward to confirm zero remaining drift.
6. **Use `--http-only` for Headless Sync**: When only syncing commands, names, or descriptions without changing avatars/privacy, pass `--http-only` so no MTProto session is required.
7. **Keep Commands Synced With Code**: Whenever adding or removing a bot command handler in source code, update it immediately via `kuroko cmd add` / `kuroko cmd rm` and run `kuroko diff` + `kuroko apply --http-only`.

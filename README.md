<div align="center">

# karakuri

**Keeps your projects clean, documented, and synced with matching AI coding rules and skills.**

[![Download Latest](https://img.shields.io/badge/Download-Latest_Release-89b4fa?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/karakuri/releases/latest)
[![Quick Start](https://img.shields.io/badge/Quick_Start-Install-a6e3a1?style=for-the-badge&logo=linux&logoColor=1e1e2e)](#quick-start)
[![Usage](https://img.shields.io/badge/Usage-Commands-cba6f7?style=for-the-badge&logo=gnubash&logoColor=1e1e2e)](#usage)
[![Report Issue](https://img.shields.io/badge/Support-Issues-f38ba8?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/karakuri/issues)

![Release](https://img.shields.io/github/v/release/Praveensenpai/karakuri?style=flat-square&color=cba6f7)
![Platform](https://img.shields.io/badge/Platform-Linux-FCC624?style=flat-square&logo=linux&logoColor=black)
![License](https://img.shields.io/badge/License-MIT-89b4fa?style=flat-square)

</div>

---

## <img src="https://api.iconify.design/lucide/play-circle.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Showcase

<div align="center">
  <img src="assets/demo.gif" alt="karakuri demo" width="820" />
</div>

---

## <img src="https://api.iconify.design/lucide/sparkles.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Features

| | Feature | What it does |
| :---: | :--- | :--- |
| <img src="https://api.iconify.design/lucide/shield-check.svg?color=%23a6e3a1" width="16" height="16" /> | **Code Audit** | Flags oversized files, long functions, deep nesting, and warnings in seconds. |
| <img src="https://api.iconify.design/lucide/file-text.svg?color=%2389b4fa" width="16" height="16" /> | **Project Index** | Generates and refreshes `CODEBASE.md` automatically. |
| <img src="https://api.iconify.design/lucide/layers.svg?color=%23f9e2af" width="16" height="16" /> | **Smart Skill Picker** | Installs only the coding guides that match your project's language. |
| <img src="https://api.iconify.design/lucide/refresh-cw.svg?color=%23cba6f7" width="16" height="16" /> | **Multi-Tool Sync** | Keeps skills identical across Antigravity, OpenCode, Claude, and Codex. |

---

## <img src="https://api.iconify.design/lucide/download.svg?color=%2389b4fa" width="18" height="18" align="absmiddle" /> Quick Start

```bash
curl -fsSL https://raw.githubusercontent.com/Praveensenpai/karakuri/main/install.sh | bash
```

Update anytime:

```bash
karakuri update
```

<details>
<summary>Build from source</summary>

```bash
git clone https://github.com/Praveensenpai/karakuri.git
cd karakuri && cargo build --release
install -Dm 755 target/release/karakuri ~/.local/bin/karakuri
```

</details>

---

## <img src="https://api.iconify.design/lucide/terminal.svg?color=%23a6e3a1" width="18" height="18" align="absmiddle" /> Usage

```bash
karakuri              # Open interactive menu
karakuri full --yes   # Update, install skills, sync index, and audit
karakuri audit .      # Check project limits and warnings
karakuri digest .     # Refresh CODEBASE.md
```

<details>
<summary>Included skills (23)</summary>

`karakuri`, `systematic-code-verification`, `codebase-digest`, `aesthetic-readme-craft`, `git-release-craft`, `git-repo-craft`, `opendesignmd`, `unslop`, `rust-clean-code`, `python-clean-code`, `rust-style-python`, `cpp-clean-code`, `compose-clean-code`, `android-app-testing`, `bash-clean-code`, `tayori`, `kuroko`, `telegram-bot`, `xerj`, `cli-builder`, `frontend-design`, `web-design-guidelines`, `tui-design`.

</details>

---

## License

MIT License · [Praveensenpai](https://github.com/Praveensenpai)

# AI Agent Island

[![CI](https://github.com/Juanmeve837/ai-agent-island/actions/workflows/ci.yml/badge.svg)](https://github.com/Juanmeve837/ai-agent-island/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Juanmeve837/ai-agent-island)](https://github.com/Juanmeve837/ai-agent-island/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**A Dynamic Island for Windows 11 that shows your coding agents live.** A small black pill at the top of the
screen tells you, at a glance, which agents are working, which are waiting for you and which just finished,
so you can stop alt-tabbing through terminals.

[Leer en español](README.es.md)

<p align="center"><img src="docs/demo.gif" alt="AI Agent Island demo: agents working, one waiting for approval, one finishing" width="600"></p>

> **Requires [Herdr](https://herdr.dev)** (tested with 0.9.5). AI Agent Island reads the agents that Herdr manages
> (Claude Code, Codex, Copilot, Cursor, opencode, Qwen, Kimi, Grok…). Without Herdr running the island stays fully hidden (no hover zone) and comes back on its own when Herdr starts.

## Features

- **Always there, never in the way.** Borderless, always on top, not in the taskbar and it never steals focus.
- **Collapsed:** counts per state (`2 ⚙ · 1 ✋ · 1 ✓`) or, when an agent needs you, that agent's name.
- **Hover to expand:** one row per agent with its own icon in a random color and a status dot.
- **Living mascots:** agents hop while working, open their eyes and sway while waiting for you,
  cheer when done and sleep (`z z`) when idle.
- **Reacts to changes:** an agent that becomes *blocked* pops the island open for a moment and keeps it pulsing
  amber until you answer; a *done* agent gets a short green bounce.
- **Click a row** to jump to that agent in Herdr.
- **📌 Auto-hide mode:** the island hides like an auto-hide taskbar and slides in when the mouse touches the top
  edge. It still shows up on its own when an agent is blocked or done.
- **Read-only by design:** it never approves permissions or sends prompts to your agents.
- **Live, not polled:** it subscribes to Herdr status events over its local pipe.
- **Spanish UI.**

## Install

Windows 11 (WebView2 is already included). Run in PowerShell:

```powershell
irm https://raw.githubusercontent.com/Juanmeve837/ai-agent-island/main/install.ps1 | iex
```

It downloads the latest release, checks its SHA-256, installs it to `%LOCALAPPDATA%\Programs\AI Agent Island`,
adds a Start menu shortcut and starts it.

Start with Windows, or uninstall:

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/Juanmeve837/ai-agent-island/main/install.ps1))) -Autostart
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/Juanmeve837/ai-agent-island/main/install.ps1))) -Uninstall
```

You can also download `ai-agent-island-x64.exe` from [Releases](https://github.com/Juanmeve837/ai-agent-island/releases)
and run it directly; it is a single portable executable.

**Try it without Herdr:** `ai-agent-island-x64.exe --demo` plays a scripted demo with fictional agents (the one in the GIF above).

## States

| Herdr state | Island |
|---|---|
| `working` | blue dot, mascot hops |
| `blocked` (waiting for approval or an answer) | amber dot, eyes open, island pulses amber |
| `done` (finished, not seen yet) | green dot, short cheer and bounce |
| `idle` | grey dot, mascot sleeps |
| `unknown` | faded; this does **not** mean finished |

## Build from source

Requirements: [Rust](https://rustup.rs) (stable, MSVC), [Node.js](https://nodejs.org) 20+, and
[Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with "Desktop development with C++".

```powershell
git clone https://github.com/Juanmeve837/ai-agent-island
cd ai-agent-island
npm install
npm run dev      # run it
npm test         # transition-logic tests
npm run build    # release exe in src-tauri/target/release
```

With Herdr running, `cargo test --manifest-path src-tauri/Cargo.toml -- --include-ignored` also runs a live test against Herdr's pipe.

## How it works

- `src-tauri/src/island.rs` — pure logic: previous snapshot + new snapshot → transitions and UI state. Fully unit-tested.
- `src-tauri/src/herdr.rs` — Herdr client over its named pipe (`\\.\pipe\<HERDR_SOCKET_PATH>`). Herdr closes the
  connection after each response, so each request opens its own. Changes arrive via `events.subscribe`
  (`pane.agent_status_changed`), with a 5-second safety poll.
- `src/main.ts` + `ui/` — the window (Tauri 2, no frontend framework).

## Contributing

Issues and pull requests are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE) © Juanmeve837. Agent icons come from [lobe-icons](https://github.com/lobehub/lobe-icons) (MIT);
logos are trademarks of their owners. See [NOTICE.md](NOTICE.md). Not affiliated with Herdr or any agent vendor.

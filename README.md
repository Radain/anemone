# Anemone

> **Beta / Unstable Software:** Anemone is currently in **beta** and is **not a stable release**. Future updates may introduce changes that make existing apps incompatible (although the goal is to keep changes mostly to UI behavior and bug fixes). Use it **at your own risk** — you are responsible for how you use the application, its integrated terminal, and any apps you run inside it. Please feel free to report any bugs you find, fork the project, or adapt it however you like under the MIT License.

**Anemone** is a lightweight, modular desktop environment for organizing and running your own local apps with very low RAM usage, built with **Rust**, **Tauri v2**, and **Svelte 5**.

## Transparency Note (AI-Assisted Development)

To be completely upfront: **this project was built almost entirely with AI**, with human intervention focused on **file/project architecture, technology stack decisions, and code reviews**.

## Why Anemone Exists

Anemone was created as a clean, ultra-lightweight desktop workspace to keep small personal tools and modular apps organized in one place without the heavy memory overhead of Electron. Because the backend and window shell are written in **Rust** with **Tauri v2** (using the operating system's native WebView), Anemone starts fast and consumes minimal RAM.

## Tech Stack

- **Desktop Shell & Backend:** Rust (edition 2021) + [Tauri v2](https://v2.tauri.app/) (`tauri`, `tauri-plugin-dialog`)
- **Frontend UI:** [Svelte 5](https://svelte.dev/) (runes) + TypeScript + [Vite](https://vite.dev/)
- **Local App Server & SDK:** `tiny_http` + `mime_guess` (serves local web apps and `/anemone-sdk.js`)
- **Integrated Terminal:** [`@xterm/xterm`](https://xtermjs.org/) + `@xterm/addon-fit` backed by [`portable-pty`](https://crates.io/crates/portable-pty) (ConPTY / PowerShell on Windows)

## Key Features

- **Super Lightweight Native Shell:** Tiled grid and detachable floating windows, splitters, background execution, built-in themes (**Abyss** dark / **Beach** light) plus custom workspace themes, and bilingual UI (**English** & **Español** in Settings).
- **Two Supported App Types:**
  - **Web apps (`runtime: "web"`):** Static HTML/CSS/JS apps served locally by Anemone's embedded Rust HTTP server, with access to `/anemone-sdk.js` (`Anemone.fs` restricted by Rust to folders declared in `anemone.json`, `Anemone.bus` for cross-window messaging, and `Anemone.theme`).
  - **Process apps (`runtime: "process"`):** Local Node.js, Python, Rust, or other executables managed by Anemone — displayed either as a local web UI (via a configured localhost port) with a logs toggle, or as a pure console output window.
- **Download & Import Apps from GitHub (Repos & Branches):**
  - Open **GitHub Apps** right inside Anemone to browse and download apps by branch from the official open-source apps repository ([`Radain/anemone-apps`](https://github.com/Radain/anemone-apps), e.g., `marin-elefan`), or paste **any compatible GitHub repository or branch URL**.
  - Anyone can maintain their own multi-app GitHub repository (one app per branch) and restore their apps on a new computer just by pasting the GitHub link.
- **Integrated Terminal for AI-Assisted App Building (`Ctrl+\``):**
  - Multi-tab terminal docked at the bottom or right side, opening directly in `AnemoneWorkspace/`.
  - Build new apps straight from the terminal using your preferred AI coding assistant. On startup, Anemone automatically creates `AnemoneWorkspace/` and syncs workspace rules (`AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, and `anemone.schema.json`) that AI agents can read — and you are free to edit and customize those rules to fit your needs.

## Workspace Structure (`AnemoneWorkspace/`)

Anemone automatically creates `AnemoneWorkspace/` on first launch (it is not committed to this repository with personal data):

```text
AnemoneWorkspace/
├── AGENTS.md                 # AI agent instructions (auto-synced; customizable)
├── CLAUDE.md / GEMINI.md     # Agent entry pointers
├── anemone.schema.json       # JSON Schema for anemone.json
├── anemone.config.json       # Theme, language, terminal dock, customTokens
├── apps/                     # Each subfolder is an app (requires anemone.json)
│   └── hello-anemone/        # Minimal starter app (scaffolded on fresh workspace)
├── data/                     # App-specific data folders
├── shared/                   # Shared folder for inter-app exchange
└── themes/                   # Custom HD & 4x Pixel Art theme folders
```

## Installation & Building

### Windows Installer (Recommended)
Download the latest `.exe` installer from the **[GitHub Releases](https://github.com/Radain/anemone/releases)** page.

### Build from Source

Prerequisites: [Node.js](https://nodejs.org/) and [Rust](https://www.rust-lang.org/tools/install).

```bash
npm install
npm run check
cargo test --manifest-path src-tauri/Cargo.toml
npx tauri build
```

- Development mode: `npm run tauri dev`
- Standalone executable only (no installer): `npx tauri build --no-bundle`

## Open-Source Acknowledgements & Responsibility

Anemone builds on top of several open-source projects, including **Tauri**, **Svelte**, **Vite**, **xterm.js**, **portable-pty**, **tiny_http**, and **Serde**. All credit for those libraries belongs to their respective authors and maintainers.

How you use Anemone, its integrated terminal, and any third-party or AI-generated apps you install or run inside your workspace is strictly your own responsibility.

## License & Contributions

Licensed under the **[MIT License](LICENSE)**. You are free to fork, modify, redistribute, or build your own version on your own account. If you run into bugs, please open an issue on GitHub!

## Documentation

- [CHANGELOG.md](CHANGELOG.md) — Release history, new features, and bug fixes.
- [AGENTS.md](AGENTS.md) — Developer guide, build commands, conventions, and pitfalls.
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — System architecture, Tauri IPC, HTTP/SDK APIs, and security model.
- [src-tauri/templates/workspace/AGENTS.md](src-tauri/templates/workspace/AGENTS.md) — Workspace rules synced for AI agents building apps inside `AnemoneWorkspace/`.

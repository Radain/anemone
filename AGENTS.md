# Anemone — Developer & AI Agent Guide

This repository contains the source code for **Anemone**, a lightweight modular desktop app environment built with **Tauri v2**, **Rust**, and **Svelte 5**.

*(Note: For AI models creating user apps inside `AnemoneWorkspace/`, see [src-tauri/templates/workspace/AGENTS.md](src-tauri/templates/workspace/AGENTS.md), which is synced to `AnemoneWorkspace/AGENTS.md` on startup.)*

## Stack

- **Desktop shell & backend:** Tauri v2 (`tauri`, `tauri-plugin-dialog`) in Rust (`edition = "2021"`)
- **Frontend UI:** Svelte 5 (runes) + TypeScript + Vite
- **Local app HTTP & SDK server:** `tiny_http` + `mime_guess`
- **Integrated terminal:** `@xterm/xterm` + `@xterm/addon-fit` backed by `portable-pty` (Windows ConPTY / PowerShell)

## Commands

Run from the repository root:

- Type-check frontend: `npm run check`
- Build frontend bundle: `npm run build`
- Run Rust unit tests:
  ```powershell
  $env:CARGO_HTTP_CAINFO = $env:SSL_CERT_FILE
  $env:CARGO_HTTP_CHECK_REVOKE = "false"
  cargo test --manifest-path src-tauri/Cargo.toml
  ```
- Build standalone release binary (`src-tauri/target/release/anemone.exe`): `npx tauri build --no-bundle`
- Run in live dev mode (interactive desktop session only): `npm run tauri dev`

## File Map

```text
├── Start-Anemone.bat                # User launcher (prefers release exe, falls back to tauri dev)
├── README.md                        # Overview & quick start
├── CHANGELOG.md                     # Version history, features, and bug fixes
├── docs/ARCHITECTURE.md             # System architecture, IPC, HTTP API, security model
├── src/
│   ├── main.ts                      # Entry point, imports global tokens & themes
│   ├── App.svelte                   # Shell layout, main-area (grid + terminal dock), Ctrl+` shortcut
│   ├── styles/
│   │   ├── tokens.css               # CSS custom properties for layout, corners, controls, and themes
│   │   └── themes.css               # Built-in Abyss (Dark) and Beach (Light) theme definitions
│   └── lib/
│       ├── types.ts                 # Shared TypeScript interfaces
│       ├── api.ts                   # Tauri invoke/event wrappers
│       ├── i18n/
│       │   ├── en.ts                # English UI dictionary
│       │   ├── es.ts                # Spanish UI dictionary
│       │   └── index.ts             # Locale registry & translate()
│       ├── stores/
│       │   └── anemone.svelte.ts    # Central Svelte 5 runes store
│       └── components/
│           ├── TitleBar.svelte      # Anemone logo, workspace controls, and window actions
│           ├── ControlBar.svelte    # Centered workspace controls and expandable app shortcuts
│           ├── WorkspaceGrid.svelte # Centered launcher, tiled grid, splitters, and floating bounds
│           ├── AppWindow.svelte     # Window frame, tinted drag edge, and floating SVG buttons
│           ├── TerminalDock.svelte  # Resizable bottom/right terminal dock with persistent tabs
│           ├── TerminalPane.svelte  # xterm.js + FitAddon instance bound to PTY session
│           ├── SettingsModal.svelte # Theme, terminal dock, language, workspace folder
│           ├── AppManifestModal.svelte # Supervised review/edit/delete of anemone.json & folder perms
│           ├── CreateAppModal.svelte   # Create blank web or process app folder
│           └── GitHubImportModal.svelte # Browse and import apps from GitHub repos/branches
└── src-tauri/
    ├── tauri.conf.json              # Tauri v2 window config (dragDropEnabled: false)
    ├── capabilities/default.json    # Tauri permissions
    ├── templates/workspace/         # Embedded AGENTS.md, CLAUDE.md, GEMINI.md, anemone.schema.json, THEMES_README.md
    └── src/
        ├── lib.rs                   # Tauri commands, setup, shutdown cleanup
        ├── workspace.rs             # Scanning, import/delete guards, manifest save, docs sync
        ├── github.rs                # GitHub branch listing & tarball app importer
        ├── server.rs                # Local HTTP server + /anemone-sdk.js + scoped FS API
        ├── processes.rs             # Process launcher, stdout/stderr log streaming, tree kill
        └── pty.rs                   # portable-pty ConPTY session management
```

## Conventions

1. **UI strings:** Always add new labels to both `src/lib/i18n/en.ts` and `src/lib/i18n/es.ts`, and access them via `anemone.t('key')`. Language selection belongs strictly in `SettingsModal.svelte` (never on `ControlBar`).
2. **Changelog:** Document user-facing features and bug fixes in `CHANGELOG.md`.
2. **Design tokens:** Define visual metrics and colors in `src/styles/tokens.css` and `src/styles/themes.css` so `customTokens` in `anemone.config.json` can override them. The default corner radius is 0px. The launcher, floating controls, and window frame use their own radius tokens.
3. **Lightweight dependencies:** Do not introduce heavy UI kits or runtime bloat.
4. **State management:** Keep reactive application state centralized in `AnemoneStore` (`src/lib/stores/anemone.svelte.ts`) using Svelte 5 runes (`$state`, `$derived`).
5. **Workspace controls:** Keep the workspace controls centered in the custom title bar. Preserve the title bar's drag regions and the lightly tinted upper drag edge of hosted windows.

## Known Pitfalls

- **Never open `http://localhost:1420` in a browser:** `window.__TAURI_INTERNALS__` only exists inside Tauri's WebView2 window.
- **Cargo TLS on this machine:** When Cargo accesses crates.io behind the local proxy, set `$env:CARGO_HTTP_CAINFO = $env:SSL_CERT_FILE; $env:CARGO_HTTP_CHECK_REVOKE = "false"`.
- **Keep `"dragDropEnabled": false` in `src-tauri/tauri.conf.json`:** Tauri's native Windows file-drop interceptor breaks pointer-based tile swapping and HTML interactions inside windows.
- **Rebuild the release `.exe` after code edits:** `Start-Anemone.bat` prefers `src-tauri/target/release/anemone.exe`, so run `npx tauri build --no-bundle` after editing Rust or frontend files.
- **Do not launch the GUI from non-interactive agent shells:** Subprocesses spawned from agent terminal sessions on Windows receive `MainWindowHandle: 0` (invisible window). Let the user launch `Start-Anemone.bat`.

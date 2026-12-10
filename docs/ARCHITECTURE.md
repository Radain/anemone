# Anemone Architecture

## Component Overview

```mermaid
flowchart LR
  subgraph Frontend["Svelte 5 + TypeScript (WebView2)"]
    Store["AnemoneStore (runes)"]
    Bar["TitleBar + ControlBar"]
    Grid["WorkspaceGrid + AppWindow"]
    Dock["TerminalDock + xterm.js"]
    Iframes["App Iframes + /anemone-sdk.js"]
  end

  subgraph Backend["Rust Core (Tauri v2)"]
    Cmds["Tauri IPC Commands"]
    WS["workspace.rs (scan, import, docs)"]
    Srv["server.rs (tiny_http on 127.0.0.1:0)"]
    Proc["processes.rs (cmd /C + tree kill)"]
    Pty["pty.rs (portable-pty ConPTY)"]
  end

  Disk["AnemoneWorkspace/ (apps, data, shared)"]

  Store <-->|invoke / events| Cmds
  Bar --> Store
  Grid --> Store
  Dock --> Store
  Grid -->|iframe src| Srv
  Iframes -->|postMessage bus & theme| Store
  Iframes -->|fetch /api/fs| Srv
  Cmds --> WS
  Cmds --> Proc
  Cmds --> Pty
  WS --> Disk
  Srv --> Disk
  Proc --> Disk
  Pty -->|cwd| Disk
```

## Tauri IPC Commands (`src-tauri/src/lib.rs`)

| Command | Purpose |
| --- | --- |
| `get_workspace_snapshot` | Scans `AnemoneWorkspace/apps/` and returns config, registered apps, pending apps, and local server URL |
| `save_workspace_config` | Persists `anemone.config.json` and returns refreshed snapshot |
| `save_app_manifest` | Validates unique app ID & folder permissions, creates permitted `data/`/`shared/` dirs, writes `anemone.json` |
| `import_app_folder` | Copies an external folder into `apps/` (rejecting overlaps & existing folder names) and returns `{ snapshot, folderName }` |
| `list_github_repo_branches` | Lists branches of a public GitHub repository (`owner/repo` or URL) via GitHub REST API |
| `import_github_app` | Downloads and extracts a GitHub repository/branch tarball into `apps/<id>` and returns `{ snapshot, folderName }` |
| `create_blank_app` | Scaffolds a minimal `web` or `process` app inside `apps/` + `data/` |
| `delete_app_folder` | Stops any running process for the app and deletes `apps/<folderName>` (preserving `data/`) |
| `open_workspace_folder` | Opens `AnemoneWorkspace` (or a validated relative subfolder) in the OS file explorer |
| `start_app_process` | Spawns a `process` app (`cmd /C <command>`) with `ANEMONE_*` and `PORT` env vars |
| `stop_app_process` | Terminates the process tree (`taskkill /F /T` on Windows) |
| `list_running_processes` | Lists currently active managed processes |
| `pty_spawn` / `pty_write` / `pty_resize` / `pty_kill` | Manages `portable-pty` terminal sessions starting in `AnemoneWorkspace/` |

## Tauri Events (Backend → Frontend)

- `proc-log`: `{ appId, stream: "stdout" | "stderr" | "system", line }`
- `proc-exit`: `{ appId, code }`
- `pty-data`: `{ sessionId, data }`
- `pty-exit`: `{ sessionId }`

## Local HTTP Server (`src-tauri/src/server.rs`)

Binds to `127.0.0.1:0` (ephemeral port per launch):

- `GET /anemone-sdk.js` — serves the lightweight Anemone SDK (`Anemone.fs`, `Anemone.bus`, `Anemone.theme`, `Anemone.info`).
- `GET /app/<id>/<path>` — serves static files from the registered app folder (with path-traversal guards).
- `GET /themes/<theme_id>/<file>` — serves `.png` / `.webp` assets from `AnemoneWorkspace/themes/<theme_id>/` (with path-traversal guards).
- `GET /api/app/<id>/info` — returns the app's `anemone.json`.
- `GET /api/fs/<id>/list?path=...` — lists a permitted directory.
- `GET /api/fs/<id>/read?path=...` — reads a permitted file.
- `POST /api/fs/<id>/write?path=...` — writes a permitted file (`read-write` required).
- `POST /api/fs/<id>/mkdir?path=...` — creates a directory inside a `read-write` folder.
- `DELETE /api/fs/<id>/remove?path=...` — deletes a file or empty directory (permission roots are protected).

## Iframe `postMessage` Protocol

- **Child → Parent:**
  - `{ type: 'anemone:ready', appId }` — sent when `/anemone-sdk.js` initializes so Anemone replies with current theme.
  - `{ type: 'anemone:bus:emit', from, channel, payload }` — broadcast request relayed to all mounted app iframes (foreground and background).
- **Parent → Child:**
  - `{ type: 'anemone:theme', theme: 'dark' | 'light' }` — sent on load and whenever the user switches theme.
  - `{ type: 'anemone:bus', from, channel, payload }` — relayed event packet.

## Window Manager Model (`WorkspaceGrid.svelte` + `AppWindow.svelte`)

- **Window frame** — A 5% tint marks the drag strip along the upper edge. Dragging moves a floating window or swaps tiled positions. The upper-right controls handle anchoring, reload, logs, background, and close.
- **Tiled Mode:** Windows occupy percentage-based grid cells (`colRatios`, `rowRatios`) with draggable splitters (double-click resets ratios).
- **Floating Mode:** Clicking the mosaic button detaches the window into an absolute `FloatingRect` (`x, y, width, height`) clamped inside the canvas, with edge and corner resizing.
- **Background:** Minimizing (`−`) sets `background: true` (`display: none` in DOM) so state, iframe JS, and child processes stay alive; closing (`×`) unmounts the window and stops any associated process.
- **Title bar** — `TitleBar.svelte` hosts the Anemone logo, the centered workspace controls, and the window actions. Tauri handles dragging and double-click maximize in the marked regions. The canvas begins below the title bar, with the terminal dock beside or below it.
- **Workspace controls** — Scan, New, and Import are primary buttons. The expandable shortcuts show app states. The Apps popover handles tags, review, app configuration, and background windows.
- **Launcher** — `WorkspaceGrid.svelte` shows the launcher while there are no tiled or floating app windows. The launcher uses symmetric insets to stay centered in the available canvas and scrolls when space is limited. The terminal dock takes space alongside the canvas.

## Themes (`themes.css` + `AnemoneWorkspace/themes/`)

- **Built-in themes** — **Abyss** uses blue and violet gradients. **Beach** uses sand and sea-green gradients. Both define the canvas background and launcher colors in `src/styles/themes.css`.
- **Workspace themes** — A theme in `AnemoneWorkspace/themes/<id>/` can set a base palette and provide its own canvas image. CSS tokens in `theme.json` override base values. `customTokens` in `anemone.config.json` take precedence. [Custom themes guide](../src-tauri/templates/workspace/THEMES_README.md)

## Terminal Dock (`TerminalDock.svelte`)

- Hosted inside `.main-area` alongside `WorkspaceGrid` (`bottom` by default, `right` optional via dock toggle or Settings).
- Toggled with `Ctrl+\`` (capture-phase global shortcut) or the `Terminal` button in `ControlBar`.
- Stays mounted when hidden (`display: none`) so PTY sessions and `xterm.js` scrollback persist across toggles.
- Inner edge features a 5px pointer-resizable splitter clamped between `120px` and `75%` of `.main-area`, persisted in `anemone.config.json`.

## Import & Review Flow

1. Anemone scans `AnemoneWorkspace/apps/` on startup, after importing/creating/saving apps, and when the user clicks **Scan (`↻`)** (no background polling loop).
2. `import_folder_into_apps` canonicalizes paths and rejects folders already inside `AnemoneWorkspace`, parent folders containing `AnemoneWorkspace`, and folder names that already exist in `apps/`. Heavy artifacts (`.git`, `node_modules`, `target`, `__pycache__`, `AnemoneWorkspace`, `.venv`, `venv`) are skipped on copy; `dist` is preserved.
3. `scan_workspace` checks folders in deterministic alphabetical order. Duplicate `id`s, malformed manifests, or missing manifests are placed into `pendingApps` with explicit reasons (`missing-manifest`, `invalid-manifest`, `duplicate-id`).
4. Clicking a pending app (or completing an import) opens `AppManifestModal` so the user explicitly reviews and approves ID, runtime, entry/command, and folder permissions before execution.

## Security Model & Boundaries

- **Web apps (`runtime: "web"`):** Isolated by origin/app ID on the local server. Filesystem access goes exclusively through `/api/fs/<id>/...`, where Rust normalizes paths (rejecting `..`, prefixes, and drive letters) and verifies every operation against `permissions.folders` in `anemone.json`.
- **Process apps & Terminal (`runtime: "process"` / ConPTY):** Executed as native OS processes under the current Windows user account. The terminal starts in `AnemoneWorkspace/` for workspace focus and ergonomics, **not** OS-level kernel sandboxing — process commands and shell commands inherit standard user permissions, which is why Anemone requires explicit user approval before registering or starting apps.

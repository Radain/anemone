# Changelog

All notable changes, bug fixes, and updates to **Anemone** are documented in this file.

> **Note:** Anemone is currently in **Beta** (unstable). Future updates may introduce compatibility changes.

## [0.1.0-beta.3] - 2026-12-10

### Added
- **Delete pending & installed app folders from UI:** Added `delete_app_folder` Tauri command (`src-tauri/src/workspace.rs`) with path-traversal protection (`apps/<folder_name>` only, leaving `data/` intact) and automatic background process termination before removal.
- **Two-step delete confirmation in UI:** Added a trash action with click-to-confirm directly on **Pending Review** rows (`ControlBar.svelte`) and a **Delete Folder / Eliminar carpeta** button inside `AppManifestModal.svelte` (resolves situations where duplicate app IDs left folders stuck in Pending Review without opening Explorer).

## [0.1.0-beta.2] - 2026-12-10

### Fixed
- **Windows `curl` TLS flag in GitHub Importer:** Fixed invalid `--ssl-best-effort` flag passed to `curl.exe` on Windows by replacing it with the valid `--ssl-revoke-best-effort` flag (`src-tauri/src/github.rs`), fixing branch listing and archive downloads.
- **Full GitHub branch URLs in Branch Name input:** Allowed pasting full `https://github.com/<owner>/<repo>/tree/<branch>` URLs directly into the **Branch name** field as well as the **Repository** field.

## [0.1.0-beta.1] - 2026-12-10

### Added
- **Initial public Beta release** of Anemone (Tauri v2, Rust, Svelte 5).
- **Bilingual UI (English & Español):** Added complete Spanish locale (`src/lib/i18n/es.ts`) selectable from **Settings → Language**.
- **GitHub Repository & Branch App Importer:** Added `GitHubImportModal.svelte` and `src-tauri/src/github.rs` (`list_github_repo_branches`, `import_github_app`) to browse and download apps per branch from `Radain/anemone-apps` or any public GitHub repository/branch URL.
- **Automated Windows Release Workflow:** Added `.github/workflows/release.yml` to build Windows `.msi` and NSIS `-setup.exe` installers on tagged releases.

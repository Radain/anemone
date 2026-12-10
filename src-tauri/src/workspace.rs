use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

const TEMPLATE_AGENTS_MD: &str = include_str!("../templates/workspace/AGENTS.md");
const TEMPLATE_CLAUDE_MD: &str = include_str!("../templates/workspace/CLAUDE.md");
const TEMPLATE_GEMINI_MD: &str = include_str!("../templates/workspace/GEMINI.md");
const TEMPLATE_SCHEMA_JSON: &str = include_str!("../templates/workspace/anemone.schema.json");
const TEMPLATE_THEMES_README: &str = include_str!("../templates/workspace/THEMES_README.md");

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceConfig {
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default)]
    pub active_theme: Option<String>,
    #[serde(default = "default_true")]
    pub bar_expanded: bool,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default = "default_terminal_dock")]
    pub terminal_dock: String,
    #[serde(default = "default_terminal_height")]
    pub terminal_height: u32,
    #[serde(default = "default_terminal_width")]
    pub terminal_width: u32,
    #[serde(default = "default_window_gap")]
    pub window_gap: u32,
    #[serde(default)]
    pub custom_tokens: BTreeMap<String, String>,
}

fn default_theme() -> String {
    "dark".to_string()
}

fn default_true() -> bool {
    true
}

fn default_language() -> String {
    "en".to_string()
}

fn default_terminal_dock() -> String {
    "bottom".to_string()
}

fn default_terminal_height() -> u32 {
    260
}

fn default_terminal_width() -> u32 {
    440
}

fn default_window_gap() -> u32 {
    6
}

fn default_version() -> String {
    "0.1.0".to_string()
}

fn default_runtime() -> String {
    "web".to_string()
}

impl Default for WorkspaceConfig {
    fn default() -> Self {
        Self {
            theme: default_theme(),
            active_theme: None,
            bar_expanded: true,
            language: default_language(),
            terminal_dock: default_terminal_dock(),
            terminal_height: default_terminal_height(),
            terminal_width: default_terminal_width(),
            window_gap: default_window_gap(),
            custom_tokens: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemeAssets {
    pub canvas: Option<String>,
    pub sidebar: Option<String>,
    pub sidebar_rail: Option<String>,
    pub topbar: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomTheme {
    pub id: String,
    pub name: String,
    pub base: String,           // "dark" | "light"
    pub style: String,          // "hd" | "pixel"
    pub fit: String,            // "cover" | "tile" | "stretch"
    pub overlay_opacity: f32,
    pub tokens: BTreeMap<String, String>,
    pub assets: ThemeAssets,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawThemeManifest {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    base: Option<String>,
    #[serde(default)]
    style: Option<String>,
    #[serde(default)]
    fit: Option<String>,
    #[serde(default)]
    overlay_opacity: Option<f32>,
    #[serde(default)]
    tokens: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderPermission {
    pub path: String,
    pub access: String, // "read" | "read-write"
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppPermissions {
    #[serde(default)]
    pub folders: Vec<FolderPermission>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppManifest {
    pub id: String,
    pub name: String,
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default = "default_runtime")]
    pub runtime: String, // "web" | "process"
    #[serde(default)]
    pub entry: Option<String>,
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub port: Option<u16>,
    #[serde(default)]
    pub mode: Option<String>, // "web" | "console"
    #[serde(default = "default_true")]
    pub allow_background: bool,
    #[serde(default)]
    pub permissions: AppPermissions,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisteredApp {
    pub folder_name: String,
    pub manifest: AppManifest,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingApp {
    pub folder_name: String,
    pub reason: String,
    pub manifest: Option<AppManifest>,
    pub suggested_runtime: String,
    pub suggested_entry: Option<String>,
    pub suggested_command: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceSnapshot {
    pub root_path: String,
    pub server_url: String,
    pub config: WorkspaceConfig,
    pub apps: Vec<RegisteredApp>,
    pub pending_apps: Vec<PendingApp>,
    pub themes: Vec<CustomTheme>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    pub snapshot: WorkspaceSnapshot,
    pub folder_name: String,
}

pub fn resolve_workspace_root() -> PathBuf {
    if cfg!(debug_assertions) {
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let project_root = if cwd.file_name().and_then(|n| n.to_str()) == Some("src-tauri") {
            cwd.parent().map(Path::to_path_buf).unwrap_or(cwd)
        } else {
            cwd
        };
        project_root.join("AnemoneWorkspace")
    } else {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf))
            .unwrap_or_else(|| PathBuf::from("."));
        let local_ws = exe_dir.join("AnemoneWorkspace");
        if local_ws.is_dir() {
            return local_ws;
        }
        // When launched from src-tauri/target/release during local builds, reuse project workspace if present
        if let Some(project_ws) = exe_dir
            .parent()
            .and_then(Path::parent)
            .and_then(Path::parent)
            .map(|p| p.join("AnemoneWorkspace"))
        {
            if project_ws.is_dir() {
                return project_ws;
            }
        }
        local_ws
    }
}

pub fn ensure_workspace_layout(root: &Path) -> Result<(), String> {
    let apps_dir = root.join("apps");
    let data_dir = root.join("data");
    let shared_dir = root.join("shared");
    let themes_dir = root.join("themes");

    fs::create_dir_all(&apps_dir).map_err(|e| format!("Failed creating apps dir: {e}"))?;
    fs::create_dir_all(&data_dir).map_err(|e| format!("Failed creating data dir: {e}"))?;
    fs::create_dir_all(&shared_dir).map_err(|e| format!("Failed creating shared dir: {e}"))?;
    fs::create_dir_all(&themes_dir).map_err(|e| format!("Failed creating themes dir: {e}"))?;

    let config_path = root.join("anemone.config.json");
    let is_new = !config_path.exists();
    if is_new {
        let default_cfg = WorkspaceConfig::default();
        let json = serde_json::to_string_pretty(&default_cfg)
            .map_err(|e| format!("Failed serializing default config: {e}"))?;
        fs::write(&config_path, json)
            .map_err(|e| format!("Failed writing anemone.config.json: {e}"))?;
    }

    let shared_readme = shared_dir.join("README.txt");
    if !shared_readme.exists() {
        let _ = fs::write(
            &shared_readme,
            "Anemone Shared Folder\r\nFiles placed here can be accessed by apps explicitly granted access to 'shared' in their anemone.json.\r\n",
        );
    }

    // Scaffold the minimal sample app only on fresh workspace creation when apps/ is empty
    let has_any_app = fs::read_dir(&apps_dir)
        .map(|mut rd| rd.next().is_some())
        .unwrap_or(false);

    if is_new && !has_any_app {
        scaffold_sample_app(root)?;
    }

    Ok(())
}

pub fn sync_workspace_docs(root: &Path) -> Result<(), String> {
    fs::create_dir_all(root).map_err(|e| format!("Failed creating workspace root: {e}"))?;

    let agents_path = root.join("AGENTS.md");
    let write_agents = match fs::read_to_string(&agents_path) {
        Ok(existing) => {
            existing.starts_with("<!-- anemone-managed") && existing != TEMPLATE_AGENTS_MD
        }
        Err(_) => true,
    };
    if write_agents {
        fs::write(&agents_path, TEMPLATE_AGENTS_MD)
            .map_err(|e| format!("Failed writing AGENTS.md: {e}"))?;
    }

    let schema_path = root.join("anemone.schema.json");
    let write_schema = match fs::read_to_string(&schema_path) {
        Ok(existing) => existing != TEMPLATE_SCHEMA_JSON,
        Err(_) => true,
    };
    if write_schema {
        fs::write(&schema_path, TEMPLATE_SCHEMA_JSON)
            .map_err(|e| format!("Failed writing anemone.schema.json: {e}"))?;
    }

    let claude_path = root.join("CLAUDE.md");
    if !claude_path.exists() {
        fs::write(&claude_path, TEMPLATE_CLAUDE_MD)
            .map_err(|e| format!("Failed writing CLAUDE.md: {e}"))?;
    }

    let gemini_path = root.join("GEMINI.md");
    if !gemini_path.exists() {
        fs::write(&gemini_path, TEMPLATE_GEMINI_MD)
            .map_err(|e| format!("Failed writing GEMINI.md: {e}"))?;
    }

    let themes_dir = root.join("themes");
    fs::create_dir_all(&themes_dir).map_err(|e| format!("Failed creating themes dir: {e}"))?;
    let themes_readme_path = themes_dir.join("README.md");
    let write_themes_readme = match fs::read_to_string(&themes_readme_path) {
        Ok(existing) => {
            existing.starts_with("<!-- anemone-managed") && existing != TEMPLATE_THEMES_README
        }
        Err(_) => true,
    };
    if write_themes_readme {
        fs::write(&themes_readme_path, TEMPLATE_THEMES_README)
            .map_err(|e| format!("Failed writing themes/README.md: {e}"))?;
    }

    Ok(())
}

fn scaffold_sample_app(root: &Path) -> Result<(), String> {
    let sample_dir = root.join("apps").join("hello-anemone");
    let sample_data_dir = root.join("data").join("hello-anemone");
    fs::create_dir_all(&sample_dir).map_err(|e| format!("Failed creating sample app dir: {e}"))?;
    fs::create_dir_all(&sample_data_dir)
        .map_err(|e| format!("Failed creating sample data dir: {e}"))?;

    let manifest = AppManifest {
        id: "hello-anemone".to_string(),
        name: "Hello Anemone".to_string(),
        version: "0.1.0".to_string(),
        description: "Minimal verification app for supervised folders, theme sync, and inter-app bus."
            .to_string(),
        tags: vec!["sample".to_string(), "workspace".to_string()],
        runtime: "web".to_string(),
        entry: Some("index.html".to_string()),
        command: None,
        port: None,
        mode: None,
        allow_background: true,
        permissions: AppPermissions {
            folders: vec![
                FolderPermission {
                    path: "data/hello-anemone".to_string(),
                    access: "read-write".to_string(),
                },
                FolderPermission {
                    path: "shared".to_string(),
                    access: "read-write".to_string(),
                },
            ],
        },
    };

    let manifest_json = serde_json::to_string_pretty(&manifest)
        .map_err(|e| format!("Failed serializing sample manifest: {e}"))?;
    fs::write(sample_dir.join("anemone.json"), manifest_json)
        .map_err(|e| format!("Failed writing sample anemone.json: {e}"))?;

    let sample_note = sample_data_dir.join("welcome.txt");
    if !sample_note.exists() {
        let _ = fs::write(
            &sample_note,
            "Hello from AnemoneWorkspace/data/hello-anemone!\r\n",
        );
    }

    let html = r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>Hello Anemone</title>
  <script src="/anemone-sdk.js"></script>
  <style>
    :root {
      --bg: #14161a;
      --surface: #1b1f26;
      --border: #2c3340;
      --text: #e6eaf2;
      --muted: #8b95a7;
      --accent: #4c8dff;
    }
    :root[data-theme="light"] {
      --bg: #f6f7f9;
      --surface: #ffffff;
      --border: #d5dbe5;
      --text: #16191f;
      --muted: #5a6578;
      --accent: #2563eb;
    }
    * { box-sizing: border-box; }
    body {
      margin: 0;
      padding: 16px;
      background: var(--bg);
      color: var(--text);
      font-family: "Segoe UI", system-ui, sans-serif;
      font-size: 13px;
      line-height: 1.45;
    }
    h1 { font-size: 16px; margin: 0 0 4px; font-weight: 600; }
    p { margin: 0 0 12px; color: var(--muted); }
    .grid {
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
      gap: 12px;
    }
    .card {
      background: var(--surface);
      border: 1px solid var(--border);
      padding: 12px;
    }
    .card h2 {
      margin: 0 0 8px;
      font-size: 12px;
      text-transform: uppercase;
      letter-spacing: 0.06em;
      color: var(--muted);
    }
    .row { display: flex; gap: 6px; margin-bottom: 8px; }
    input, select, button {
      background: var(--bg);
      color: var(--text);
      border: 1px solid var(--border);
      padding: 6px 8px;
      font-size: 12px;
      font-family: inherit;
    }
    input { flex: 1; min-width: 0; }
    button {
      cursor: pointer;
      font-weight: 500;
    }
    button:hover { border-color: var(--accent); }
    ul {
      list-style: none;
      padding: 0;
      margin: 0;
      border-top: 1px solid var(--border);
    }
    li {
      padding: 6px 4px;
      border-bottom: 1px solid var(--border);
      display: flex;
      justify-content: space-between;
      align-items: center;
      cursor: pointer;
    }
    li:hover { background: var(--bg); }
    pre {
      margin: 8px 0 0;
      padding: 8px;
      background: var(--bg);
      border: 1px solid var(--border);
      white-space: pre-wrap;
      word-break: break-word;
      max-height: 140px;
      overflow: auto;
      font-family: Consolas, monospace;
      font-size: 12px;
    }
  </style>
</head>
<body>
  <h1>Hello Anemone</h1>
  <p>Minimal sandboxed web app validating supervised folder access, theme sync, and inter-app event bus.</p>

  <div class="grid">
    <section class="card">
      <h2>Supervised Folders</h2>
      <div class="row">
        <select id="folderSelect">
          <option value="data/hello-anemone">data/hello-anemone</option>
          <option value="shared">shared</option>
        </select>
        <button id="refreshBtn">Refresh</button>
      </div>
      <div class="row">
        <input id="fileName" placeholder="note.txt" />
        <button id="createBtn">Write</button>
      </div>
      <ul id="fileList"></ul>
      <pre id="filePreview">Select a file to read its contents.</pre>
    </section>

    <section class="card">
      <h2>Inter-App Event Bus</h2>
      <div class="row">
        <input id="busMessage" placeholder="Send payload to other apps..." />
        <button id="sendBusBtn">Emit</button>
      </div>
      <pre id="busLog">Listening on channel "workspace"...</pre>
    </section>
  </div>

  <script>
    const folderSelect = document.getElementById('folderSelect');
    const fileList = document.getElementById('fileList');
    const filePreview = document.getElementById('filePreview');
    const fileNameInput = document.getElementById('fileName');
    const busInput = document.getElementById('busMessage');
    const busLog = document.getElementById('busLog');

    window.Anemone.theme.onChange((theme) => {
      document.documentElement.dataset.theme = theme;
    });

    async function loadFolder() {
      const folder = folderSelect.value;
      fileList.innerHTML = '';
      try {
        const items = await window.Anemone.fs.list(folder);
        if (!items.length) {
          fileList.innerHTML = '<li><span>(empty folder)</span></li>';
          return;
        }
        for (const item of items) {
          const li = document.createElement('li');
          li.textContent = item.isDir ? `[DIR] ${item.name}` : `${item.name} (${item.size} B)`;
          if (!item.isDir) {
            li.onclick = async () => {
              const content = await window.Anemone.fs.read(item.path);
              filePreview.textContent = content;
            };
          }
          fileList.appendChild(li);
        }
      } catch (err) {
        filePreview.textContent = String(err);
      }
    }

    document.getElementById('refreshBtn').onclick = loadFolder;
    folderSelect.onchange = loadFolder;

    document.getElementById('createBtn').onclick = async () => {
      const name = (fileNameInput.value || 'note.txt').trim();
      if (!name) return;
      const target = `${folderSelect.value}/${name}`;
      await window.Anemone.fs.write(target, `Saved from Hello Anemone at ${new Date().toISOString()}\n`);
      fileNameInput.value = '';
      await loadFolder();
      filePreview.textContent = `Wrote ${target}`;
    };

    const busLines = [];
    window.Anemone.bus.on('workspace', (msg) => {
      busLines.unshift(`[${new Date().toLocaleTimeString()}] ${msg.from}: ${JSON.stringify(msg.payload)}`);
      busLog.textContent = busLines.slice(0, 12).join('\n');
    });

    document.getElementById('sendBusBtn').onclick = () => {
      const text = busInput.value.trim();
      if (!text) return;
      window.Anemone.bus.emit('workspace', { text });
      busInput.value = '';
    };

    loadFolder();
  </script>
</body>
</html>
"#;

    fs::write(sample_dir.join("index.html"), html)
        .map_err(|e| format!("Failed writing sample index.html: {e}"))?;

    Ok(())
}

pub fn load_config(root: &Path) -> WorkspaceConfig {
    let path = root.join("anemone.config.json");
    fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str::<WorkspaceConfig>(&s).ok())
        .unwrap_or_default()
}

pub fn save_config(root: &Path, config: &WorkspaceConfig) -> Result<(), String> {
    let path = root.join("anemone.config.json");
    let json = serde_json::to_string_pretty(config)
        .map_err(|e| format!("Failed serializing config: {e}"))?;
    fs::write(&path, json).map_err(|e| format!("Failed saving config: {e}"))
}

pub fn is_valid_app_id(id: &str) -> bool {
    let mut chars = id.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_ascii_lowercase() || first.is_ascii_digit()) {
        return false;
    }
    chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

fn sorted_app_dirs(apps_dir: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    let entries = fs::read_dir(apps_dir).map_err(|e| format!("Failed reading apps dir: {e}"))?;
    let mut dirs = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(folder_name) = path.file_name().and_then(|n| n.to_str()).map(String::from) else {
            continue;
        };
        if folder_name.starts_with('.') {
            continue;
        }
        dirs.push((folder_name, path));
    }
    dirs.sort_by(|a, b| {
        a.0.to_lowercase()
            .cmp(&b.0.to_lowercase())
            .then_with(|| a.0.cmp(&b.0))
    });
    Ok(dirs)
}

pub fn scan_workspace(root: &Path, server_url: &str) -> Result<WorkspaceSnapshot, String> {
    ensure_workspace_layout(root)?;
    let config = load_config(root);
    let apps_dir = root.join("apps");

    let mut apps = Vec::new();
    let mut pending_apps = Vec::new();
    let mut seen_ids = HashSet::new();

    for (folder_name, path) in sorted_app_dirs(&apps_dir)? {
        let manifest_path = path.join("anemone.json");
        if manifest_path.is_file() {
            match fs::read_to_string(&manifest_path)
                .ok()
                .and_then(|raw| serde_json::from_str::<AppManifest>(&raw).ok())
            {
                Some(manifest) if !manifest.id.is_empty() && is_valid_app_id(&manifest.id) => {
                    if seen_ids.contains(&manifest.id) {
                        pending_apps.push(inspect_pending_app(
                            &folder_name,
                            &path,
                            "duplicate-id",
                            Some(manifest),
                        ));
                    } else {
                        seen_ids.insert(manifest.id.clone());
                        apps.push(RegisteredApp {
                            folder_name,
                            manifest,
                        });
                    }
                }
                _ => {
                    pending_apps.push(inspect_pending_app(
                        &folder_name,
                        &path,
                        "invalid-manifest",
                        None,
                    ));
                }
            }
        } else {
            pending_apps.push(inspect_pending_app(
                &folder_name,
                &path,
                "missing-manifest",
                None,
            ));
        }
    }

    apps.sort_by(|a, b| a.manifest.name.to_lowercase().cmp(&b.manifest.name.to_lowercase()));
    pending_apps.sort_by(|a, b| a.folder_name.to_lowercase().cmp(&b.folder_name.to_lowercase()));
    let themes = scan_themes(root);

    Ok(WorkspaceSnapshot {
        root_path: root.to_string_lossy().to_string(),
        server_url: server_url.to_string(),
        config,
        apps,
        pending_apps,
        themes,
    })
}

fn find_theme_asset(dir: &Path, stem: &str) -> Option<String> {
    for ext in ["png", "webp"] {
        let filename = format!("{stem}.{ext}");
        if dir.join(&filename).is_file() {
            return Some(filename);
        }
    }
    None
}

pub fn scan_themes(root: &Path) -> Vec<CustomTheme> {
    let themes_dir = root.join("themes");
    let Ok(dirs) = sorted_app_dirs(&themes_dir) else {
        return vec![];
    };

    let mut themes = Vec::new();
    for (folder_name, path) in dirs {
        let raw = fs::read_to_string(path.join("theme.json"))
            .ok()
            .and_then(|s| serde_json::from_str::<RawThemeManifest>(&s).ok());

        let assets = ThemeAssets {
            canvas: find_theme_asset(&path, "canvas"),
            sidebar: find_theme_asset(&path, "sidebar"),
            sidebar_rail: find_theme_asset(&path, "sidebar-rail"),
            topbar: find_theme_asset(&path, "topbar"),
        };

        // Ignore completely empty folders with neither theme.json nor any recognized asset
        let has_any_asset = assets.canvas.is_some()
            || assets.sidebar.is_some()
            || assets.sidebar_rail.is_some()
            || assets.topbar.is_some();
        if raw.is_none() && !has_any_asset {
            continue;
        }

        let name = raw
            .as_ref()
            .and_then(|r| r.name.clone())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| folder_name.clone());
        let base = match raw.as_ref().and_then(|r| r.base.as_deref()) {
            Some("light") => "light".to_string(),
            _ => "dark".to_string(),
        };
        let style = match raw.as_ref().and_then(|r| r.style.as_deref()) {
            Some("pixel") => "pixel".to_string(),
            _ => "hd".to_string(),
        };
        let fit = match raw.as_ref().and_then(|r| r.fit.as_deref()) {
            Some("tile") => "tile".to_string(),
            Some("stretch") => "stretch".to_string(),
            _ => "cover".to_string(),
        };
        let overlay_opacity = raw
            .as_ref()
            .and_then(|r| r.overlay_opacity)
            .unwrap_or(0.35)
            .clamp(0.0, 0.85);
        let tokens = raw.map(|r| r.tokens).unwrap_or_default();

        themes.push(CustomTheme {
            id: folder_name,
            name,
            base,
            style,
            fit,
            overlay_opacity,
            tokens,
            assets,
        });
    }

    themes.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    themes
}

fn inspect_pending_app(
    folder_name: &str,
    dir: &Path,
    reason: &str,
    manifest: Option<AppManifest>,
) -> PendingApp {
    let mut pending = if dir.join("index.html").is_file() {
        PendingApp {
            folder_name: folder_name.to_string(),
            reason: reason.to_string(),
            manifest: None,
            suggested_runtime: "web".to_string(),
            suggested_entry: Some("index.html".to_string()),
            suggested_command: None,
        }
    } else if dir.join("dist").join("index.html").is_file() {
        PendingApp {
            folder_name: folder_name.to_string(),
            reason: reason.to_string(),
            manifest: None,
            suggested_runtime: "web".to_string(),
            suggested_entry: Some("dist/index.html".to_string()),
            suggested_command: None,
        }
    } else if dir.join("package.json").is_file() {
        PendingApp {
            folder_name: folder_name.to_string(),
            reason: reason.to_string(),
            manifest: None,
            suggested_runtime: "process".to_string(),
            suggested_entry: None,
            suggested_command: Some("npm run dev".to_string()),
        }
    } else if dir.join("app.py").is_file() {
        PendingApp {
            folder_name: folder_name.to_string(),
            reason: reason.to_string(),
            manifest: None,
            suggested_runtime: "process".to_string(),
            suggested_entry: None,
            suggested_command: Some("python app.py".to_string()),
        }
    } else if dir.join("main.py").is_file() {
        PendingApp {
            folder_name: folder_name.to_string(),
            reason: reason.to_string(),
            manifest: None,
            suggested_runtime: "process".to_string(),
            suggested_entry: None,
            suggested_command: Some("python main.py".to_string()),
        }
    } else if dir.join("Cargo.toml").is_file() {
        PendingApp {
            folder_name: folder_name.to_string(),
            reason: reason.to_string(),
            manifest: None,
            suggested_runtime: "process".to_string(),
            suggested_entry: None,
            suggested_command: Some("cargo run".to_string()),
        }
    } else {
        PendingApp {
            folder_name: folder_name.to_string(),
            reason: reason.to_string(),
            manifest: None,
            suggested_runtime: "web".to_string(),
            suggested_entry: Some("index.html".to_string()),
            suggested_command: None,
        }
    };
    pending.manifest = manifest;
    pending
}

pub fn find_app_by_id(root: &Path, app_id: &str) -> Option<(PathBuf, AppManifest)> {
    let apps_dir = root.join("apps");
    let dirs = sorted_app_dirs(&apps_dir).ok()?;
    for (_, path) in dirs {
        let manifest_path = path.join("anemone.json");
        if let Ok(raw) = fs::read_to_string(&manifest_path) {
            if let Ok(manifest) = serde_json::from_str::<AppManifest>(&raw) {
                if is_valid_app_id(&manifest.id) && manifest.id == app_id {
                    return Some((path, manifest));
                }
            }
        }
    }
    None
}

pub fn validate_folder_name(name: &str) -> Result<(), String> {
    if name.is_empty()
        || name == "."
        || name == ".."
        || name.contains('/')
        || name.contains('\\')
        || name.contains(':')
    {
        return Err("Invalid folder name".to_string());
    }
    Ok(())
}

pub fn save_app_manifest(
    root: &Path,
    folder_name: &str,
    manifest: &AppManifest,
) -> Result<(), String> {
    validate_folder_name(folder_name)?;
    if !is_valid_app_id(&manifest.id) {
        return Err(
            "App id must start with a lowercase letter or digit and contain only [a-z0-9_-]."
                .to_string(),
        );
    }
    if manifest.name.trim().is_empty() {
        return Err("App name cannot be empty".to_string());
    }

    let apps_dir = root.join("apps");
    let app_dir = apps_dir.join(folder_name);
    if !app_dir.is_dir() {
        return Err(format!("App folder '{folder_name}' does not exist"));
    }

    if let Ok(dirs) = sorted_app_dirs(&apps_dir) {
        for (other_name, other_path) in dirs {
            if other_name == folder_name {
                continue;
            }
            let other_manifest_path = other_path.join("anemone.json");
            if let Ok(raw) = fs::read_to_string(&other_manifest_path) {
                if let Ok(other) = serde_json::from_str::<AppManifest>(&raw) {
                    if is_valid_app_id(&other.id) && other.id == manifest.id {
                        return Err(format!(
                            "App id '{}' is already used by apps/{}",
                            manifest.id, other_name
                        ));
                    }
                }
            }
        }
    }

    // Ensure any explicitly permitted data/ or shared folders exist within workspace
    for perm in &manifest.permissions.folders {
        let normalized = normalize_rel_path(&perm.path)?;
        if normalized.starts_with("data/") || normalized == "shared" || normalized.starts_with("shared/") {
            let target = root.join(&normalized);
            let _ = fs::create_dir_all(target);
        }
    }

    let json = serde_json::to_string_pretty(manifest)
        .map_err(|e| format!("Failed serializing manifest: {e}"))?;
    fs::write(app_dir.join("anemone.json"), json)
        .map_err(|e| format!("Failed writing anemone.json: {e}"))
}

fn canonical_path(path: &Path) -> Result<PathBuf, String> {
    let canon = fs::canonicalize(path)
        .map_err(|e| format!("Failed resolving path '{}': {e}", path.display()))?;
    #[cfg(windows)]
    {
        let s = canon.to_string_lossy();
        if let Some(stripped) = s.strip_prefix(r"\\?\") {
            return Ok(PathBuf::from(stripped));
        }
    }
    Ok(canon)
}

pub fn import_folder_into_apps(root: &Path, source: &Path) -> Result<String, String> {
    if !source.is_dir() {
        return Err("Selected path is not a directory".to_string());
    }

    let canon_source = canonical_path(source)?;
    let canon_root = canonical_path(root)?;

    if canon_source.starts_with(&canon_root) {
        return Err("This folder is already inside the Anemone workspace.".to_string());
    }
    if canon_root.starts_with(&canon_source) {
        return Err("Cannot import a folder that contains the Anemone workspace.".to_string());
    }

    let base_name = canon_source
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| "Could not determine folder name".to_string())?
        .to_string();

    validate_folder_name(&base_name)?;

    let target_dir = root.join("apps").join(&base_name);
    if target_dir.exists() {
        return Err(format!(
            "An app folder named '{base_name}' already exists in apps/. Rename or remove it first."
        ));
    }

    copy_dir_recursive(&canon_source, &target_dir)?;

    Ok(base_name)
}

pub fn delete_app_folder(root: &Path, folder_name: &str) -> Result<Option<String>, String> {
    validate_folder_name(folder_name)?;
    let app_dir = root.join("apps").join(folder_name);
    if !app_dir.is_dir() {
        return Err(format!("App folder '{folder_name}' does not exist."));
    }

    let app_id = fs::read_to_string(app_dir.join("anemone.json"))
        .ok()
        .and_then(|raw| serde_json::from_str::<AppManifest>(&raw).ok())
        .map(|m| m.id);

    fs::remove_dir_all(&app_dir)
        .map_err(|e| format!("Failed removing 'apps/{folder_name}': {e}"))?;

    Ok(app_id)
}

pub(crate) fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| format!("Failed creating {}: {e}", dst.display()))?;
    for entry in fs::read_dir(src).map_err(|e| format!("Failed reading {}: {e}", src.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        // Skip heavy build/VCS artifacts and nested workspaces automatically on import copy
        if matches!(
            name_str.as_ref(),
            ".git" | "node_modules" | "target" | "__pycache__" | "AnemoneWorkspace" | ".venv" | "venv"
        ) {
            continue;
        }
        let src_path = entry.path();
        let dst_path = dst.join(&name);
        if src_path.is_dir() {
            copy_dir_recursive(&src_path, &dst_path)?;
        } else if src_path.is_file() {
            fs::copy(&src_path, &dst_path)
                .map_err(|e| format!("Failed copying {}: {e}", src_path.display()))?;
        }
    }
    Ok(())
}

pub fn create_blank_app(
    root: &Path,
    folder_name: &str,
    name: &str,
    runtime: &str,
) -> Result<(), String> {
    validate_folder_name(folder_name)?;
    let app_dir = root.join("apps").join(folder_name);
    if app_dir.exists() {
        return Err(format!("Folder '{folder_name}' already exists in apps/"));
    }
    fs::create_dir_all(&app_dir).map_err(|e| format!("Failed creating app dir: {e}"))?;

    let data_rel = format!("data/{folder_name}");
    fs::create_dir_all(root.join(&data_rel))
        .map_err(|e| format!("Failed creating app data dir: {e}"))?;

    let is_process = runtime == "process";
    let manifest = AppManifest {
        id: folder_name.to_string(),
        name: name.to_string(),
        version: "0.1.0".to_string(),
        description: String::new(),
        tags: vec![],
        runtime: if is_process {
            "process".to_string()
        } else {
            "web".to_string()
        },
        entry: if is_process {
            None
        } else {
            Some("index.html".to_string())
        },
        command: if is_process {
            Some("python main.py".to_string())
        } else {
            None
        },
        port: None,
        mode: if is_process {
            Some("console".to_string())
        } else {
            None
        },
        allow_background: true,
        permissions: AppPermissions {
            folders: vec![FolderPermission {
                path: data_rel,
                access: "read-write".to_string(),
            }],
        },
    };

    if is_process {
        let py = format!(
            "import os, time\n\nprint('Started {name} inside Anemone workspace:', os.environ.get('ANEMONE_WORKSPACE'))\n"
        );
        fs::write(app_dir.join("main.py"), py)
            .map_err(|e| format!("Failed creating main.py: {e}"))?;
    } else {
        let html = format!(
            r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="UTF-8" />
  <title>{name}</title>
  <script src="/anemone-sdk.js"></script>
  <style>
    body {{
      margin: 0;
      padding: 16px;
      font-family: "Segoe UI", system-ui, sans-serif;
      background: #14161a;
      color: #e6eaf2;
    }}
    :root[data-theme="light"] body {{
      background: #f6f7f9;
      color: #16191f;
    }}
  </style>
</head>
<body>
  <h1>{name}</h1>
  <p>Edit <code>apps/{folder_name}/index.html</code> to build this app.</p>
  <script>
    window.Anemone.theme.onChange((theme) => {{
      document.documentElement.dataset.theme = theme;
    }});
  </script>
</body>
</html>
"#
        );
        fs::write(app_dir.join("index.html"), html)
            .map_err(|e| format!("Failed creating index.html: {e}"))?;
    }

    save_app_manifest(root, folder_name, &manifest)
}

pub fn normalize_rel_path(input: &str) -> Result<String, String> {
    let trimmed = input.trim().replace('\\', "/");
    let trimmed = trimmed.trim_start_matches('/');
    let mut parts: Vec<String> = Vec::new();
    for comp in Path::new(trimmed).components() {
        match comp {
            Component::Normal(os) => {
                let s = os.to_string_lossy().to_string();
                if !s.is_empty() {
                    parts.push(s);
                }
            }
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err("Path traversal or absolute paths are not permitted".to_string());
            }
        }
    }
    if parts.is_empty() {
        return Err("Path cannot be empty".to_string());
    }
    Ok(parts.join("/"))
}

pub fn resolve_scoped_path(
    workspace_root: &Path,
    manifest: &AppManifest,
    req_rel: &str,
    write_required: bool,
) -> Result<(PathBuf, String), String> {
    let normalized = normalize_rel_path(req_rel)?;

    let mut allowed = false;
    for perm in &manifest.permissions.folders {
        let Ok(perm_norm) = normalize_rel_path(&perm.path) else {
            continue;
        };
        let matches = normalized == perm_norm || normalized.starts_with(&format!("{perm_norm}/"));
        if matches {
            if !write_required || perm.access == "read-write" {
                allowed = true;
                break;
            }
        }
    }

    if !allowed {
        return Err(format!(
            "Access denied: '{}' is not permitted for app '{}'",
            normalized, manifest.id
        ));
    }

    let full = workspace_root.join(&normalized);
    Ok((full, normalized))
}

pub fn is_permission_root(manifest: &AppManifest, normalized_rel: &str) -> bool {
    manifest.permissions.folders.iter().any(|perm| {
        normalize_rel_path(&perm.path)
            .map(|p| p == normalized_rel)
            .unwrap_or(false)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::UNIX_EPOCH;

    fn test_manifest() -> AppManifest {
        AppManifest {
            id: "gallery".to_string(),
            name: "Gallery".to_string(),
            version: "0.1.0".to_string(),
            description: String::new(),
            tags: vec!["media".to_string()],
            runtime: "web".to_string(),
            entry: Some("index.html".to_string()),
            command: None,
            port: None,
            mode: None,
            allow_background: true,
            permissions: AppPermissions {
                folders: vec![
                    FolderPermission {
                        path: "data/gallery".to_string(),
                        access: "read-write".to_string(),
                    },
                    FolderPermission {
                        path: "shared".to_string(),
                        access: "read".to_string(),
                    },
                ],
            },
        }
    }

    #[test]
    fn rejects_path_traversal_and_absolute_paths() {
        assert!(normalize_rel_path("../outside").is_err());
        assert!(normalize_rel_path("data/../secret").is_err());
        assert!(normalize_rel_path("C:\\Windows\\System32").is_err());
        assert_eq!(normalize_rel_path("data\\gallery\\img.png").unwrap(), "data/gallery/img.png");
    }

    #[test]
    fn enforces_scoped_folder_permissions() {
        let root = PathBuf::from("AnemoneWorkspace");
        let manifest = test_manifest();

        // Allowed read-write inside data/gallery
        assert!(resolve_scoped_path(&root, &manifest, "data/gallery/photo.jpg", true).is_ok());
        // Allowed read-only inside shared, denied write
        assert!(resolve_scoped_path(&root, &manifest, "shared/readme.txt", false).is_ok());
        assert!(resolve_scoped_path(&root, &manifest, "shared/readme.txt", true).is_err());
        // Denied outside granted folders
        assert!(resolve_scoped_path(&root, &manifest, "data/other-app/secret.txt", false).is_err());
        assert!(resolve_scoped_path(&root, &manifest, "apps/gallery/anemone.json", false).is_err());
    }

    #[test]
    fn protects_permission_roots_from_deletion() {
        let manifest = test_manifest();
        assert!(is_permission_root(&manifest, "data/gallery"));
        assert!(is_permission_root(&manifest, "shared"));
        assert!(!is_permission_root(&manifest, "data/gallery/sub"));
    }

    struct TempDirGuard(PathBuf);

    impl TempDirGuard {
        fn new(name: &str) -> Self {
            let nanos = std::time::SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let dir = std::env::temp_dir().join(format!(
                "anemone-test-{name}-{}-{nanos}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).expect("create temp dir");
            Self(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn import_rejects_source_inside_workspace() {
        let temp = TempDirGuard::new("import-inside");
        let ws = temp.path().join("AnemoneWorkspace");
        ensure_workspace_layout(&ws).unwrap();

        let err = import_folder_into_apps(&ws, &ws.join("apps").join("hello-anemone")).unwrap_err();
        assert!(err.contains("already inside"));
    }

    #[test]
    fn import_rejects_source_containing_workspace() {
        let temp = TempDirGuard::new("import-parent");
        let ws = temp.path().join("AnemoneWorkspace");
        ensure_workspace_layout(&ws).unwrap();

        let err = import_folder_into_apps(&ws, temp.path()).unwrap_err();
        assert!(err.contains("contains the Anemone workspace"));
    }

    #[test]
    fn import_rejects_existing_folder_name() {
        let temp = TempDirGuard::new("import-exists");
        let ws = temp.path().join("ws");
        ensure_workspace_layout(&ws).unwrap();

        let external = temp.path().join("external").join("hello-anemone");
        fs::create_dir_all(&external).unwrap();
        fs::write(external.join("index.html"), "<h1>hi</h1>").unwrap();

        let err = import_folder_into_apps(&ws, &external).unwrap_err();
        assert!(err.contains("already exists"));
    }

    #[test]
    fn scan_turns_duplicate_id_into_pending_and_keeps_unique_apps() {
        let temp = TempDirGuard::new("scan-dup");
        let ws = temp.path().join("ws");
        ensure_workspace_layout(&ws).unwrap();

        let app_a = ws.join("apps").join("a-app");
        let app_b = ws.join("apps").join("b-app");
        fs::create_dir_all(&app_a).unwrap();
        fs::create_dir_all(&app_b).unwrap();

        let m = AppManifest {
            id: "dup-id".to_string(),
            name: "Dup App".to_string(),
            version: "0.1.0".to_string(),
            description: String::new(),
            tags: vec![],
            runtime: "web".to_string(),
            entry: Some("index.html".to_string()),
            command: None,
            port: None,
            mode: None,
            allow_background: true,
            permissions: AppPermissions::default(),
        };
        let json = serde_json::to_string_pretty(&m).unwrap();
        fs::write(app_a.join("anemone.json"), &json).unwrap();
        fs::write(app_b.join("anemone.json"), &json).unwrap();

        let snap = scan_workspace(&ws, "http://127.0.0.1:9999").unwrap();
        let dup_registered: Vec<_> = snap
            .apps
            .iter()
            .filter(|a| a.manifest.id == "dup-id")
            .collect();
        assert_eq!(dup_registered.len(), 1);
        assert_eq!(dup_registered[0].folder_name, "a-app");

        let dup_pending = snap
            .pending_apps
            .iter()
            .find(|p| p.folder_name == "b-app")
            .expect("b-app should be pending");
        assert_eq!(dup_pending.reason, "duplicate-id");
        assert_eq!(dup_pending.manifest.as_ref().unwrap().id, "dup-id");
    }

    #[test]
    fn does_not_rescaffold_sample_when_config_exists() {
        let temp = TempDirGuard::new("no-rescaffold");
        let ws = temp.path().join("ws");
        ensure_workspace_layout(&ws).unwrap();

        let sample_dir = ws.join("apps").join("hello-anemone");
        assert!(sample_dir.is_dir());
        fs::remove_dir_all(&sample_dir).unwrap();

        ensure_workspace_layout(&ws).unwrap();
        assert!(!sample_dir.exists());
    }

    #[test]
    fn save_manifest_rejects_duplicate_id() {
        let temp = TempDirGuard::new("save-dup");
        let ws = temp.path().join("ws");
        ensure_workspace_layout(&ws).unwrap();

        let other = ws.join("apps").join("custom-app");
        fs::create_dir_all(&other).unwrap();
        let mut manifest = test_manifest();
        manifest.id = "hello-anemone".to_string();

        let err = save_app_manifest(&ws, "custom-app", &manifest).unwrap_err();
        assert!(err.contains("already used"));
    }

    #[test]
    fn sync_workspace_docs_creates_expected_files() {
        let temp = TempDirGuard::new("docs");
        let ws = temp.path().join("ws");
        sync_workspace_docs(&ws).unwrap();

        assert!(ws.join("AGENTS.md").is_file());
        assert!(ws.join("CLAUDE.md").is_file());
        assert!(ws.join("GEMINI.md").is_file());
        assert!(ws.join("anemone.schema.json").is_file());
        assert!(ws.join("themes").join("README.md").is_file());
    }

    #[test]
    fn scan_themes_detects_hd_and_pixel_assets() {
        let temp = TempDirGuard::new("themes");
        let ws = temp.path().join("ws");
        ensure_workspace_layout(&ws).unwrap();

        let pixel_dir = ws.join("themes").join("coral-pixel");
        fs::create_dir_all(&pixel_dir).unwrap();
        fs::write(
            pixel_dir.join("theme.json"),
            r#"{"name":"Coral Pixel","base":"dark","style":"pixel","fit":"stretch","overlayOpacity":0.25}"#,
        )
        .unwrap();
        fs::write(pixel_dir.join("canvas.png"), b"fakepng").unwrap();
        fs::write(pixel_dir.join("sidebar.png"), b"fakepng").unwrap();

        // Empty folder should be ignored
        fs::create_dir_all(ws.join("themes").join("empty-folder")).unwrap();

        let themes = scan_themes(&ws);
        assert_eq!(themes.len(), 1);
        assert_eq!(themes[0].id, "coral-pixel");
        assert_eq!(themes[0].name, "Coral Pixel");
        assert_eq!(themes[0].style, "pixel");
        assert_eq!(themes[0].fit, "stretch");
        assert_eq!(themes[0].assets.canvas.as_deref(), Some("canvas.png"));
        assert_eq!(themes[0].assets.sidebar.as_deref(), Some("sidebar.png"));
        assert_eq!(themes[0].assets.topbar, None);
    }

    #[test]
    fn delete_app_folder_removes_only_apps_child() {
        let temp = TempDirGuard::new("delete_app");
        let ws = temp.path().join("ws");
        ensure_workspace_layout(&ws).unwrap();

        let dup = ws.join("apps").join("dup-app");
        fs::create_dir_all(&dup).unwrap();
        fs::write(dup.join("index.html"), "<h1>hi</h1>").unwrap();

        assert!(delete_app_folder(&ws, "../data").is_err());
        assert!(delete_app_folder(&ws, "..").is_err());
        assert!(delete_app_folder(&ws, "nonexistent").is_err());

        delete_app_folder(&ws, "dup-app").unwrap();
        assert!(!dup.exists());
        assert!(ws.join("data").is_dir());
    }
}

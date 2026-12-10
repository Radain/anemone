mod github;
mod processes;
mod pty;
mod server;
mod workspace;

use github::GitHubRepoBranches;
use processes::{ProcessManager, ProcessStatus};
use pty::PtyManager;
use std::path::PathBuf;
use std::process::Command;
use tauri::{AppHandle, Manager, RunEvent, State};
use workspace::{AppManifest, ImportResult, WorkspaceConfig, WorkspaceSnapshot};

struct AppState {
    workspace_root: PathBuf,
    server_url: String,
    processes: ProcessManager,
    pty: PtyManager,
}

#[tauri::command]
fn get_workspace_snapshot(state: State<'_, AppState>) -> Result<WorkspaceSnapshot, String> {
    workspace::scan_workspace(&state.workspace_root, &state.server_url)
}

#[tauri::command]
fn save_workspace_config(
    state: State<'_, AppState>,
    config: WorkspaceConfig,
) -> Result<WorkspaceSnapshot, String> {
    workspace::save_config(&state.workspace_root, &config)?;
    workspace::scan_workspace(&state.workspace_root, &state.server_url)
}

#[tauri::command]
fn save_app_manifest(
    state: State<'_, AppState>,
    folder_name: String,
    manifest: AppManifest,
) -> Result<WorkspaceSnapshot, String> {
    workspace::save_app_manifest(&state.workspace_root, &folder_name, &manifest)?;
    workspace::scan_workspace(&state.workspace_root, &state.server_url)
}

#[tauri::command]
fn import_app_folder(
    state: State<'_, AppState>,
    source_path: String,
) -> Result<ImportResult, String> {
    let folder_name = workspace::import_folder_into_apps(
        &state.workspace_root,
        PathBuf::from(source_path).as_path(),
    )?;
    let snapshot = workspace::scan_workspace(&state.workspace_root, &state.server_url)?;
    Ok(ImportResult {
        snapshot,
        folder_name,
    })
}

#[tauri::command]
async fn list_github_repo_branches(repo_url: String) -> Result<GitHubRepoBranches, String> {
    tauri::async_runtime::spawn_blocking(move || github::list_repo_branches(&repo_url))
        .await
        .map_err(|e| format!("Task failed: {e}"))?
}

#[tauri::command]
async fn import_github_app(
    state: State<'_, AppState>,
    repo_url: String,
    branch: Option<String>,
) -> Result<ImportResult, String> {
    let workspace_root = state.workspace_root.clone();
    let server_url = state.server_url.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let folder_name =
            github::import_app_from_github(&workspace_root, &repo_url, branch.as_deref())?;
        let snapshot = workspace::scan_workspace(&workspace_root, &server_url)?;
        Ok(ImportResult {
            snapshot,
            folder_name,
        })
    })
    .await
    .map_err(|e| format!("Task failed: {e}"))?
}

#[tauri::command]
fn create_blank_app(
    state: State<'_, AppState>,
    folder_name: String,
    name: String,
    runtime: String,
) -> Result<WorkspaceSnapshot, String> {
    workspace::create_blank_app(&state.workspace_root, &folder_name, &name, &runtime)?;
    workspace::scan_workspace(&state.workspace_root, &state.server_url)
}

#[tauri::command]
fn delete_app_folder(
    state: State<'_, AppState>,
    folder_name: String,
) -> Result<WorkspaceSnapshot, String> {
    if let Ok(raw) = std::fs::read_to_string(
        state
            .workspace_root
            .join("apps")
            .join(&folder_name)
            .join("anemone.json"),
    ) {
        if let Ok(manifest) = serde_json::from_str::<AppManifest>(&raw) {
            let _ = state.processes.stop_process(&manifest.id);
        }
    }
    workspace::delete_app_folder(&state.workspace_root, &folder_name)?;
    workspace::scan_workspace(&state.workspace_root, &state.server_url)
}

#[tauri::command]
fn open_workspace_folder(state: State<'_, AppState>, rel_path: Option<String>) -> Result<(), String> {
    let target = match rel_path {
        Some(rel) if !rel.trim().is_empty() => {
            let safe = workspace::normalize_rel_path(&rel)?;
            state.workspace_root.join(safe)
        }
        _ => state.workspace_root.clone(),
    };

    #[cfg(windows)]
    {
        Command::new("explorer")
            .arg(&target)
            .spawn()
            .map_err(|e| format!("Failed opening Explorer: {e}"))?;
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(&target)
            .spawn()
            .map_err(|e| format!("Failed opening Finder: {e}"))?;
    }

    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(&target)
            .spawn()
            .map_err(|e| format!("Failed opening file manager: {e}"))?;
    }

    Ok(())
}

#[tauri::command]
fn start_app_process(
    app_handle: AppHandle,
    state: State<'_, AppState>,
    app_id: String,
) -> Result<ProcessStatus, String> {
    let (app_dir, manifest) = workspace::find_app_by_id(&state.workspace_root, &app_id)
        .ok_or_else(|| format!("App '{app_id}' not found"))?;
    state.processes.start_process(
        app_handle,
        &state.workspace_root,
        &app_dir,
        &state.server_url,
        &manifest,
    )
}

#[tauri::command]
fn stop_app_process(state: State<'_, AppState>, app_id: String) -> Result<(), String> {
    state.processes.stop_process(&app_id)
}

#[tauri::command]
fn list_running_processes(state: State<'_, AppState>) -> Vec<ProcessStatus> {
    state.processes.list_running()
}

#[tauri::command]
fn pty_spawn(
    app_handle: AppHandle,
    state: State<'_, AppState>,
    session_id: String,
    cols: u16,
    rows: u16,
) -> Result<(), String> {
    state
        .pty
        .spawn(app_handle, session_id, cols, rows, &state.workspace_root)
}

#[tauri::command]
fn pty_write(state: State<'_, AppState>, session_id: String, data: String) -> Result<(), String> {
    state.pty.write(&session_id, &data)
}

#[tauri::command]
fn pty_resize(
    state: State<'_, AppState>,
    session_id: String,
    cols: u16,
    rows: u16,
) -> Result<(), String> {
    state.pty.resize(&session_id, cols, rows)
}

#[tauri::command]
fn pty_kill(state: State<'_, AppState>, session_id: String) -> Result<(), String> {
    state.pty.kill(&session_id)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let workspace_root = workspace::resolve_workspace_root();
    workspace::ensure_workspace_layout(&workspace_root)
        .expect("Failed initializing AnemoneWorkspace");
    workspace::sync_workspace_docs(&workspace_root)
        .expect("Failed syncing AnemoneWorkspace docs");

    let server_url = server::start_local_server(workspace_root.clone())
        .expect("Failed starting local Anemone server");

    let app_state = AppState {
        workspace_root,
        server_url,
        processes: ProcessManager::default(),
        pty: PtyManager::default(),
    };

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(app_state)
        .setup(|app| {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.show();
                let _ = win.unminimize();
                let _ = win.set_focus();
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_workspace_snapshot,
            save_workspace_config,
            save_app_manifest,
            import_app_folder,
            list_github_repo_branches,
            import_github_app,
            create_blank_app,
            delete_app_folder,
            open_workspace_folder,
            start_app_process,
            stop_app_process,
            list_running_processes,
            pty_spawn,
            pty_write,
            pty_resize,
            pty_kill,
        ])
        .build(tauri::generate_context!())
        .expect("Error while building Anemone");

    app.run(|app_handle, event| {
        if let RunEvent::Exit = event {
            let state = app_handle.state::<AppState>();
            state.processes.stop_all();
            state.pty.kill_all();
        }
    });
}

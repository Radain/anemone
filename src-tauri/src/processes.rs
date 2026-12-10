use crate::workspace::AppManifest;
use serde::Serialize;
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use tauri::{AppHandle, Emitter};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessStatus {
    pub app_id: String,
    pub pid: u32,
    pub running: bool,
    pub port: Option<u16>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProcLogEvent {
    app_id: String,
    stream: String,
    line: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProcExitEvent {
    app_id: String,
    code: Option<i32>,
}

struct RunningProcess {
    pid: u32,
    port: Option<u16>,
    child: Arc<Mutex<Child>>,
}

#[derive(Default)]
pub struct ProcessManager {
    processes: Arc<Mutex<HashMap<String, RunningProcess>>>,
}

impl ProcessManager {
    pub fn start_process(
        &self,
        app_handle: AppHandle,
        workspace_root: &Path,
        app_dir: &Path,
        server_url: &str,
        manifest: &AppManifest,
    ) -> Result<ProcessStatus, String> {
        let mut map = self
            .processes
            .lock()
            .map_err(|_| "Process lock poisoned".to_string())?;

        if let Some(existing) = map.get(&manifest.id) {
            return Ok(ProcessStatus {
                app_id: manifest.id.clone(),
                pid: existing.pid,
                running: true,
                port: existing.port,
            });
        }

        let command_str = manifest
            .command
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "Process app has no command configured in anemone.json".to_string())?;

        #[cfg(windows)]
        let mut cmd = {
            let mut c = Command::new("cmd");
            c.args(["/C", command_str]);
            c.creation_flags(CREATE_NO_WINDOW);
            c
        };

        #[cfg(not(windows))]
        let mut cmd = {
            let mut c = Command::new("sh");
            c.args(["-c", command_str]);
            c
        };

        cmd.current_dir(app_dir)
            .env("ANEMONE_APP_ID", &manifest.id)
            .env("ANEMONE_WORKSPACE", workspace_root)
            .env("ANEMONE_API_URL", server_url)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        if let Some(port) = manifest.port {
            cmd.env("PORT", port.to_string());
        }

        let mut child = cmd
            .spawn()
            .map_err(|e| format!("Failed to spawn process '{}': {e}", command_str))?;

        let pid = child.id();
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        let child_arc = Arc::new(Mutex::new(child));

        let _ = app_handle.emit(
            "proc-log",
            ProcLogEvent {
                app_id: manifest.id.clone(),
                stream: "system".to_string(),
                line: format!("Started (PID {pid}): {command_str}"),
            },
        );

        if let Some(out) = stdout {
            let handle = app_handle.clone();
            let app_id = manifest.id.clone();
            thread::spawn(move || {
                let reader = BufReader::new(out);
                for line in reader.lines().map_while(Result::ok) {
                    let _ = handle.emit(
                        "proc-log",
                        ProcLogEvent {
                            app_id: app_id.clone(),
                            stream: "stdout".to_string(),
                            line,
                        },
                    );
                }
            });
        }

        if let Some(err) = stderr {
            let handle = app_handle.clone();
            let app_id = manifest.id.clone();
            thread::spawn(move || {
                let reader = BufReader::new(err);
                for line in reader.lines().map_while(Result::ok) {
                    let _ = handle.emit(
                        "proc-log",
                        ProcLogEvent {
                            app_id: app_id.clone(),
                            stream: "stderr".to_string(),
                            line,
                        },
                    );
                }
            });
        }

        // Exit watcher thread
        let processes_ref = Arc::clone(&self.processes);
        let child_watch = Arc::clone(&child_arc);
        let handle_watch = app_handle.clone();
        let app_id_watch = manifest.id.clone();
        thread::spawn(move || loop {
            thread::sleep(std::time::Duration::from_millis(350));
            let exited = {
                let mut guard = match child_watch.lock() {
                    Ok(g) => g,
                    Err(_) => break,
                };
                match guard.try_wait() {
                    Ok(Some(status)) => Some(status.code()),
                    Ok(None) => None,
                    Err(_) => Some(None),
                }
            };

            if let Some(code) = exited {
                if let Ok(mut map_guard) = processes_ref.lock() {
                    if map_guard.get(&app_id_watch).map(|p| p.pid) == Some(pid) {
                        map_guard.remove(&app_id_watch);
                    }
                }
                let _ = handle_watch.emit(
                    "proc-log",
                    ProcLogEvent {
                        app_id: app_id_watch.clone(),
                        stream: "system".to_string(),
                        line: format!("Process exited (code: {:?})", code),
                    },
                );
                let _ = handle_watch.emit(
                    "proc-exit",
                    ProcExitEvent {
                        app_id: app_id_watch,
                        code,
                    },
                );
                break;
            }
        });

        map.insert(
            manifest.id.clone(),
            RunningProcess {
                pid,
                port: manifest.port,
                child: child_arc,
            },
        );

        Ok(ProcessStatus {
            app_id: manifest.id.clone(),
            pid,
            running: true,
            port: manifest.port,
        })
    }

    pub fn stop_process(&self, app_id: &str) -> Result<(), String> {
        let removed = {
            let mut map = self
                .processes
                .lock()
                .map_err(|_| "Process lock poisoned".to_string())?;
            map.remove(app_id)
        };

        if let Some(proc_info) = removed {
            kill_tree(proc_info.pid, &proc_info.child);
        }
        Ok(())
    }

    pub fn list_running(&self) -> Vec<ProcessStatus> {
        let Ok(map) = self.processes.lock() else {
            return vec![];
        };
        map.iter()
            .map(|(app_id, proc_info)| ProcessStatus {
                app_id: app_id.clone(),
                pid: proc_info.pid,
                running: true,
                port: proc_info.port,
            })
            .collect()
    }

    pub fn stop_all(&self) {
        let items: Vec<RunningProcess> = {
            let Ok(mut map) = self.processes.lock() else {
                return;
            };
            map.drain().map(|(_, v)| v).collect()
        };
        for p in items {
            kill_tree(p.pid, &p.child);
        }
    }
}

fn kill_tree(pid: u32, child: &Arc<Mutex<Child>>) {
    #[cfg(windows)]
    {
        let mut killer = Command::new("taskkill");
        killer.args(["/F", "/T", "/PID", &pid.to_string()]);
        killer.creation_flags(CREATE_NO_WINDOW);
        let _ = killer.status();
    }
    if let Ok(mut guard) = child.lock() {
        let _ = guard.kill();
    }
}

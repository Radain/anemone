use crate::workspace::{
    find_app_by_id, is_permission_root, normalize_rel_path, resolve_scoped_path,
    validate_folder_name,
};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use tiny_http::{Header, ListenAddr, Method, Request, Response, Server, StatusCode};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FsEntry {
    name: String,
    path: String,
    is_dir: bool,
    size: u64,
}

const ANEMONE_SDK_JS: &str = r#"(function () {
  if (window.Anemone) return;

  function detectAppId() {
    const match = window.location.pathname.match(/^\/app\/([^/]+)/);
    if (match) return decodeURIComponent(match[1]);
    const params = new URLSearchParams(window.location.search);
    const paramId = params.get('anemoneAppId');
    if (paramId) {
      try { sessionStorage.setItem('anemone:appId', paramId); } catch (_) {}
      return paramId;
    }
    try {
      const stored = sessionStorage.getItem('anemone:appId');
      if (stored) return stored;
    } catch (_) {}
    return 'unknown';
  }

  function detectOrigin() {
    const script = document.currentScript;
    if (script && script.src) {
      try { return new URL(script.src).origin; } catch (_) {}
    }
    return window.location.origin;
  }

  const appId = detectAppId();
  const apiOrigin = detectOrigin();
  const busListeners = new Map();
  const themeListeners = new Set();
  let currentTheme = 'dark';

  window.addEventListener('message', (event) => {
    const msg = event.data;
    if (!msg || typeof msg !== 'object') return;
    if (msg.type === 'anemone:theme' && typeof msg.theme === 'string') {
      currentTheme = msg.theme;
      for (const cb of themeListeners) {
        try { cb(currentTheme); } catch (_) {}
      }
    } else if (msg.type === 'anemone:bus' && typeof msg.channel === 'string') {
      const set = busListeners.get(msg.channel);
      if (set) {
        for (const cb of set) {
          try { cb({ from: msg.from, channel: msg.channel, payload: msg.payload }); } catch (_) {}
        }
      }
    }
  });

  if (window.parent && window.parent !== window) {
    window.parent.postMessage({ type: 'anemone:ready', appId }, '*');
  }

  async function apiFetch(path, options) {
    const res = await fetch(`${apiOrigin}${path}`, options);
    if (!res.ok) {
      const text = await res.text();
      throw new Error(text || `HTTP ${res.status}`);
    }
    return res;
  }

  window.Anemone = {
    appId,
    apiOrigin,
    async info() {
      const res = await apiFetch(`/api/app/${encodeURIComponent(appId)}/info`);
      return res.json();
    },
    fs: {
      async list(relPath) {
        const res = await apiFetch(`/api/fs/${encodeURIComponent(appId)}/list?path=${encodeURIComponent(relPath)}`);
        return res.json();
      },
      async read(relPath) {
        const res = await apiFetch(`/api/fs/${encodeURIComponent(appId)}/read?path=${encodeURIComponent(relPath)}`);
        return res.text();
      },
      async write(relPath, content) {
        await apiFetch(`/api/fs/${encodeURIComponent(appId)}/write?path=${encodeURIComponent(relPath)}`, {
          method: 'POST',
          body: content,
        });
      },
      async mkdir(relPath) {
        await apiFetch(`/api/fs/${encodeURIComponent(appId)}/mkdir?path=${encodeURIComponent(relPath)}`, {
          method: 'POST',
        });
      },
      async remove(relPath) {
        await apiFetch(`/api/fs/${encodeURIComponent(appId)}/remove?path=${encodeURIComponent(relPath)}`, {
          method: 'DELETE',
        });
      },
    },
    bus: {
      emit(channel, payload) {
        if (window.parent && window.parent !== window) {
          window.parent.postMessage({ type: 'anemone:bus:emit', from: appId, channel, payload }, '*');
        }
      },
      on(channel, cb) {
        if (!busListeners.has(channel)) busListeners.set(channel, new Set());
        busListeners.get(channel).add(cb);
        return () => {
          const set = busListeners.get(channel);
          if (set) set.delete(cb);
        };
      },
    },
    theme: {
      current() {
        return currentTheme;
      },
      onChange(cb) {
        themeListeners.add(cb);
        try { cb(currentTheme); } catch (_) {}
        return () => themeListeners.delete(cb);
      },
    },
  };
})();
"#;

pub fn start_local_server(workspace_root: PathBuf) -> Result<String, String> {
    let server = Server::http("127.0.0.1:0")
        .map_err(|e| format!("Failed starting local HTTP server: {e}"))?;

    #[allow(unreachable_patterns)]
    let port = match server.server_addr() {
        ListenAddr::IP(addr) => addr.port(),
        _ => return Err("Unexpected server listen address".to_string()),
    };

    let url = format!("http://127.0.0.1:{port}");

    thread::spawn(move || {
        for request in server.incoming_requests() {
            handle_request(request, &workspace_root);
        }
    });

    Ok(url)
}

fn cors_headers() -> Vec<Header> {
    vec![
        Header::from_bytes("Access-Control-Allow-Origin", "*").unwrap(),
        Header::from_bytes("Access-Control-Allow-Methods", "GET, POST, DELETE, OPTIONS").unwrap(),
        Header::from_bytes("Access-Control-Allow-Headers", "Content-Type").unwrap(),
        Header::from_bytes("Cache-Control", "no-store").unwrap(),
    ]
}

fn respond_text(request: Request, status: u16, content_type: &str, body: impl Into<String>) {
    let mut res = Response::from_string(body.into()).with_status_code(StatusCode(status));
    if let Ok(h) = Header::from_bytes("Content-Type", content_type) {
        res.add_header(h);
    }
    for h in cors_headers() {
        res.add_header(h);
    }
    let _ = request.respond(res);
}

fn respond_bytes(request: Request, status: u16, content_type: &str, body: Vec<u8>) {
    let mut res = Response::from_data(body).with_status_code(StatusCode(status));
    if let Ok(h) = Header::from_bytes("Content-Type", content_type) {
        res.add_header(h);
    }
    for h in cors_headers() {
        res.add_header(h);
    }
    let _ = request.respond(res);
}

fn handle_request(request: Request, workspace_root: &Path) {
    if request.method() == &Method::Options {
        respond_text(request, 204, "text/plain; charset=utf-8", "");
        return;
    }

    let raw_url = request.url().to_string();
    let (path_part, query_part) = match raw_url.split_once('?') {
        Some((p, q)) => (p, Some(q)),
        None => (raw_url.as_str(), None),
    };

    if path_part == "/anemone-sdk.js" {
        respond_text(
            request,
            200,
            "application/javascript; charset=utf-8",
            ANEMONE_SDK_JS,
        );
        return;
    }

    if let Some(rest) = path_part.strip_prefix("/app/") {
        serve_static_app(request, workspace_root, rest);
        return;
    }

    if let Some(rest) = path_part.strip_prefix("/themes/") {
        serve_theme_asset(request, workspace_root, rest);
        return;
    }

    if let Some(rest) = path_part.strip_prefix("/api/app/") {
        if let Some(app_id_raw) = rest.strip_suffix("/info") {
            let app_id = percent_decode(app_id_raw);
            match find_app_by_id(workspace_root, &app_id) {
                Some((_, manifest)) => {
                    let body = serde_json::to_string(&manifest).unwrap_or_else(|_| "{}".to_string());
                    respond_text(request, 200, "application/json; charset=utf-8", body);
                }
                None => respond_text(request, 404, "text/plain; charset=utf-8", "App not found"),
            }
            return;
        }
    }

    if let Some(rest) = path_part.strip_prefix("/api/fs/") {
        handle_fs_api(request, workspace_root, rest, query_part);
        return;
    }

    respond_text(request, 404, "text/plain; charset=utf-8", "Not Found");
}

fn serve_static_app(request: Request, workspace_root: &Path, rest: &str) {
    let (app_id_raw, sub_path_raw) = match rest.split_once('/') {
        Some((id, sub)) => (id, sub),
        None => (rest, ""),
    };
    let app_id = percent_decode(app_id_raw);
    let Some((app_dir, manifest)) = find_app_by_id(workspace_root, &app_id) else {
        respond_text(request, 404, "text/plain; charset=utf-8", "App not registered");
        return;
    };

    let rel = if sub_path_raw.is_empty() {
        manifest.entry.unwrap_or_else(|| "index.html".to_string())
    } else {
        percent_decode(sub_path_raw)
    };

    let safe_rel = match normalize_rel_path(&rel) {
        Ok(p) => p,
        Err(err) => {
            respond_text(request, 403, "text/plain; charset=utf-8", err);
            return;
        }
    };

    let mut target = app_dir.join(&safe_rel);
    if target.is_dir() {
        target = target.join("index.html");
    }

    if !target.is_file() {
        respond_text(request, 404, "text/plain; charset=utf-8", "File not found");
        return;
    }

    match fs::read(&target) {
        Ok(bytes) => {
            let mime = mime_guess::from_path(&target).first_or_octet_stream();
            respond_bytes(request, 200, mime.as_ref(), bytes);
        }
        Err(err) => respond_text(request, 500, "text/plain; charset=utf-8", err.to_string()),
    }
}

fn serve_theme_asset(request: Request, workspace_root: &Path, rest: &str) {
    let Some((theme_id_raw, file_raw)) = rest.split_once('/') else {
        respond_text(request, 400, "text/plain; charset=utf-8", "Invalid theme asset path");
        return;
    };

    let theme_id = percent_decode(theme_id_raw);
    if validate_folder_name(&theme_id).is_err() {
        respond_text(request, 403, "text/plain; charset=utf-8", "Invalid theme id");
        return;
    }

    let file_rel = match normalize_rel_path(&percent_decode(file_raw)) {
        Ok(p) => p,
        Err(err) => {
            respond_text(request, 403, "text/plain; charset=utf-8", err);
            return;
        }
    };

    let target = workspace_root.join("themes").join(&theme_id).join(&file_rel);
    if !target.is_file() {
        respond_text(request, 404, "text/plain; charset=utf-8", "Theme asset not found");
        return;
    }

    match fs::read(&target) {
        Ok(bytes) => {
            let mime = mime_guess::from_path(&target).first_or_octet_stream();
            respond_bytes(request, 200, mime.as_ref(), bytes);
        }
        Err(err) => respond_text(request, 500, "text/plain; charset=utf-8", err.to_string()),
    }
}

fn handle_fs_api(
    mut request: Request,
    workspace_root: &Path,
    rest: &str,
    query_part: Option<&str>,
) {
    let Some((app_id_raw, action)) = rest.split_once('/') else {
        respond_text(request, 400, "text/plain; charset=utf-8", "Invalid fs route");
        return;
    };

    let app_id = percent_decode(app_id_raw);
    let Some((_, manifest)) = find_app_by_id(workspace_root, &app_id) else {
        respond_text(request, 404, "text/plain; charset=utf-8", "App not found");
        return;
    };

    let Some(req_path) = query_param(query_part, "path") else {
        respond_text(
            request,
            400,
            "text/plain; charset=utf-8",
            "Missing 'path' query parameter",
        );
        return;
    };

    match (request.method(), action) {
        (&Method::Get, "list") => {
            let (full, norm) = match resolve_scoped_path(workspace_root, &manifest, &req_path, false) {
                Ok(v) => v,
                Err(err) => {
                    respond_text(request, 403, "text/plain; charset=utf-8", err);
                    return;
                }
            };
            if !full.is_dir() {
                respond_text(request, 404, "text/plain; charset=utf-8", "Directory not found");
                return;
            }
            let mut entries = Vec::new();
            match fs::read_dir(&full) {
                Ok(rd) => {
                    for entry in rd.flatten() {
                        let meta = match entry.metadata() {
                            Ok(m) => m,
                            Err(_) => continue,
                        };
                        let name = entry.file_name().to_string_lossy().to_string();
                        entries.push(FsEntry {
                            path: format!("{norm}/{name}"),
                            name,
                            is_dir: meta.is_dir(),
                            size: meta.len(),
                        });
                    }
                    entries.sort_by(|a, b| {
                        b.is_dir
                            .cmp(&a.is_dir)
                            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
                    });
                    let json = serde_json::to_string(&entries).unwrap_or_else(|_| "[]".to_string());
                    respond_text(request, 200, "application/json; charset=utf-8", json);
                }
                Err(err) => respond_text(request, 500, "text/plain; charset=utf-8", err.to_string()),
            }
        }
        (&Method::Get, "read") => {
            let (full, _) = match resolve_scoped_path(workspace_root, &manifest, &req_path, false) {
                Ok(v) => v,
                Err(err) => {
                    respond_text(request, 403, "text/plain; charset=utf-8", err);
                    return;
                }
            };
            if !full.is_file() {
                respond_text(request, 404, "text/plain; charset=utf-8", "File not found");
                return;
            }
            match fs::read(&full) {
                Ok(bytes) => {
                    let mime = mime_guess::from_path(&full).first_or_octet_stream();
                    respond_bytes(request, 200, mime.as_ref(), bytes);
                }
                Err(err) => respond_text(request, 500, "text/plain; charset=utf-8", err.to_string()),
            }
        }
        (&Method::Post, "write") => {
            let (full, _) = match resolve_scoped_path(workspace_root, &manifest, &req_path, true) {
                Ok(v) => v,
                Err(err) => {
                    respond_text(request, 403, "text/plain; charset=utf-8", err);
                    return;
                }
            };
            let mut body = Vec::new();
            if let Err(err) = request.as_reader().read_to_end(&mut body) {
                respond_text(request, 400, "text/plain; charset=utf-8", err.to_string());
                return;
            }
            if let Some(parent) = full.parent() {
                let _ = fs::create_dir_all(parent);
            }
            match fs::write(&full, body) {
                Ok(_) => respond_text(request, 200, "application/json; charset=utf-8", r#"{"ok":true}"#),
                Err(err) => respond_text(request, 500, "text/plain; charset=utf-8", err.to_string()),
            }
        }
        (&Method::Post, "mkdir") => {
            let (full, _) = match resolve_scoped_path(workspace_root, &manifest, &req_path, true) {
                Ok(v) => v,
                Err(err) => {
                    respond_text(request, 403, "text/plain; charset=utf-8", err);
                    return;
                }
            };
            match fs::create_dir_all(&full) {
                Ok(_) => respond_text(request, 200, "application/json; charset=utf-8", r#"{"ok":true}"#),
                Err(err) => respond_text(request, 500, "text/plain; charset=utf-8", err.to_string()),
            }
        }
        (&Method::Delete, "remove") => {
            let (full, norm) = match resolve_scoped_path(workspace_root, &manifest, &req_path, true) {
                Ok(v) => v,
                Err(err) => {
                    respond_text(request, 403, "text/plain; charset=utf-8", err);
                    return;
                }
            };
            if is_permission_root(&manifest, &norm) {
                respond_text(
                    request,
                    403,
                    "text/plain; charset=utf-8",
                    "Cannot remove a permission root directory",
                );
                return;
            }
            let res = if full.is_dir() {
                fs::remove_dir(&full)
            } else {
                fs::remove_file(&full)
            };
            match res {
                Ok(_) => respond_text(request, 200, "application/json; charset=utf-8", r#"{"ok":true}"#),
                Err(err) => respond_text(request, 500, "text/plain; charset=utf-8", err.to_string()),
            }
        }
        _ => respond_text(
            request,
            405,
            "text/plain; charset=utf-8",
            "Method or action not allowed",
        ),
    }
}

fn query_param(query: Option<&str>, key: &str) -> Option<String> {
    let q = query?;
    for pair in q.split('&') {
        let (k, v) = pair.split_once('=')?;
        if k == key {
            return Some(percent_decode(v));
        }
    }
    None
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let h1 = (bytes[i + 1] as char).to_digit(16);
            let h2 = (bytes[i + 2] as char).to_digit(16);
            if let (Some(a), Some(b)) = (h1, h2) {
                out.push(((a << 4) | b) as u8);
                i += 3;
                continue;
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

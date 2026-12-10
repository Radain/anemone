use crate::workspace::{self, AppManifest};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedGitHubRepo {
    pub owner: String,
    pub repo: String,
    pub branch: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitHubBranchInfo {
    pub name: String,
    pub sha: String,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitHubRepoBranches {
    pub owner: String,
    pub repo: String,
    pub requested_branch: Option<String>,
    pub branches: Vec<GitHubBranchInfo>,
}

#[derive(Debug, Deserialize)]
struct ApiBranch {
    name: String,
    commit: ApiCommit,
}

#[derive(Debug, Deserialize)]
struct ApiCommit {
    sha: String,
}

#[derive(Debug, Deserialize)]
struct ApiRepoInfo {
    default_branch: Option<String>,
}

fn is_valid_github_segment(s: &str) -> bool {
    !s.is_empty()
        && s != "."
        && s != ".."
        && !s.starts_with('-')
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

fn is_valid_branch_name(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('-')
        && !s.starts_with('/')
        && !s.ends_with('/')
        && !s.contains("..")
        && !s.contains("//")
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'/'))
}

pub fn parse_github_repo_input(input: &str) -> Result<ParsedGitHubRepo, String> {
    let mut raw = input.trim();
    if raw.is_empty() {
        return Err("GitHub repository URL or owner/repo cannot be empty.".to_string());
    }

    let had_scheme = if let Some(rest) = raw.strip_prefix("https://") {
        raw = rest;
        true
    } else if let Some(rest) = raw.strip_prefix("http://") {
        raw = rest;
        true
    } else {
        false
    };

    if let Some(rest) = raw.strip_prefix("www.github.com/") {
        raw = rest;
    } else if let Some(rest) = raw.strip_prefix("github.com/") {
        raw = rest;
    } else if had_scheme || raw.contains("://") {
        return Err("Only GitHub repositories (owner/repo or https://github.com/owner/repo) are supported.".to_string());
    }

    let raw = raw
        .split(['?', '#'])
        .next()
        .unwrap_or("")
        .trim_matches('/');

    let parts: Vec<&str> = raw.split('/').filter(|p| !p.is_empty()).collect();
    if parts.len() < 2 {
        return Err("Expected format 'owner/repo' or 'https://github.com/owner/repo'.".to_string());
    }

    let owner = parts[0].to_string();
    let repo = parts[1].strip_suffix(".git").unwrap_or(parts[1]).to_string();

    if !is_valid_github_segment(&owner) || !is_valid_github_segment(&repo) {
        return Err("Invalid GitHub owner or repository name.".to_string());
    }

    let branch = if parts.len() >= 4 && parts[2] == "tree" {
        let b = parts[3..].join("/");
        if !is_valid_branch_name(&b) {
            return Err("Invalid GitHub branch name.".to_string());
        }
        Some(b)
    } else {
        None
    };

    Ok(ParsedGitHubRepo {
        owner,
        repo,
        branch,
    })
}

fn sanitize_folder_name(raw: &str) -> String {
    let mut out = String::new();
    for ch in raw.chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() || lower == '-' || lower == '_' {
            out.push(lower);
        } else if lower == '/' || lower == '.' || lower == ' ' {
            out.push('-');
        }
    }
    let trimmed = out.trim_matches(['-', '_']).to_string();
    if trimmed.is_empty() {
        "github-app".to_string()
    } else {
        trimmed
    }
}

fn run_hidden(program: &str, args: &[&str]) -> Result<std::process::Output, String> {
    let mut cmd = Command::new(program);
    cmd.args(args);
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.output()
        .map_err(|e| format!("Failed to run '{program}': {e}"))
}

fn curl_binary() -> &'static str {
    if cfg!(windows) {
        "curl.exe"
    } else {
        "curl"
    }
}

fn run_curl(extra_args: &[&str]) -> Result<std::process::Output, String> {
    let mut args: Vec<String> = vec!["-fsSL".to_string()];
    #[cfg(windows)]
    {
        args.push("--ssl-revoke-best-effort".to_string());
    }
    if let Ok(ca) = std::env::var("SSL_CERT_FILE") {
        let ca_trimmed = ca.trim();
        if !ca_trimmed.is_empty() && Path::new(ca_trimmed).is_file() {
            args.push("--cacert".to_string());
            args.push(ca_trimmed.to_string());
        }
    }
    for a in extra_args {
        args.push((*a).to_string());
    }
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    run_hidden(curl_binary(), &arg_refs)
}

fn tar_binary() -> &'static str {
    if cfg!(windows) {
        "tar.exe"
    } else {
        "tar"
    }
}

pub fn list_repo_branches(repo_input: &str) -> Result<GitHubRepoBranches, String> {
    let parsed = parse_github_repo_input(repo_input)?;
    let url = format!(
        "https://api.github.com/repos/{}/{}/branches?per_page=100",
        parsed.owner, parsed.repo
    );

    let output = run_curl(&[
        "-H",
        "Accept: application/vnd.github+json",
        "-H",
        "User-Agent: Anemone-Desktop/0.1",
        &url,
    ])?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            format!(
                "Could not load branches for {}/{}. Verify the repository is public and exists.",
                parsed.owner, parsed.repo
            )
        } else {
            format!(
                "Could not load branches for {}/{}: {stderr}",
                parsed.owner, parsed.repo
            )
        });
    }

    let api_branches: Vec<ApiBranch> = serde_json::from_slice(&output.stdout)
        .map_err(|e| format!("Failed parsing GitHub branches response: {e}"))?;

    let mut branches: Vec<GitHubBranchInfo> = api_branches
        .into_iter()
        .map(|b| {
            let is_default = b.name == "main" || b.name == "master";
            GitHubBranchInfo {
                name: b.name,
                sha: b.commit.sha,
                is_default,
            }
        })
        .collect();

    // Put non-default app branches first, then default branch(es), alphabetically within each group
    branches.sort_by(|a, b| {
        a.is_default
            .cmp(&b.is_default)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    Ok(GitHubRepoBranches {
        owner: parsed.owner,
        repo: parsed.repo,
        requested_branch: parsed.branch,
        branches,
    })
}

fn fetch_default_branch(owner: &str, repo: &str) -> Result<String, String> {
    let url = format!("https://api.github.com/repos/{owner}/{repo}");
    let output = run_curl(&[
        "-H",
        "Accept: application/vnd.github+json",
        "-H",
        "User-Agent: Anemone-Desktop/0.1",
        &url,
    ])?;
    if !output.status.success() {
        return Ok("main".to_string());
    }
    let info: ApiRepoInfo = serde_json::from_slice(&output.stdout).unwrap_or(ApiRepoInfo {
        default_branch: None,
    });
    Ok(info.default_branch.unwrap_or_else(|| "main".to_string()))
}

struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn resolve_repo_and_branch(
    repo_input: &str,
    branch_override: Option<&str>,
) -> Result<ParsedGitHubRepo, String> {
    if let Some(b) = branch_override.map(str::trim).filter(|s| !s.is_empty()) {
        if b.contains("github.com/") || b.starts_with("http://") || b.starts_with("https://") {
            return parse_github_repo_input(b);
        }
        let mut parsed = parse_github_repo_input(repo_input)?;
        if !is_valid_branch_name(b) {
            return Err("Invalid branch name.".to_string());
        }
        parsed.branch = Some(b.to_string());
        return Ok(parsed);
    }
    parse_github_repo_input(repo_input)
}

pub fn import_app_from_github(
    workspace_root: &Path,
    repo_input: &str,
    branch_override: Option<&str>,
) -> Result<String, String> {
    let parsed = resolve_repo_and_branch(repo_input, branch_override)?;

    let branch = match parsed.branch {
        Some(b) => b,
        None => fetch_default_branch(&parsed.owner, &parsed.repo)?,
    };

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_dir = std::env::temp_dir().join(format!(
        "anemone-gh-{}-{}",
        std::process::id(),
        nonce
    ));
    let extract_dir = tmp_dir.join("extracted");
    fs::create_dir_all(&extract_dir)
        .map_err(|e| format!("Failed creating temporary directory: {e}"))?;
    let _guard = TempDirGuard(tmp_dir.clone());

    let tarball_path = tmp_dir.join("archive.tar.gz");
    let archive_url = format!(
        "https://github.com/{}/{}/archive/refs/heads/{}.tar.gz",
        parsed.owner, parsed.repo, branch
    );

    let tarball_str = tarball_path.to_string_lossy().to_string();
    let dl = run_curl(&[
        "-H",
        "User-Agent: Anemone-Desktop/0.1",
        "-o",
        &tarball_str,
        &archive_url,
    ])?;

    if !dl.status.success() {
        let stderr = String::from_utf8_lossy(&dl.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            format!(
                "Failed downloading {}/{} (branch '{}'). Verify it exists and is public.",
                parsed.owner, parsed.repo, branch
            )
        } else {
            format!(
                "Failed downloading {}/{} (branch '{}'): {stderr}",
                parsed.owner, parsed.repo, branch
            )
        });
    }

    let extract_str = extract_dir.to_string_lossy().to_string();
    let untar = run_hidden(tar_binary(), &["-xzf", &tarball_str, "-C", &extract_str])?;
    if !untar.status.success() {
        let stderr = String::from_utf8_lossy(&untar.stderr).trim().to_string();
        return Err(format!("Failed extracting downloaded archive: {stderr}"));
    }

    // GitHub archives extract into a single top-level directory: <repo>-<branch>
    let mut top_dirs: Vec<PathBuf> = Vec::new();
    for entry in fs::read_dir(&extract_dir)
        .map_err(|e| format!("Failed reading extracted directory: {e}"))?
    {
        let entry = entry.map_err(|e| e.to_string())?;
        if entry.path().is_dir() {
            top_dirs.push(entry.path());
        }
    }

    let source_dir = if top_dirs.len() == 1 {
        top_dirs.remove(0)
    } else {
        extract_dir
    };

    // Determine folder name: prefer valid manifest.id if anemone.json is present
    let parsed_manifest = fs::read_to_string(source_dir.join("anemone.json"))
        .ok()
        .and_then(|raw| serde_json::from_str::<AppManifest>(&raw).ok());

    let folder_name = match parsed_manifest.as_ref() {
        Some(m) if workspace::is_valid_app_id(&m.id) => m.id.clone(),
        _ => {
            if branch != "main" && branch != "master" {
                sanitize_folder_name(&branch)
            } else {
                sanitize_folder_name(&parsed.repo)
            }
        }
    };

    workspace::validate_folder_name(&folder_name)?;

    let target_dir = workspace_root.join("apps").join(&folder_name);
    if target_dir.exists() {
        return Err(format!(
            "An app folder named '{folder_name}' already exists in apps/. Remove or rename it first."
        ));
    }

    workspace::copy_dir_recursive(&source_dir, &target_dir)?;

    // Ensure any declared workspace data/shared folders exist
    if let Some(manifest) = parsed_manifest {
        for perm in &manifest.permissions.folders {
            if let Ok(normalized) = workspace::normalize_rel_path(&perm.path) {
                if normalized.starts_with("data/")
                    || normalized == "shared"
                    || normalized.starts_with("shared/")
                {
                    let _ = fs::create_dir_all(workspace_root.join(&normalized));
                }
            }
        }
    }

    Ok(folder_name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_shorthand_and_urls() {
        assert_eq!(
            parse_github_repo_input("Radain/anemone-apps").unwrap(),
            ParsedGitHubRepo {
                owner: "Radain".into(),
                repo: "anemone-apps".into(),
                branch: None,
            }
        );

        assert_eq!(
            parse_github_repo_input("https://github.com/Radain/anemone-apps.git").unwrap(),
            ParsedGitHubRepo {
                owner: "Radain".into(),
                repo: "anemone-apps".into(),
                branch: None,
            }
        );

        assert_eq!(
            parse_github_repo_input("https://github.com/Radain/anemone-apps/tree/marin-elefan")
                .unwrap(),
            ParsedGitHubRepo {
                owner: "Radain".into(),
                repo: "anemone-apps".into(),
                branch: Some("marin-elefan".into()),
            }
        );

        assert_eq!(
            parse_github_repo_input("https://github.com/user/repo/tree/apps/my-tool?tab=readme")
                .unwrap(),
            ParsedGitHubRepo {
                owner: "user".into(),
                repo: "repo".into(),
                branch: Some("apps/my-tool".into()),
            }
        );
    }

    #[test]
    fn rejects_invalid_inputs_and_traversal() {
        assert!(parse_github_repo_input("").is_err());
        assert!(parse_github_repo_input("just-one-word").is_err());
        assert!(parse_github_repo_input("https://gitlab.com/a/b").is_err());
        assert!(parse_github_repo_input("owner/repo/tree/../evil").is_err());
        assert!(parse_github_repo_input("-owner/repo").is_err());
    }

    #[test]
    fn sanitizes_branch_folder_names() {
        assert_eq!(sanitize_folder_name("marin-elefan"), "marin-elefan");
        assert_eq!(sanitize_folder_name("Apps/My Tool!"), "apps-my-tool");
    }

    #[test]
    fn resolves_full_url_pasted_into_branch_box() {
        assert_eq!(
            resolve_repo_and_branch(
                "Radain/anemone-apps",
                Some("https://github.com/Radain/anemone-apps/tree/marin-elefan")
            )
            .unwrap(),
            ParsedGitHubRepo {
                owner: "Radain".into(),
                repo: "anemone-apps".into(),
                branch: Some("marin-elefan".into()),
            }
        );
    }
}

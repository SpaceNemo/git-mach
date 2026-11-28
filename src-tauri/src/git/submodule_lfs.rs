use crate::error::AppResult;
use crate::git::cli::{run_git, run_git_with_progress};
use crate::git::repo::open_git_repo;
use crate::models::{LfsStatus, LfsTrackedFile, SubmoduleInfo, TaskProgressEvent};
use std::fs;
use std::path::Path;

pub fn list_submodules(repo_path: &str) -> AppResult<Vec<SubmoduleInfo>> {
    let repo = open_git_repo(repo_path)?;
    let submodules = repo.submodules()?;
    let mut list = Vec::new();
    for sm in submodules {
        let name = sm.name().unwrap_or("").to_string();
        let path = sm.path().to_string_lossy().replace('\\', "/");
        let url = sm.url().map(|s| s.to_string());
        let head_sha = sm.head_id().map(|o| o.to_string());
        let st = repo.submodule_status(&name, git2::SubmoduleIgnore::None).ok();
        let status = match st {
            Some(s) if s.is_wd_uninitialized() => "未初始化",
            Some(s) if s.is_wd_modified() || s.is_index_modified() => "已修改",
            Some(s) if s.is_wd_wd_modified() => "工作区有变更",
            _ => "已同步",
        }
        .to_string();

        list.push(SubmoduleInfo {
            name,
            path,
            url,
            head_sha,
            status,
        });
    }
    Ok(list)
}

pub async fn submodule_action<F>(
    repo_path: &str,
    action: &str,
    url: Option<String>,
    local_path: Option<String>,
    task_id: &str,
    on_progress: F,
) -> AppResult<String>
where
    F: FnMut(TaskProgressEvent),
{
    match action {
        "init" => {
            run_git(Some(repo_path), &["submodule", "init"]).await
        }
        "sync" => {
            run_git(Some(repo_path), &["submodule", "sync", "--recursive"]).await
        }
        "update" => {
            run_git_with_progress(
                Some(repo_path),
                &["submodule", "update", "--init", "--recursive", "--progress"],
                task_id,
                "更新子模块",
                on_progress,
            )
            .await
        }
        "add" => {
            let u = url.unwrap_or_default();
            let p = local_path.unwrap_or_default();
            run_git(Some(repo_path), &["submodule", "add", u.trim(), p.trim()]).await
        }
        _ => Ok(String::new()),
    }
}

pub async fn get_lfs_status(repo_path: &str) -> AppResult<LfsStatus> {
    let version = run_git(Some(repo_path), &["lfs", "version"])
        .await
        .ok()
        .map(|s| s.trim().to_string());
    let installed = version.is_some();

    let gitattributes = Path::new(repo_path).join(".gitattributes");
    let mut patterns = Vec::new();
    if gitattributes.exists() {
        if let Ok(content) = fs::read_to_string(&gitattributes) {
            for line in content.lines() {
                if line.contains("filter=lfs") {
                    if let Some(pat) = line.split_whitespace().next() {
                        patterns.push(pat.to_string());
                    }
                }
            }
        }
    }

    let initialized = Path::new(repo_path).join(".git/lfs").exists() || !patterns.is_empty();
    let mut files = Vec::new();
    if installed {
        if let Ok(out) = run_git(Some(repo_path), &["lfs", "ls-files"]).await {
            for line in out.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                // 格式: "<oid> * <path>" 或 "<oid> - <path>"
                let parts: Vec<&str> = trimmed.splitn(3, ' ').collect();
                if parts.len() == 3 {
                    files.push(LfsTrackedFile {
                        oid: parts[0].to_string(),
                        downloaded: parts[1] == "*",
                        path: parts[2].to_string(),
                    });
                }
            }
        }
    }

    Ok(LfsStatus {
        installed,
        version,
        initialized,
        patterns,
        files,
    })
}

pub async fn lfs_install(repo_path: &str) -> AppResult<String> {
    run_git(Some(repo_path), &["lfs", "install", "--local"]).await
}

pub async fn lfs_track(repo_path: &str, pattern: &str) -> AppResult<String> {
    run_git(Some(repo_path), &["lfs", "track", pattern.trim()]).await
}

pub async fn lfs_untrack(repo_path: &str, pattern: &str) -> AppResult<String> {
    run_git(Some(repo_path), &["lfs", "untrack", pattern.trim()]).await
}

pub async fn lfs_pull<F>(repo_path: &str, task_id: &str, on_progress: F) -> AppResult<String>
where
    F: FnMut(TaskProgressEvent),
{
    run_git_with_progress(
        Some(repo_path),
        &["lfs", "pull"],
        task_id,
        "LFS 拉取大文件",
        on_progress,
    )
    .await
}

pub async fn lfs_push<F>(
    repo_path: &str,
    remote: &str,
    task_id: &str,
    on_progress: F,
) -> AppResult<String>
where
    F: FnMut(TaskProgressEvent),
{
    let r = if remote.trim().is_empty() {
        "origin"
    } else {
        remote.trim()
    };
    run_git_with_progress(
        Some(repo_path),
        &["lfs", "push", r, "--all"],
        task_id,
        "LFS 推送大文件",
        on_progress,
    )
    .await
}

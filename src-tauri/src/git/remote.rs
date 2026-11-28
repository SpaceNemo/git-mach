use crate::error::{AppError, AppResult};
use crate::git::cli::{run_git, run_git_with_progress};
use crate::git::repo::open_git_repo;
use crate::models::{RemoteInfo, TaskProgressEvent};

pub fn list_remotes(repo_path: &str) -> AppResult<Vec<RemoteInfo>> {
    let repo = open_git_repo(repo_path)?;
    let names = repo.remotes()?;
    let mut list = Vec::new();
    for name in names.iter().flatten() {
        if let Ok(remote) = repo.find_remote(name) {
            list.push(RemoteInfo {
                name: name.to_string(),
                fetch_url: remote.url().unwrap_or("").to_string(),
                push_url: remote
                    .pushurl()
                    .or_else(|| remote.url())
                    .unwrap_or("")
                    .to_string(),
            });
        }
    }
    Ok(list)
}

pub async fn add_remote(repo_path: &str, name: &str, url: &str) -> AppResult<()> {
    if name.trim().is_empty() || url.trim().is_empty() {
        return Err(AppError::InvalidArg("远程名称和 URL 不能为空".into()));
    }
    run_git(Some(repo_path), &["remote", "add", name.trim(), url.trim()]).await?;
    Ok(())
}

pub async fn set_remote_url(repo_path: &str, name: &str, url: &str) -> AppResult<()> {
    run_git(
        Some(repo_path),
        &["remote", "set-url", name.trim(), url.trim()],
    )
    .await?;
    Ok(())
}

pub async fn rename_remote(repo_path: &str, old_name: &str, new_name: &str) -> AppResult<()> {
    let old = old_name.trim();
    let new = new_name.trim();
    if old.is_empty() || new.is_empty() {
        return Err(AppError::InvalidArg("远端名称不能为空".into()));
    }
    if old == new {
        return Ok(());
    }
    run_git(Some(repo_path), &["remote", "rename", old, new]).await?;
    Ok(())
}

pub async fn remove_remote(repo_path: &str, name: &str) -> AppResult<()> {
    run_git(Some(repo_path), &["remote", "remove", name.trim()]).await?;
    Ok(())
}

pub async fn fetch_remote<F>(
    repo_path: &str,
    remote: Option<String>,
    prune: bool,
    task_id: &str,
    on_progress: F,
) -> AppResult<String>
where
    F: FnMut(TaskProgressEvent),
{
    let mut args = vec!["fetch", "--progress"];
    if prune {
        args.push("--prune");
    }
    let remote_ref = remote.filter(|r| !r.trim().is_empty());
    if let Some(ref r) = remote_ref {
        args.push(r.as_str());
    } else {
        args.push("--all");
    }
    run_git_with_progress(Some(repo_path), &args, task_id, "抓取远端 (Fetch)", on_progress).await
}

pub async fn pull_remote<F>(
    repo_path: &str,
    remote: &str,
    branch: &str,
    rebase: bool,
    task_id: &str,
    on_progress: F,
) -> AppResult<String>
where
    F: FnMut(TaskProgressEvent),
{
    let mut args = vec!["pull", "--progress"];
    if rebase {
        args.push("--rebase");
    }
    if !remote.trim().is_empty() {
        args.push(remote.trim());
    }
    if !branch.trim().is_empty() {
        args.push(branch.trim());
    }
    run_git_with_progress(Some(repo_path), &args, task_id, "拉取更新 (Pull)", on_progress).await
}

pub async fn push_remote<F>(
    repo_path: &str,
    remote: &str,
    branch: &str,
    force_with_lease: bool,
    push_tags: bool,
    set_upstream: bool,
    task_id: &str,
    on_progress: F,
) -> AppResult<String>
where
    F: FnMut(TaskProgressEvent),
{
    let mut args = vec!["push", "--progress"];
    if force_with_lease {
        args.push("--force-with-lease");
    }
    if push_tags {
        args.push("--tags");
    }
    if set_upstream {
        args.push("-u");
    }
    let r = if remote.trim().is_empty() {
        "origin"
    } else {
        remote.trim()
    };
    args.push(r);
    if !branch.trim().is_empty() {
        args.push(branch.trim());
    }
    run_git_with_progress(Some(repo_path), &args, task_id, "推送提交 (Push)", on_progress).await
}

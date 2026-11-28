use crate::error::AppResult;
use crate::git::cli::run_git;
use crate::git::diff::parse_git2_diff;
use crate::git::repo::open_git_repo;
use crate::models::{DiffPayload, StashItem};
use git2::Oid;

pub fn list_stashes(repo_path: &str) -> AppResult<Vec<StashItem>> {
    let mut repo = open_git_repo(repo_path)?;
    let mut raw_entries: Vec<(usize, String, Oid)> = Vec::new();
    repo.stash_foreach(|index, message, oid| {
        raw_entries.push((index, message.to_string(), *oid));
        true
    })?;

    let mut list = Vec::with_capacity(raw_entries.len());
    for (index, message, oid) in raw_entries {
        let timestamp = repo
            .find_commit(oid)
            .map(|c| c.time().seconds())
            .unwrap_or(0);
        let branch = message
            .strip_prefix("WIP on ")
            .or_else(|| message.strip_prefix("On "))
            .and_then(|s| s.split(':').next())
            .unwrap_or("")
            .trim()
            .to_string();
        list.push(StashItem {
            index,
            sha: oid.to_string(),
            message,
            branch,
            timestamp,
        });
    }
    Ok(list)
}

pub async fn save_stash(
    repo_path: &str,
    message: Option<String>,
    include_untracked: bool,
) -> AppResult<String> {
    let mut args = vec!["stash", "push"];
    if include_untracked {
        args.push("-u");
    }
    let msg_owned = message.unwrap_or_default();
    if !msg_owned.trim().is_empty() {
        args.push("-m");
        args.push(msg_owned.trim());
    }
    run_git(Some(repo_path), &args).await
}

pub fn get_stash_diff(repo_path: &str, index: usize) -> AppResult<DiffPayload> {
    let repo = open_git_repo(repo_path)?;
    let spec = format!("stash@{{{}}}", index);
    let commit = repo.revparse_single(&spec)?.peel_to_commit()?;
    let tree = commit.tree()?;
    let parent_tree = commit.parent(0).ok().and_then(|p| p.tree().ok());
    let diff = repo.diff_tree_to_tree(parent_tree.as_ref(), Some(&tree), None)?;
    parse_git2_diff(&diff, &spec, "", 0, false)
}

pub async fn apply_stash(repo_path: &str, index: usize) -> AppResult<String> {
    let spec = format!("stash@{{{}}}", index);
    run_git(Some(repo_path), &["stash", "apply", &spec]).await
}

pub async fn pop_stash(repo_path: &str, index: usize) -> AppResult<String> {
    let spec = format!("stash@{{{}}}", index);
    run_git(Some(repo_path), &["stash", "pop", &spec]).await
}

pub async fn drop_stash(repo_path: &str, index: usize) -> AppResult<String> {
    let spec = format!("stash@{{{}}}", index);
    run_git(Some(repo_path), &["stash", "drop", &spec]).await
}

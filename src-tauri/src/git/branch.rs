use crate::error::{AppError, AppResult};
use crate::git::cli::run_git;
use crate::git::commit::{build_ref_badges_map, delta_to_str};
use crate::git::repo::open_git_repo;
use crate::models::{
    BranchComparison, BranchInfo, CommitFileChange, CommitItem, ReflogEntry, TagInfo,
};
use git2::{BranchType, DiffOptions, Oid};

pub fn list_branches(repo_path: &str) -> AppResult<Vec<BranchInfo>> {
    let repo = open_git_repo(repo_path)?;
    let mut list = Vec::new();

    for btype in [BranchType::Local, BranchType::Remote] {
        let is_remote = btype == BranchType::Remote;
        if let Ok(branches) = repo.branches(Some(btype)) {
            for item in branches.flatten() {
                let (branch, _) = item;
                let Ok(Some(name)) = branch.name() else {
                    continue;
                };
                if is_remote && name.ends_with("/HEAD") {
                    continue;
                }
                let full_name = branch.get().name().unwrap_or(name).to_string();
                let is_head = !is_remote && branch.is_head();
                let target_oid = branch.get().resolve().ok().and_then(|r| r.target());
                let target_sha = target_oid.map(|o| o.to_string()).unwrap_or_default();

                let (last_commit_time, last_commit_summary) = target_oid
                    .and_then(|o| repo.find_commit(o).ok())
                    .map(|c| {
                        (
                            c.time().seconds(),
                            c.summary().unwrap_or("").to_string(),
                        )
                    })
                    .unwrap_or((0, String::new()));

                let mut upstream_name = None;
                let mut ahead = 0usize;
                let mut behind = 0usize;

                if !is_remote {
                    if let Ok(up) = branch.upstream() {
                        upstream_name = up.name().ok().flatten().map(|s| s.to_string());
                        if let (Some(l_oid), Some(u_oid)) =
                            (target_oid, up.get().resolve().ok().and_then(|r| r.target()))
                        {
                            if let Ok((a, b)) = repo.graph_ahead_behind(l_oid, u_oid) {
                                ahead = a;
                                behind = b;
                            }
                        }
                    }
                }

                list.push(BranchInfo {
                    name: name.to_string(),
                    full_name,
                    is_remote,
                    is_head,
                    upstream: upstream_name,
                    target_sha,
                    ahead,
                    behind,
                    last_commit_time,
                    last_commit_summary,
                });
            }
        }
    }

    list.sort_by(|a, b| {
        b.is_head
            .cmp(&a.is_head)
            .then_with(|| a.is_remote.cmp(&b.is_remote))
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok(list)
}

pub async fn create_branch(
    repo_path: &str,
    name: &str,
    start_point: Option<String>,
    checkout: bool,
) -> AppResult<()> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidArg("分支名不能为空".into()));
    }
    let sp = start_point.as_deref().unwrap_or("HEAD").trim();
    if checkout {
        run_git(Some(repo_path), &["checkout", "-b", trimmed, sp]).await?;
    } else {
        run_git(Some(repo_path), &["branch", trimmed, sp]).await?;
    }
    Ok(())
}

pub async fn checkout_branch(repo_path: &str, branch_name: &str, is_remote: bool) -> AppResult<()> {
    if is_remote {
        let local_name = branch_name
            .split_once('/')
            .map(|(_, rest)| rest)
            .unwrap_or(branch_name);
        // 若本地已存在同名分支直接切换，否则创建跟踪分支
        let exists = open_git_repo(repo_path)
            .map(|r| r.find_branch(local_name, BranchType::Local).is_ok())
            .unwrap_or(false);
        if exists {
            run_git(Some(repo_path), &["checkout", local_name]).await?;
        } else {
            run_git(
                Some(repo_path),
                &["checkout", "-b", local_name, "--track", branch_name],
            )
            .await?;
        }
    } else {
        run_git(Some(repo_path), &["checkout", branch_name]).await?;
    }
    Ok(())
}

pub async fn rename_branch(repo_path: &str, old_name: &str, new_name: &str) -> AppResult<()> {
    run_git(Some(repo_path), &["branch", "-m", old_name, new_name]).await?;
    Ok(())
}

pub async fn delete_branch(repo_path: &str, name: &str, force: bool, is_remote: bool) -> AppResult<()> {
    if is_remote {
        if let Some((remote, branch)) = name.split_once('/') {
            run_git(Some(repo_path), &["push", remote, "--delete", branch]).await?;
            return Ok(());
        }
    }
    let flag = if force { "-D" } else { "-d" };
    run_git(Some(repo_path), &["branch", flag, name]).await?;
    Ok(())
}

pub async fn set_upstream(repo_path: &str, local_branch: &str, upstream: &str) -> AppResult<()> {
    if upstream.trim().is_empty() {
        run_git(
            Some(repo_path),
            &["branch", "--unset-upstream", local_branch],
        )
        .await?;
    } else {
        run_git(
            Some(repo_path),
            &["branch", "--set-upstream-to", upstream, local_branch],
        )
        .await?;
    }
    Ok(())
}

pub fn compare_branches(
    repo_path: &str,
    base_ref: &str,
    head_ref: &str,
) -> AppResult<BranchComparison> {
    let repo = open_git_repo(repo_path)?;
    let base_commit = repo.revparse_single(base_ref)?.peel_to_commit()?;
    let head_commit = repo.revparse_single(head_ref)?.peel_to_commit()?;

    let refs_map = build_ref_badges_map(&repo);
    let mut revwalk = repo.revwalk()?;
    revwalk.push(head_commit.id())?;
    revwalk.hide(base_commit.id())?;

    let mut commits = Vec::new();
    for oid_res in revwalk.take(300) {
        let oid = oid_res?;
        if let Ok(c) = repo.find_commit(oid) {
            let sha = oid.to_string();
            commits.push(CommitItem {
                short_sha: sha[..7.min(sha.len())].to_string(),
                sha,
                parents: c.parent_ids().map(|p| p.to_string()).collect(),
                author_name: c.author().name().unwrap_or("Unknown").to_string(),
                author_email: c.author().email().unwrap_or("").to_string(),
                timestamp: c.time().seconds(),
                summary: c.summary().unwrap_or("").to_string(),
                refs: refs_map.get(&oid).cloned().unwrap_or_default(),
            });
        }
    }

    let base_tree = base_commit.tree()?;
    let head_tree = head_commit.tree()?;
    let mut opts = DiffOptions::new();
    let diff = repo.diff_tree_to_tree(Some(&base_tree), Some(&head_tree), Some(&mut opts))?;

    let mut files = Vec::new();
    for (idx, delta) in diff.deltas().enumerate() {
        let path = delta
            .new_file()
            .path()
            .or_else(|| delta.old_file().path())
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        let old_path = delta
            .old_file()
            .path()
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .filter(|op| op != &path);

        let (additions, deletions) = git2::Patch::from_diff(&diff, idx)
            .ok()
            .flatten()
            .and_then(|p| p.line_stats().ok())
            .map(|(_, a, d)| (a, d))
            .unwrap_or((0, 0));

        files.push(CommitFileChange {
            path,
            old_path,
            status: delta_to_str(delta.status()).to_string(),
            additions,
            deletions,
        });
    }

    Ok(BranchComparison {
        base_ref: base_ref.to_string(),
        head_ref: head_ref.to_string(),
        commits,
        files,
    })
}

pub fn list_tags(repo_path: &str) -> AppResult<Vec<TagInfo>> {
    let repo = open_git_repo(repo_path)?;
    let mut tags = Vec::new();
    let _ = repo.tag_foreach(|oid, name_bytes| {
        let raw = String::from_utf8_lossy(name_bytes);
        let name = raw.strip_prefix("refs/tags/").unwrap_or(&raw).to_string();
        if let Ok(tag) = repo.find_tag(oid) {
            let target_sha = tag.target_id().to_string();
            let tagger = tag.tagger().and_then(|s| s.name().map(|n| n.to_string()));
            let timestamp = tag.tagger().map(|s| s.when().seconds());
            tags.push(TagInfo {
                name,
                target_sha,
                message: tag.message().map(|m| m.to_string()),
                tagger,
                timestamp,
                is_annotated: true,
            });
        } else {
            let timestamp = repo.find_commit(oid).ok().map(|c| c.time().seconds());
            tags.push(TagInfo {
                name,
                target_sha: oid.to_string(),
                message: None,
                tagger: None,
                timestamp,
                is_annotated: false,
            });
        }
        true
    });
    tags.sort_by(|a, b| b.timestamp.cmp(&a.timestamp).then_with(|| a.name.cmp(&b.name)));
    Ok(tags)
}

pub async fn create_tag(
    repo_path: &str,
    name: &str,
    target: Option<String>,
    message: Option<String>,
) -> AppResult<()> {
    let t = target.as_deref().unwrap_or("HEAD");
    if let Some(msg) = message.filter(|m| !m.trim().is_empty()) {
        run_git(Some(repo_path), &["tag", "-a", name, t, "-m", msg.trim()]).await?;
    } else {
        run_git(Some(repo_path), &["tag", name, t]).await?;
    }
    Ok(())
}

pub async fn delete_tag(repo_path: &str, name: &str, remote: Option<String>) -> AppResult<()> {
    run_git(Some(repo_path), &["tag", "-d", name]).await?;
    if let Some(r) = remote.filter(|s| !s.trim().is_empty()) {
        run_git(Some(repo_path), &["push", &r, "--delete", name]).await?;
    }
    Ok(())
}

pub async fn push_tag(repo_path: &str, remote: &str, name: &str) -> AppResult<()> {
    run_git(Some(repo_path), &["push", remote, name]).await?;
    Ok(())
}

pub fn get_reflog(repo_path: &str, limit: usize) -> AppResult<Vec<ReflogEntry>> {
    let repo = open_git_repo(repo_path)?;
    let reflog = repo.reflog("HEAD")?;
    let mut entries = Vec::new();
    for (idx, item) in reflog.iter().take(limit).enumerate() {
        let sha = item.id_new().to_string();
        let short_sha = sha[..7.min(sha.len())].to_string();
        let full_msg = item.message().unwrap_or("").to_string();
        let action = full_msg
            .split(':')
            .next()
            .unwrap_or("head")
            .trim()
            .to_string();
        let sig = item.committer();
        entries.push(ReflogEntry {
            index: idx,
            sha,
            short_sha,
            action,
            message: full_msg,
            committer: sig.name().unwrap_or("Unknown").to_string(),
            timestamp: sig.when().seconds(),
        });
    }
    Ok(entries)
}

pub async fn reset_to_commit(repo_path: &str, sha: &str, mode: &str) -> AppResult<()> {
    let flag = match mode {
        "soft" => "--soft",
        "hard" => "--hard",
        _ => "--mixed",
    };
    run_git(Some(repo_path), &["reset", flag, sha]).await?;
    Ok(())
}

pub fn ensure_oid(sha: &str) -> AppResult<Oid> {
    Oid::from_str(sha).map_err(|e| AppError::InvalidArg(format!("无效 SHA {}: {}", sha, e)))
}

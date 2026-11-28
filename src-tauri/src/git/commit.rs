use crate::error::{AppError, AppResult};
use crate::git::cli::run_git;
use crate::git::diff::parse_git2_diff;
use crate::git::repo::open_git_repo;
use crate::models::{
    BlameLine, CommitDetail, CommitFileChange, CommitHistoryPage, CommitItem, DiffPayload,
    RefBadge,
};
use git2::{BranchType, Delta, DiffOptions, Oid, Sort};
use std::collections::{HashMap, HashSet};
use std::path::Path;

pub async fn create_commit(
    repo_path: &str,
    message: &str,
    amend: bool,
    sign: bool,
    no_verify: bool,
    files_subset: Option<Vec<String>>,
) -> AppResult<String> {
    let trimmed = message.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidArg("提交信息不能为空".into()));
    }

    if let Some(subset) = files_subset {
        if !subset.is_empty() {
            // 变更集分组提交：先将选定子集文件暂存，再只提交这些路径
            let mut add_args = vec!["add", "-A", "--"];
            let refs: Vec<&str> = subset.iter().map(|s| s.as_str()).collect();
            add_args.extend(refs.clone());
            run_git(Some(repo_path), &add_args).await?;

            let mut commit_args = vec!["commit", "-m", trimmed];
            if amend {
                commit_args.push("--amend");
            }
            if sign {
                commit_args.push("-S");
            }
            if no_verify {
                commit_args.push("--no-verify");
            }
            commit_args.push("--");
            commit_args.extend(refs);
            run_git(Some(repo_path), &commit_args).await?;
        } else {
            return Err(AppError::InvalidArg("变更集内没有可提交的文件".into()));
        }
    } else {
        let mut commit_args = vec!["commit", "-m", trimmed];
        if amend {
            commit_args.push("--amend");
        }
        if sign {
            commit_args.push("-S");
        }
        if no_verify {
            commit_args.push("--no-verify");
        }
        run_git(Some(repo_path), &commit_args).await?;
    }

    let head_sha = run_git(Some(repo_path), &["rev-parse", "HEAD"])
        .await
        .unwrap_or_default()
        .trim()
        .to_string();

    Ok(head_sha)
}

pub fn build_ref_badges_map(repo: &git2::Repository) -> HashMap<Oid, Vec<RefBadge>> {
    let mut map: HashMap<Oid, Vec<RefBadge>> = HashMap::new();
    let head_target = repo.head().ok().and_then(|h| h.resolve().ok()).and_then(|r| r.target());
    let head_name = repo
        .head()
        .ok()
        .and_then(|h| h.shorthand().map(|s| s.to_string()));

    if let Ok(branches) = repo.branches(None) {
        for item in branches.flatten() {
            let (branch, btype) = item;
            if let Ok(Some(name)) = branch.name() {
                if name.ends_with("/HEAD") {
                    continue;
                }
                if let Some(oid) = branch.get().resolve().ok().and_then(|r| r.target()) {
                    let is_head = btype == BranchType::Local
                        && head_name.as_deref() == Some(name)
                        && head_target == Some(oid);
                    let kind = match btype {
                        BranchType::Local => "branch",
                        BranchType::Remote => "remote",
                    };
                    map.entry(oid).or_default().push(RefBadge {
                        name: name.to_string(),
                        kind: kind.to_string(),
                        is_head,
                    });
                }
            }
        }
    }

    let _ = repo.tag_foreach(|oid, name_bytes| {
        let raw_name = String::from_utf8_lossy(name_bytes);
        let name = raw_name.strip_prefix("refs/tags/").unwrap_or(&raw_name);
        let target_oid = repo
            .find_object(oid, None)
            .and_then(|obj| obj.peel(git2::ObjectType::Commit))
            .map(|c| c.id())
            .unwrap_or(oid);
        map.entry(target_oid).or_default().push(RefBadge {
            name: name.to_string(),
            kind: "tag".to_string(),
            is_head: false,
        });
        true
    });

    if let Some(h_oid) = head_target {
        if repo.head_detached().unwrap_or(false) {
            map.entry(h_oid).or_default().insert(
                0,
                RefBadge {
                    name: "HEAD".to_string(),
                    kind: "head".to_string(),
                    is_head: true,
                },
            );
        }
    }

    map
}

pub fn get_commit_history(
    repo_path: &str,
    skip: usize,
    limit: usize,
    branch_filter: Option<String>,
    search_query: Option<String>,
) -> AppResult<CommitHistoryPage> {
    let repo = open_git_repo(repo_path)?;
    let refs_map = build_ref_badges_map(&repo);

    let mut revwalk = repo.revwalk()?;
    revwalk.set_sorting(Sort::TOPOLOGICAL | Sort::TIME)?;

    if let Some(ref b) = branch_filter {
        let trimmed = b.trim();
        if trimmed == "__HEAD__" {
            if revwalk.push_head().is_err() {
                return Ok(CommitHistoryPage {
                    commits: Vec::new(),
                    has_more: false,
                    next_skip: skip,
                });
            }
        } else if !trimmed.is_empty() && trimmed != "__ALL__" {
            if let Ok(obj) = repo.revparse_single(trimmed) {
                revwalk.push(obj.id())?;
            } else {
                return Ok(CommitHistoryPage {
                    commits: Vec::new(),
                    has_more: false,
                    next_skip: skip,
                });
            }
        } else {
            let _ = revwalk.push_glob("refs/heads/*");
            let _ = revwalk.push_glob("refs/remotes/*");
            let _ = revwalk.push_glob("refs/tags/*");
            let _ = revwalk.push_head();
        }
    } else {
        let _ = revwalk.push_glob("refs/heads/*");
        let _ = revwalk.push_glob("refs/remotes/*");
        let _ = revwalk.push_glob("refs/tags/*");
        let _ = revwalk.push_head();
    }

    let q_lower = search_query
        .map(|q| q.trim().to_ascii_lowercase())
        .filter(|q| !q.is_empty());

    let mut commits = Vec::with_capacity(limit);
    let mut matched_idx = 0usize;
    let mut has_more = false;
    let mut seen = HashSet::new();

    for oid_res in revwalk {
        let oid = oid_res?;
        if !seen.insert(oid) {
            continue;
        }
        let Ok(commit) = repo.find_commit(oid) else {
            continue;
        };

        let sha = oid.to_string();
        let short_sha = sha[..7.min(sha.len())].to_string();
        let summary = commit.summary().unwrap_or("").to_string();
        let author = commit.author();
        let author_name = author.name().unwrap_or("Unknown").to_string();
        let author_email = author.email().unwrap_or("").to_string();

        if let Some(ref q) = q_lower {
            let hit = sha.to_ascii_lowercase().contains(q)
                || summary.to_ascii_lowercase().contains(q)
                || author_name.to_ascii_lowercase().contains(q)
                || author_email.to_ascii_lowercase().contains(q);
            if !hit {
                continue;
            }
        }

        if matched_idx < skip {
            matched_idx += 1;
            continue;
        }
        if commits.len() >= limit {
            has_more = true;
            break;
        }

        let parents = commit.parent_ids().map(|p| p.to_string()).collect();
        let refs = refs_map.get(&oid).cloned().unwrap_or_default();

        commits.push(CommitItem {
            sha,
            short_sha,
            parents,
            author_name,
            author_email,
            timestamp: commit.time().seconds(),
            summary,
            refs,
        });
        matched_idx += 1;
    }

    Ok(CommitHistoryPage {
        next_skip: skip + commits.len(),
        commits,
        has_more,
    })
}

pub fn delta_to_str(delta: Delta) -> &'static str {
    match delta {
        Delta::Added => "added",
        Delta::Deleted => "deleted",
        Delta::Modified => "modified",
        Delta::Renamed => "renamed",
        Delta::Copied => "copied",
        Delta::Typechange => "typechange",
        _ => "modified",
    }
}

pub fn get_commit_detail(repo_path: &str, sha: &str) -> AppResult<CommitDetail> {
    let repo = open_git_repo(repo_path)?;
    let oid = Oid::from_str(sha)?;
    let commit = repo.find_commit(oid)?;
    let tree = commit.tree()?;
    let parent_tree = commit.parent(0).ok().and_then(|p| p.tree().ok());

    let mut diff_opts = DiffOptions::new();
    let mut diff = repo.diff_tree_to_tree(parent_tree.as_ref(), Some(&tree), Some(&mut diff_opts))?;
    let _ = diff.find_similar(None);

    let mut files = Vec::new();
    let mut total_additions = 0usize;
    let mut total_deletions = 0usize;

    for (idx, delta) in diff.deltas().enumerate() {
        let new_path = delta
            .new_file()
            .path()
            .or_else(|| delta.old_file().path())
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        let old_path = delta
            .old_file()
            .path()
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .filter(|op| op != &new_path);

        let mut additions = 0usize;
        let mut deletions = 0usize;
        if let Ok(Some(patch)) = git2::Patch::from_diff(&diff, idx) {
            let (_, adds, dels) = patch.line_stats().unwrap_or((0, 0, 0));
            additions = adds;
            deletions = dels;
        }
        total_additions += additions;
        total_deletions += deletions;

        files.push(CommitFileChange {
            path: new_path,
            old_path,
            status: delta_to_str(delta.status()).to_string(),
            additions,
            deletions,
        });
    }

    let full_sha = oid.to_string();
    let author_name = commit.author().name().unwrap_or("Unknown").to_string();
    let author_email = commit.author().email().unwrap_or("").to_string();
    let committer_name = commit.committer().name().unwrap_or("Unknown").to_string();
    let timestamp = commit.time().seconds();
    let message = commit.message().unwrap_or("").to_string();
    let parents: Vec<String> = commit.parent_ids().map(|p| p.to_string()).collect();

    Ok(CommitDetail {
        short_sha: full_sha[..7.min(full_sha.len())].to_string(),
        sha: full_sha,
        parents,
        author_name,
        author_email,
        committer_name,
        timestamp,
        message,
        files,
        total_additions,
        total_deletions,
    })
}

pub fn get_commit_file_diff(
    repo_path: &str,
    sha: &str,
    file_path: &str,
) -> AppResult<DiffPayload> {
    let repo = open_git_repo(repo_path)?;
    let oid = Oid::from_str(sha)?;
    let commit = repo.find_commit(oid)?;
    let tree = commit.tree()?;
    let parent_tree = commit.parent(0).ok().and_then(|p| p.tree().ok());

    let mut opts = DiffOptions::new();
    opts.pathspec(file_path).context_lines(3);
    let diff = repo.diff_tree_to_tree(parent_tree.as_ref(), Some(&tree), Some(&mut opts))?;

    let abs_path = Path::new(repo_path).join(file_path);
    let abs_str = abs_path.to_string_lossy().to_string();
    parse_git2_diff(&diff, file_path, &abs_str, 0, false)
}

pub fn get_file_history(
    repo_path: &str,
    file_path: &str,
    limit: usize,
) -> AppResult<Vec<CommitItem>> {
    let repo = open_git_repo(repo_path)?;
    let refs_map = build_ref_badges_map(&repo);
    let mut revwalk = repo.revwalk()?;
    revwalk.set_sorting(Sort::TIME)?;
    revwalk.push_head()?;

    let target = Path::new(file_path);
    let mut items = Vec::new();

    for oid_res in revwalk {
        let oid = oid_res?;
        let Ok(commit) = repo.find_commit(oid) else {
            continue;
        };
        let tree = commit.tree()?;
        let cur_entry = tree.get_path(target).ok().map(|e| e.id());
        let parent_entry = commit
            .parent(0)
            .ok()
            .and_then(|p| p.tree().ok())
            .and_then(|t| t.get_path(target).ok().map(|e| e.id()));

        if cur_entry != parent_entry && cur_entry.is_some() {
            let sha = oid.to_string();
            items.push(CommitItem {
                short_sha: sha[..7.min(sha.len())].to_string(),
                sha,
                parents: commit.parent_ids().map(|p| p.to_string()).collect(),
                author_name: commit.author().name().unwrap_or("Unknown").to_string(),
                author_email: commit.author().email().unwrap_or("").to_string(),
                timestamp: commit.time().seconds(),
                summary: commit.summary().unwrap_or("").to_string(),
                refs: refs_map.get(&oid).cloned().unwrap_or_default(),
            });
            if items.len() >= limit {
                break;
            }
        }
    }

    Ok(items)
}

pub fn get_file_blame(repo_path: &str, file_path: &str) -> AppResult<Vec<BlameLine>> {
    let repo = open_git_repo(repo_path)?;
    let workdir = repo
        .workdir()
        .ok_or_else(|| AppError::InvalidRepo("裸仓库不支持 Blame".into()))?;
    let abs = workdir.join(file_path);
    let content = std::fs::read_to_string(&abs)?;
    let blame = repo.blame_file(Path::new(file_path), None)?;

    let mut result = Vec::new();
    for (idx, line) in content.lines().enumerate() {
        let line_no = idx + 1;
        if let Some(hunk) = blame.get_line(line_no) {
            let oid = hunk.final_commit_id();
            let sha = oid.to_string();
            let sig = hunk.final_signature();
            result.push(BlameLine {
                line_no,
                short_sha: sha[..7.min(sha.len())].to_string(),
                sha,
                author: sig.name().unwrap_or("Unknown").to_string(),
                timestamp: sig.when().seconds(),
                content: line.to_string(),
            });
        }
    }
    Ok(result)
}

pub async fn revert_commit(repo_path: &str, sha: &str, no_commit: bool) -> AppResult<String> {
    let is_merge = {
        let repo = open_git_repo(repo_path)?;
        let oid = Oid::from_str(sha)?;
        let res = repo.find_commit(oid)?.parent_count() > 1;
        res
    };
    let mut args = vec!["revert"];
    if no_commit {
        args.push("--no-commit");
    } else {
        args.push("--no-edit");
    }
    if is_merge {
        args.push("-m");
        args.push("1");
    }
    args.push(sha);
    run_git(Some(repo_path), &args).await
}

pub async fn checkout_commit(repo_path: &str, sha: &str) -> AppResult<String> {
    run_git(Some(repo_path), &["checkout", sha]).await
}

pub async fn create_patch(repo_path: &str, sha: &str, output_path: &str) -> AppResult<()> {
    let content = run_git(Some(repo_path), &["format-patch", "-1", sha, "--stdout"]).await?;
    std::fs::write(output_path, content)?;
    Ok(())
}

pub async fn export_commit_changes(repo_path: &str, sha: &str, output_path: &str) -> AppResult<()> {
    let content = run_git(Some(repo_path), &["show", "--stat", "--patch", sha]).await?;
    std::fs::write(output_path, content)?;
    Ok(())
}

pub async fn archive_commit(repo_path: &str, sha: &str, output_path: &str) -> AppResult<()> {
    run_git(
        Some(repo_path),
        &["archive", "--format=zip", "--output", output_path, sha],
    )
    .await?;
    Ok(())
}

use crate::error::{AppError, AppResult};
use crate::git::cli::{run_git, run_git_with_env};
use crate::git::repo::{open_git_repo, repo_state_str};
use crate::models::{ConflictFile, ConflictHunk, RebaseTodoEntry};
use git2::{Oid, RepositoryState};
use std::fs;
use std::path::Path;

pub async fn merge_branch(repo_path: &str, branch: &str, mode: &str) -> AppResult<String> {
    let mut args = vec!["merge"];
    match mode {
        "no-ff" => args.push("--no-ff"),
        "squash" => args.push("--squash"),
        _ => {}
    }
    args.push(branch.trim());
    run_git(Some(repo_path), &args).await
}

pub async fn rebase_branch(repo_path: &str, onto_branch: &str) -> AppResult<String> {
    run_git(Some(repo_path), &["rebase", onto_branch.trim()]).await
}

pub fn get_rebase_commits(repo_path: &str, base_sha: &str) -> AppResult<Vec<RebaseTodoEntry>> {
    let repo = open_git_repo(repo_path)?;
    let head_oid = repo.head()?.peel_to_commit()?.id();
    let base_oid = Oid::from_str(base_sha)
        .or_else(|_| repo.revparse_single(base_sha).map(|o| o.id()))?;

    let mut revwalk = repo.revwalk()?;
    revwalk.push(head_oid)?;
    revwalk.hide(base_oid)?;
    revwalk.set_sorting(git2::Sort::TOPOLOGICAL | git2::Sort::REVERSE)?;

    let mut entries = Vec::new();
    for oid_res in revwalk {
        let oid = oid_res?;
        if let Ok(commit) = repo.find_commit(oid) {
            if commit.parent_count() > 1 {
                continue;
            }
            let sha = oid.to_string();
            entries.push(RebaseTodoEntry {
                short_sha: sha[..7.min(sha.len())].to_string(),
                sha,
                action: "pick".to_string(),
                message: commit.message().unwrap_or("").trim().to_string(),
                author: commit.author().name().unwrap_or("Unknown").to_string(),
            });
        }
    }
    Ok(entries)
}

pub async fn execute_interactive_rebase(
    repo_path: &str,
    base_sha: &str,
    entries: Vec<RebaseTodoEntry>,
) -> AppResult<String> {
    let repo = open_git_repo(repo_path)?;
    let git_dir = repo.path().to_path_buf();
    let todo_path = git_dir.join("gitmach-rebase-todo.txt");
    let mut temp_files = vec![todo_path.clone()];

    let mut todo_lines = Vec::new();
    for (idx, entry) in entries.iter().enumerate() {
        let action = entry.action.trim();
        if action == "drop" {
            todo_lines.push(format!("drop {}", entry.sha));
        } else if action == "reword" {
            let msg_file = git_dir.join(format!("gitmach-reword-{}.txt", idx));
            fs::write(&msg_file, &entry.message)?;
            let msg_posix = msg_file.to_string_lossy().replace('\\', "/");
            temp_files.push(msg_file);
            todo_lines.push(format!("pick {}", entry.sha));
            todo_lines.push(format!("exec git commit --amend -F '{}'", msg_posix));
        } else {
            let valid = match action {
                "squash" | "fixup" | "edit" | "pick" => action,
                _ => "pick",
            };
            todo_lines.push(format!("{} {}", valid, entry.sha));
        }
    }

    fs::write(&todo_path, todo_lines.join("\n") + "\n")?;
    let todo_posix = todo_path.to_string_lossy().replace('\\', "/");
    let seq_editor = format!("cp '{}' \"$1\"", todo_posix);

    let mut rebase_args = vec!["rebase", "-i"];
    if base_sha == "--root" {
        rebase_args.push("--root");
    } else {
        rebase_args.push(base_sha);
    }

    let res = run_git_with_env(
        Some(repo_path),
        &rebase_args,
        &[("GIT_SEQUENCE_EDITOR", &seq_editor), ("GIT_EDITOR", "true")],
    )
    .await;

    for f in temp_files {
        let _ = fs::remove_file(f);
    }

    res
}

pub fn get_conflicts(repo_path: &str) -> AppResult<Vec<ConflictFile>> {
    let repo = open_git_repo(repo_path)?;
    let workdir = repo
        .workdir()
        .ok_or_else(|| AppError::InvalidRepo("裸仓库不支持冲突解析".into()))?
        .to_path_buf();

    let mut opts = git2::StatusOptions::new();
    opts.include_untracked(false);
    let statuses = repo.statuses(Some(&mut opts))?;

    let mut files = Vec::new();
    for entry in statuses.iter() {
        if entry.status().is_conflicted() {
            if let Some(rel) = entry.path() {
                let norm = rel.replace('\\', "/");
                let abs = workdir.join(&norm);
                let raw_content = fs::read_to_string(&abs).unwrap_or_default();
                let hunks = parse_conflict_markers(&raw_content);
                files.push(ConflictFile {
                    path: norm,
                    raw_content,
                    hunks,
                });
            }
        }
    }
    Ok(files)
}

pub fn parse_conflict_markers(content: &str) -> Vec<ConflictHunk> {
    let lines: Vec<&str> = content.lines().collect();
    let mut hunks = Vec::new();
    let mut i = 0usize;

    while i < lines.len() {
        if lines[i].starts_with("<<<<<<<") {
            let start_line = i + 1;
            let ours_label = lines[i]
                .strip_prefix("<<<<<<<")
                .unwrap_or("")
                .trim()
                .to_string();
            i += 1;

            let mut ours = Vec::new();
            let mut base = Vec::new();
            let mut theirs = Vec::new();
            let mut section = 0u8; // 0 = ours, 1 = base, 2 = theirs
            let mut theirs_label = String::new();
            let mut end_line = start_line;

            while i < lines.len() {
                let line = lines[i];
                if line.starts_with("|||||||") {
                    section = 1;
                } else if line.starts_with("=======") {
                    section = 2;
                } else if line.starts_with(">>>>>>>") {
                    theirs_label = line.strip_prefix(">>>>>>>").unwrap_or("").trim().to_string();
                    end_line = i + 1;
                    break;
                } else {
                    match section {
                        0 => ours.push(line),
                        1 => base.push(line),
                        _ => theirs.push(line),
                    }
                }
                i += 1;
            }

            hunks.push(ConflictHunk {
                id: hunks.len(),
                start_line,
                end_line,
                ours_label,
                theirs_label,
                ours_content: ours.join("\n"),
                theirs_content: theirs.join("\n"),
                base_content: if base.is_empty() {
                    None
                } else {
                    Some(base.join("\n"))
                },
            });
        }
        i += 1;
    }

    hunks
}

pub async fn resolve_conflict_file(
    repo_path: &str,
    file_path: &str,
    resolved_content: &str,
) -> AppResult<()> {
    let abs = Path::new(repo_path).join(file_path);
    fs::write(&abs, resolved_content)?;
    run_git(Some(repo_path), &["add", "--", file_path]).await?;
    Ok(())
}

pub async fn resolve_conflicts_with_strategy(
    repo_path: &str,
    paths: Vec<String>,
    strategy: &str,
) -> AppResult<()> {
    if paths.is_empty() {
        return Err(AppError::InvalidArg("请选择至少一个文件".into()));
    }
    let refs: Vec<&str> = paths.iter().map(|s| s.as_str()).collect();
    match strategy {
        "ours" => {
            let mut co_args = vec!["checkout", "--ours", "--"];
            co_args.extend(refs.iter().copied());
            run_git(Some(repo_path), &co_args).await?;
            let mut add_args = vec!["add", "--"];
            add_args.extend(refs);
            run_git(Some(repo_path), &add_args).await?;
        }
        "theirs" => {
            let mut co_args = vec!["checkout", "--theirs", "--"];
            co_args.extend(refs.iter().copied());
            run_git(Some(repo_path), &co_args).await?;
            let mut add_args = vec!["add", "--"];
            add_args.extend(refs);
            run_git(Some(repo_path), &add_args).await?;
        }
        "mark-resolved" => {
            let mut add_args = vec!["add", "--"];
            add_args.extend(refs);
            run_git(Some(repo_path), &add_args).await?;
        }
        "mark-unresolved" => {
            let mut args = vec!["checkout", "-m", "--"];
            args.extend(refs.iter().copied());
            if run_git(Some(repo_path), &args).await.is_err() {
                let mut ui_args = vec!["update-index", "--unresolve", "--"];
                ui_args.extend(refs);
                run_git(Some(repo_path), &ui_args).await?;
            }
        }
        other => {
            return Err(AppError::InvalidArg(format!("未知的冲突解决策略: {}", other)));
        }
    }
    Ok(())
}

pub async fn continue_operation(repo_path: &str) -> AppResult<String> {
    let state = {
        let repo = open_git_repo(repo_path)?;
        repo.state()
    };
    match state {
        RepositoryState::Merge => {
            run_git_with_env(repo_path_opt(repo_path), &["commit", "--no-edit"], &[("GIT_EDITOR", "true")]).await
        }
        RepositoryState::Rebase | RepositoryState::RebaseInteractive | RepositoryState::RebaseMerge => {
            run_git_with_env(repo_path_opt(repo_path), &["rebase", "--continue"], &[("GIT_EDITOR", "true")]).await
        }
        RepositoryState::CherryPick | RepositoryState::CherryPickSequence => {
            run_git_with_env(repo_path_opt(repo_path), &["cherry-pick", "--continue"], &[("GIT_EDITOR", "true")]).await
        }
        RepositoryState::Revert | RepositoryState::RevertSequence => {
            run_git_with_env(repo_path_opt(repo_path), &["revert", "--continue"], &[("GIT_EDITOR", "true")]).await
        }
        other => Err(AppError::InvalidArg(format!(
            "当前仓库状态 ({}) 无需继续操作",
            repo_state_str(other)
        ))),
    }
}

pub async fn skip_operation(repo_path: &str) -> AppResult<String> {
    let state = {
        let repo = open_git_repo(repo_path)?;
        repo.state()
    };
    match state {
        RepositoryState::Rebase | RepositoryState::RebaseInteractive | RepositoryState::RebaseMerge => {
            run_git(Some(repo_path), &["rebase", "--skip"]).await
        }
        RepositoryState::CherryPick | RepositoryState::CherryPickSequence => {
            run_git(Some(repo_path), &["cherry-pick", "--skip"]).await
        }
        other => Err(AppError::InvalidArg(format!(
            "当前仓库状态 ({}) 不支持跳过",
            repo_state_str(other)
        ))),
    }
}

pub async fn abort_operation(repo_path: &str) -> AppResult<String> {
    let state = {
        let repo = open_git_repo(repo_path)?;
        repo.state()
    };
    match state {
        RepositoryState::Merge => run_git(Some(repo_path), &["merge", "--abort"]).await,
        RepositoryState::Rebase | RepositoryState::RebaseInteractive | RepositoryState::RebaseMerge => {
            run_git(Some(repo_path), &["rebase", "--abort"]).await
        }
        RepositoryState::CherryPick | RepositoryState::CherryPickSequence => {
            run_git(Some(repo_path), &["cherry-pick", "--abort"]).await
        }
        RepositoryState::Revert | RepositoryState::RevertSequence => {
            run_git(Some(repo_path), &["revert", "--abort"]).await
        }
        other => Err(AppError::InvalidArg(format!(
            "当前仓库状态 ({}) 无需中止",
            repo_state_str(other)
        ))),
    }
}

fn repo_path_opt(p: &str) -> Option<&str> {
    Some(p)
}

pub async fn reword_commit(repo_path: &str, sha: &str, new_message: &str) -> AppResult<String> {
    let trimmed = new_message.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidArg("提交信息不能为空".into()));
    }
    let (is_head, base_sha, todo_entries) = {
        let repo = open_git_repo(repo_path)?;
        let target_oid = Oid::from_str(sha)?;
        let head_oid = repo.head()?.peel_to_commit()?.id();
        if target_oid == head_oid {
            (true, String::new(), Vec::new())
        } else {
            if !repo.graph_descendant_of(head_oid, target_oid).unwrap_or(false) {
                return Err(AppError::InvalidArg(
                    "仅支持修改当前分支历史上的提交信息".into(),
                ));
            }
            let target_commit = repo.find_commit(target_oid)?;
            let base = if target_commit.parent_count() > 0 {
                target_commit.parent_id(0)?.to_string()
            } else {
                "--root".to_string()
            };

            let mut revwalk = repo.revwalk()?;
            revwalk.push(head_oid)?;
            if base != "--root" {
                revwalk.hide(Oid::from_str(&base)?)?;
            }
            revwalk.set_sorting(git2::Sort::TOPOLOGICAL | git2::Sort::REVERSE)?;

            let mut list = Vec::new();
            for oid_res in revwalk {
                let oid = oid_res?;
                let c = repo.find_commit(oid)?;
                if c.parent_count() > 1 {
                    return Err(AppError::InvalidArg(
                        "目标与 HEAD 之间包含合并提交，请使用交互式变基处理".into(),
                    ));
                }
                let s = oid.to_string();
                let is_target = oid == target_oid;
                list.push(RebaseTodoEntry {
                    short_sha: s[..7.min(s.len())].to_string(),
                    sha: s,
                    action: if is_target { "reword" } else { "pick" }.to_string(),
                    message: if is_target {
                        trimmed.to_string()
                    } else {
                        c.message().unwrap_or("").trim().to_string()
                    },
                    author: c.author().name().unwrap_or("Unknown").to_string(),
                });
            }
            (false, base, list)
        }
    };

    if is_head {
        run_git(Some(repo_path), &["commit", "--amend", "-m", trimmed]).await
    } else {
        execute_interactive_rebase(repo_path, &base_sha, todo_entries).await
    }
}

pub async fn squash_commits(
    repo_path: &str,
    shas: Vec<String>,
    new_message: &str,
) -> AppResult<String> {
    let trimmed = new_message.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidArg("压缩后的提交信息不能为空".into()));
    }
    if shas.is_empty() {
        return Err(AppError::InvalidArg("请至少选择一个提交".into()));
    }

    let (base_sha, todo_entries) = {
        let repo = open_git_repo(repo_path)?;
        let (mut ordered, _) = crate::git::cherry_pick::topological_sort_shas(&repo, &shas)?;
        if ordered.len() == 1 {
            let only = repo.find_commit(ordered[0])?;
            if only.parent_count() == 0 {
                return Err(AppError::InvalidArg("根提交无法独自压缩，请至少选择两条提交".into()));
            }
            ordered.insert(0, only.parent_id(0)?);
        }

        let head_oid = repo.head()?.peel_to_commit()?.id();
        let oldest_oid = ordered[0];
        if oldest_oid != head_oid && !repo.graph_descendant_of(head_oid, oldest_oid).unwrap_or(false) {
            return Err(AppError::InvalidArg("待压缩的提交必须位于当前分支历史上".into()));
        }

        let oldest_commit = repo.find_commit(oldest_oid)?;
        let base = if oldest_commit.parent_count() > 0 {
            oldest_commit.parent_id(0)?.to_string()
        } else {
            "--root".to_string()
        };

        let mut revwalk = repo.revwalk()?;
        revwalk.push(head_oid)?;
        if base != "--root" {
            revwalk.hide(Oid::from_str(&base)?)?;
        }
        revwalk.set_sorting(git2::Sort::TOPOLOGICAL | git2::Sort::REVERSE)?;

        let selected_set: std::collections::HashSet<Oid> = ordered.iter().copied().collect();
        let mut selected_entries = Vec::new();
        let mut other_entries = Vec::new();

        for oid_res in revwalk {
            let oid = oid_res?;
            let c = repo.find_commit(oid)?;
            if c.parent_count() > 1 {
                return Err(AppError::InvalidArg(
                    "压缩区间内包含合并提交，暂不支持直接压缩".into(),
                ));
            }
            let s = oid.to_string();
            let entry = RebaseTodoEntry {
                short_sha: s[..7.min(s.len())].to_string(),
                sha: s,
                action: "pick".to_string(),
                message: c.message().unwrap_or("").trim().to_string(),
                author: c.author().name().unwrap_or("Unknown").to_string(),
            };
            if selected_set.contains(&oid) {
                selected_entries.push(entry);
            } else {
                other_entries.push(entry);
            }
        }

        if selected_entries.len() < 2 {
            return Err(AppError::InvalidArg("至少需要 2 条提交才可执行压缩".into()));
        }
        selected_entries[0].action = "reword".to_string();
        selected_entries[0].message = trimmed.to_string();
        for e in selected_entries.iter_mut().skip(1) {
            e.action = "fixup".to_string();
        }
        selected_entries.extend(other_entries);
        (base, selected_entries)
    };

    execute_interactive_rebase(repo_path, &base_sha, todo_entries).await
}

pub async fn sync_commit_to_branch(
    repo_path: &str,
    sha: &str,
    target_branch: &str,
) -> AppResult<String> {
    let orig_ref = {
        let repo = open_git_repo(repo_path)?;
        let head = repo.head()?;
        if repo.head_detached().unwrap_or(false) {
            head.peel_to_commit()?.id().to_string()
        } else {
            head.shorthand().unwrap_or("HEAD").to_string()
        }
    };

    run_git(Some(repo_path), &["checkout", target_branch.trim()]).await?;
    match run_git_with_env(
        Some(repo_path),
        &["cherry-pick", sha],
        &[("GIT_EDITOR", "true")],
    )
    .await
    {
        Ok(_) => {
            let _ = run_git(Some(repo_path), &["checkout", &orig_ref]).await;
            Ok(format!("已将 {} 同步至分支 {}", &sha[..7.min(sha.len())], target_branch))
        }
        Err(e) => Err(AppError::GitCli(format!(
            "同步至分支 {} 时发生冲突或错误，当前停留在目标分支等待处理：{}",
            target_branch, e
        ))),
    }
}

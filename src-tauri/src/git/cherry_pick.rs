use crate::error::{AppError, AppResult};
use crate::git::cli::{build_git_command, decode_bytes, run_git, run_git_with_env};
use crate::git::repo::open_git_repo;
use crate::models::{
    CherryPickAnalysis, CherryPickBatchRequest, CherryPickCommitAnalysis, CherryPickItemRequest,
    CherryPickProgressEvent, MergeParentOption,
};
use git2::{Oid, RepositoryState};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::process::Stdio;
use tokio::io::AsyncWriteExt;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistedCherryPickState {
    pub backup_sha: String,
    pub total: usize,
    pub completed: usize,
    pub current_item: Option<CherryPickItemRequest>,
    pub remaining: Vec<CherryPickItemRequest>,
    pub no_commit: bool,
    pub empty_strategy: String,
    pub preserve_author: bool,
}

fn cp_state_file(repo_path: &str) -> AppResult<PathBuf> {
    let repo = open_git_repo(repo_path)?;
    Ok(repo.path().join("gitmach-cp-state.json"))
}

pub fn load_cp_state(repo_path: &str) -> Option<PersistedCherryPickState> {
    let path = cp_state_file(repo_path).ok()?;
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

fn save_cp_state(repo_path: &str, state: &PersistedCherryPickState) -> AppResult<()> {
    let path = cp_state_file(repo_path)?;
    fs::write(path, serde_json::to_string_pretty(state)?)?;
    Ok(())
}

/// CP-02 拓扑排序：祖先优先（旧 -> 新）
pub fn topological_sort_shas(repo: &git2::Repository, shas: &[String]) -> AppResult<(Vec<Oid>, bool)> {
    let mut unique_oids = Vec::new();
    let mut seen = HashSet::new();
    for s in shas {
        let oid = Oid::from_str(s.trim())
            .or_else(|_| repo.revparse_single(s.trim()).map(|o| o.id()))?;
        if seen.insert(oid) {
            unique_oids.push(oid);
        }
    }

    let original = unique_oids.clone();
    let mut sorted = unique_oids;

    // 基于祖先关系进行确定性拓扑排序（Kahn 算法，确保祖先永远先于后代）
    let n = sorted.len();
    let mut in_deg = vec![0usize; n];
    let mut adj = vec![Vec::<usize>::new(); n];
    for i in 0..n {
        for j in 0..n {
            if i == j {
                continue;
            }
            if repo.graph_descendant_of(sorted[j], sorted[i]).unwrap_or(false) {
                adj[i].push(j);
                in_deg[j] += 1;
            }
        }
    }

    let mut result = Vec::with_capacity(n);
    let mut used = vec![false; n];
    for _ in 0..n {
        // 选择所有入度为 0 中时间最旧的提交
        let mut best: Option<usize> = None;
        let mut best_time = i64::MAX;
        for idx in 0..n {
            if !used[idx] && in_deg[idx] == 0 {
                let t = repo
                    .find_commit(sorted[idx])
                    .map(|c| c.time().seconds())
                    .unwrap_or(0);
                if best.is_none() || t < best_time {
                    best = Some(idx);
                    best_time = t;
                }
            }
        }
        if let Some(pick) = best {
            used[pick] = true;
            result.push(sorted[pick]);
            for &next in &adj[pick] {
                in_deg[next] = in_deg[next].saturating_sub(1);
            }
        }
    }

    if result.len() < n {
        // 兜底：补充剩余节点并按时间排序
        for (idx, oid) in sorted.drain(..).enumerate() {
            if !used[idx] {
                result.push(oid);
            }
        }
    }

    let reordered = result != original;
    Ok((result, reordered))
}

async fn compute_patch_id(repo_path: &str, sha: &str) -> Option<String> {
    let diff_out = run_git(Some(repo_path), &["diff-tree", "-p", sha]).await.ok()?;
    if diff_out.trim().is_empty() {
        return None;
    }
    let mut cmd = build_git_command(Some(repo_path));
    cmd.args(["patch-id", "--stable"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = cmd.spawn().ok()?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(diff_out.as_bytes()).await;
    }
    let out = child.wait_with_output().await.ok()?;
    if out.status.success() {
        let text = decode_bytes(&out.stdout);
        text.split_whitespace().next().map(|s| s.to_string())
    } else {
        None
    }
}

async fn collect_head_patch_ids(repo_path: &str, limit: usize) -> HashSet<String> {
    let mut set = HashSet::new();
    let log_arg = format!("-n{}", limit);
    let Ok(out) = run_git(Some(repo_path), &["log", &log_arg, "-p", "--no-merges"]).await else {
        return set;
    };
    let mut cmd = build_git_command(Some(repo_path));
    cmd.args(["patch-id", "--stable"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let Ok(mut child) = cmd.spawn() else {
        return set;
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(out.as_bytes()).await;
    }
    if let Ok(res) = child.wait_with_output().await {
        let text = decode_bytes(&res.stdout);
        for line in text.lines() {
            if let Some(pid) = line.split_whitespace().next() {
                set.insert(pid.to_string());
            }
        }
    }
    set
}

pub async fn analyze_cherry_pick(
    repo_path: &str,
    shas: Vec<String>,
) -> AppResult<CherryPickAnalysis> {
    if shas.is_empty() {
        return Err(AppError::InvalidArg("请至少选择一条提交".into()));
    }

    let (ordered_oids, reordered) = {
        let repo = open_git_repo(repo_path)?;
        topological_sort_shas(&repo, &shas)?
    };

    let head_patch_ids = collect_head_patch_ids(repo_path, 150).await;

    let mut ordered_commits = Vec::with_capacity(ordered_oids.len());
    let mut gap_warnings = Vec::new();
    let mut has_warnings = false;

    for (idx, oid) in ordered_oids.iter().enumerate() {
        let sha = oid.to_string();
        let patch_id = compute_patch_id(repo_path, &sha).await;
        let already_applied = patch_id
            .as_ref()
            .map(|pid| head_patch_ids.contains(pid))
            .unwrap_or(false);

        let repo = open_git_repo(repo_path)?;
        let commit = repo.find_commit(*oid)?;
        let short_sha = sha[..7.min(sha.len())].to_string();
        let summary = commit.summary().unwrap_or("").to_string();
        let author_name = commit.author().name().unwrap_or("Unknown").to_string();
        let timestamp = commit.time().seconds();

        // 检查空提交
        let tree = commit.tree()?;
        let is_empty = if commit.parent_count() > 0 {
            let p_tree = commit.parent(0)?.tree()?;
            let diff = repo.diff_tree_to_tree(Some(&p_tree), Some(&tree), None)?;
            diff.deltas().count() == 0
        } else {
            false
        };

        // 检查 Merge Commit
        let parent_count = commit.parent_count();
        let is_merge = parent_count > 1;
        let mut merge_parents = Vec::new();
        if is_merge {
            for p_idx in 0..parent_count {
                if let Ok(p) = commit.parent(p_idx) {
                    let p_sha = p.id().to_string();
                    merge_parents.push(MergeParentOption {
                        index: p_idx + 1,
                        sha: p_sha[..7.min(p_sha.len())].to_string(),
                        summary: p.summary().unwrap_or("").to_string(),
                    });
                }
            }
        }

        // CP-03 连续性校验：检查当前提交是否为上一条选定提交的直接子提交
        if idx > 0 {
            let prev_oid = ordered_oids[idx - 1];
            let is_direct_child = commit.parent_ids().any(|pid| pid == prev_oid);
            if !is_direct_child {
                let prev_str = prev_oid.to_string();
                let prev_short = &prev_str[..7.min(prev_str.len())];
                gap_warnings.push(format!(
                    "提交 {} 与 {} 之间存在跳跃提交，可能引发上下文冲突",
                    prev_short, short_sha
                ));
            }
        }

        let mut warnings = Vec::new();
        if already_applied {
            warnings.push("当前分支可能已包含相同变更 (patch-id 匹配)".to_string());
        }
        if is_empty {
            warnings.push("该提交为空提交 (无文件变更)".to_string());
        }
        if is_merge {
            warnings.push("合并提交需指定主线父节点 (-m)".to_string());
        }
        if !warnings.is_empty() {
            has_warnings = true;
        }

        ordered_commits.push(CherryPickCommitAnalysis {
            sha,
            short_sha,
            summary,
            author_name,
            timestamp,
            already_applied,
            is_empty,
            is_merge,
            merge_parents,
            selected_mainline: if is_merge { Some(1) } else { None },
            warnings,
        });
    }

    let is_contiguous = gap_warnings.is_empty();
    if !is_contiguous {
        has_warnings = true;
    }

    Ok(CherryPickAnalysis {
        ordered_commits,
        reordered,
        is_contiguous,
        gap_warnings,
        has_warnings,
    })
}

pub async fn execute_cherry_pick_batch<F>(
    repo_path: &str,
    request: CherryPickBatchRequest,
    mut on_progress: F,
) -> AppResult<CherryPickProgressEvent>
where
    F: FnMut(CherryPickProgressEvent),
{
    if request.items.is_empty() {
        return Err(AppError::InvalidArg("拣选队列为空".into()));
    }

    let backup_sha = run_git(Some(repo_path), &["rev-parse", "HEAD"])
        .await?
        .trim()
        .to_string();
    let _ = run_git(
        Some(repo_path),
        &["update-ref", "refs/gitmach/cp-backup", &backup_sha],
    )
    .await;

    let total = request.items.len();
    run_queue_loop(
        repo_path,
        backup_sha,
        total,
        0,
        request.items,
        request.no_commit,
        request.empty_strategy,
        request.preserve_author,
        &mut on_progress,
    )
    .await
}

async fn run_queue_loop<F>(
    repo_path: &str,
    backup_sha: String,
    total: usize,
    start_completed: usize,
    items: Vec<CherryPickItemRequest>,
    no_commit: bool,
    empty_strategy: String,
    preserve_author: bool,
    on_progress: &mut F,
) -> AppResult<CherryPickProgressEvent>
where
    F: FnMut(CherryPickProgressEvent),
{
    let mut completed = start_completed;

    for (offset, item) in items.iter().enumerate() {
        let idx = start_completed + offset;
        let summary = open_git_repo(repo_path)
            .ok()
            .and_then(|r| {
                let oid = Oid::from_str(&item.sha).ok()?;
                let c = r.find_commit(oid).ok()?;
                c.summary().map(|s| s.to_string())
            })
            .unwrap_or_else(|| item.sha.chars().take(7).collect());

        on_progress(CherryPickProgressEvent {
            phase: "running".to_string(),
            current_index: idx + 1,
            total,
            current_sha: item.sha.clone(),
            current_summary: summary.clone(),
            message: format!("正在拣选 {}/{}: {}", idx + 1, total, summary),
            status: "running".to_string(),
            can_undo: true,
        });

        let mut args: Vec<String> = vec!["cherry-pick".into()];
        if no_commit {
            args.push("--no-commit".into());
        }
        if empty_strategy == "allow" {
            args.push("--allow-empty".into());
        }
        if let Some(m) = item.mainline {
            args.push("-m".into());
            args.push(m.to_string());
        }
        args.push(item.sha.clone());

        let arg_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
        match run_git_with_env(Some(repo_path), &arg_refs, &[("GIT_EDITOR", "true")]).await {
            Ok(_) => {
                if !preserve_author && !no_commit {
                    let _ = run_git(
                        Some(repo_path),
                        &["commit", "--amend", "--reset-author", "--no-edit"],
                    )
                    .await;
                }
                completed = idx + 1;
                on_progress(CherryPickProgressEvent {
                    phase: "step_done".to_string(),
                    current_index: idx + 1,
                    total,
                    current_sha: item.sha.clone(),
                    current_summary: summary.clone(),
                    message: format!("{}/{} 完成: {}", idx + 1, total, summary),
                    status: "done".to_string(),
                    can_undo: true,
                });
            }
            Err(err) => {
                let err_msg = err.to_string();
                let lower = err_msg.to_ascii_lowercase();

                // 检查是否为空提交导致的失败
                if (lower.contains("empty") || lower.contains("nothing to commit"))
                    && empty_strategy == "skip"
                {
                    let _ = run_git(Some(repo_path), &["cherry-pick", "--skip"]).await;
                    completed = idx + 1;
                    on_progress(CherryPickProgressEvent {
                        phase: "step_skipped".to_string(),
                        current_index: idx + 1,
                        total,
                        current_sha: item.sha.clone(),
                        current_summary: summary.clone(),
                        message: format!("{}/{} 已跳过空提交: {}", idx + 1, total, summary),
                        status: "skipped".to_string(),
                        can_undo: true,
                    });
                    continue;
                }

                // 检查是否触发冲突状态
                let has_conflict = open_git_repo(repo_path)
                    .map(|r| {
                        matches!(
                            r.state(),
                            RepositoryState::CherryPick | RepositoryState::CherryPickSequence
                        ) || r
                            .statuses(None)
                            .map(|st| st.iter().any(|e| e.status().is_conflicted()))
                            .unwrap_or(false)
                    })
                    .unwrap_or(false);

                if has_conflict {
                    let state = PersistedCherryPickState {
                        backup_sha: backup_sha.clone(),
                        total,
                        completed: idx,
                        current_item: Some(item.clone()),
                        remaining: items[offset + 1..].to_vec(),
                        no_commit,
                        empty_strategy,
                        preserve_author,
                    };
                    save_cp_state(repo_path, &state)?;
                    let ev = CherryPickProgressEvent {
                        phase: "conflict".to_string(),
                        current_index: idx + 1,
                        total,
                        current_sha: item.sha.clone(),
                        current_summary: summary.clone(),
                        message: format!("拣选到 {} 时发生冲突，请解决冲突后继续", summary),
                        status: "conflict".to_string(),
                        can_undo: true,
                    };
                    on_progress(ev.clone());
                    return Ok(ev);
                }

                // 其他致命错误：保留备份信息以便撤销
                let state = PersistedCherryPickState {
                    backup_sha: backup_sha.clone(),
                    total,
                    completed,
                    current_item: Some(item.clone()),
                    remaining: items[offset + 1..].to_vec(),
                    no_commit,
                    empty_strategy,
                    preserve_author,
                };
                let _ = save_cp_state(repo_path, &state);
                return Err(err);
            }
        }
    }

    // 全部完成：更新最终状态（保留 backup_sha 以支持一键撤销本次批量拣选）
    let done_state = PersistedCherryPickState {
        backup_sha,
        total,
        completed: total,
        current_item: None,
        remaining: Vec::new(),
        no_commit,
        empty_strategy,
        preserve_author,
    };
    let _ = save_cp_state(repo_path, &done_state);

    let final_ev = CherryPickProgressEvent {
        phase: "completed".to_string(),
        current_index: total,
        total,
        current_sha: String::new(),
        current_summary: String::new(),
        message: format!("批量拣选全部完成（共 {} 条提交）", total),
        status: "completed".to_string(),
        can_undo: true,
    };
    on_progress(final_ev.clone());
    Ok(final_ev)
}

pub async fn continue_cherry_pick_batch<F>(
    repo_path: &str,
    mut on_progress: F,
) -> AppResult<CherryPickProgressEvent>
where
    F: FnMut(CherryPickProgressEvent),
{
    let state = load_cp_state(repo_path)
        .ok_or_else(|| AppError::InvalidArg("未找到可恢复的批量拣选队列".into()))?;

    let in_cp = open_git_repo(repo_path)
        .map(|r| {
            matches!(
                r.state(),
                RepositoryState::CherryPick | RepositoryState::CherryPickSequence
            )
        })
        .unwrap_or(false);

    if in_cp {
        if state.no_commit {
            let _ = run_git(Some(repo_path), &["cherry-pick", "--quit"]).await;
        } else {
            run_git_with_env(
                Some(repo_path),
                &["cherry-pick", "--continue"],
                &[("GIT_EDITOR", "true")],
            )
            .await?;
            if !state.preserve_author {
                let _ = run_git(
                    Some(repo_path),
                    &["commit", "--amend", "--reset-author", "--no-edit"],
                )
                .await;
            }
        }
    }

    let next_completed = state.completed + 1;
    run_queue_loop(
        repo_path,
        state.backup_sha,
        state.total,
        next_completed,
        state.remaining,
        state.no_commit,
        state.empty_strategy,
        state.preserve_author,
        &mut on_progress,
    )
    .await
}

pub async fn skip_cherry_pick_batch<F>(
    repo_path: &str,
    mut on_progress: F,
) -> AppResult<CherryPickProgressEvent>
where
    F: FnMut(CherryPickProgressEvent),
{
    let state = load_cp_state(repo_path)
        .ok_or_else(|| AppError::InvalidArg("未找到可恢复的批量拣选队列".into()))?;

    let _ = run_git(Some(repo_path), &["cherry-pick", "--skip"]).await;
    let _ = run_git(Some(repo_path), &["reset", "--hard", "HEAD"]).await;

    let next_completed = state.completed + 1;
    run_queue_loop(
        repo_path,
        state.backup_sha,
        state.total,
        next_completed,
        state.remaining,
        state.no_commit,
        state.empty_strategy,
        state.preserve_author,
        &mut on_progress,
    )
    .await
}

pub async fn abort_and_rollback_cherry_pick(repo_path: &str) -> AppResult<String> {
    let _ = run_git(Some(repo_path), &["cherry-pick", "--abort"]).await;
    if let Some(state) = load_cp_state(repo_path) {
        run_git(Some(repo_path), &["reset", "--hard", &state.backup_sha]).await?;
        if let Ok(p) = cp_state_file(repo_path) {
            let _ = fs::remove_file(p);
        }
        return Ok(format!("已终止队列并安全回滚至 {}", &state.backup_sha[..7.min(state.backup_sha.len())]));
    }
    Ok("已终止当前拣选操作".to_string())
}

use crate::error::{AppError, AppResult};
use crate::git::{
    branch, cherry_pick, commit, config, diff, locks, merge_rebase, remote, repo, stash,
    submodule_lfs, watcher::RepoWatcherState,
};
use crate::models::*;
use tauri::{AppHandle, Emitter, State};
use uuid::Uuid;

async fn blocking<F, T>(f: F) -> AppResult<T>
where
    F: FnOnce() -> AppResult<T> + Send + 'static,
    T: Send + 'static,
{
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|e| AppError::Task(format!("后台任务异常: {}", e)))?
}

// ==================== 仓库与工作区 ====================

#[tauri::command]
pub async fn cmd_open_repo(
    app: AppHandle,
    watcher: State<'_, RepoWatcherState>,
    path: String,
) -> AppResult<RepoSummary> {
    let p = path.clone();
    let summary = blocking(move || repo::get_repo_summary(&p)).await?;
    let _ = watcher.watch(app, path);
    Ok(summary)
}

#[tauri::command]
pub async fn cmd_watch_repo(
    app: AppHandle,
    watcher: State<'_, RepoWatcherState>,
    path: Option<String>,
) -> AppResult<()> {
    match path {
        Some(p) if !p.trim().is_empty() => watcher.watch(app, p),
        _ => {
            watcher.unwatch();
            Ok(())
        }
    }
}

#[tauri::command]
pub async fn cmd_init_repo(path: String) -> AppResult<RepoSummary> {
    blocking(move || repo::init_repo(&path)).await
}

#[tauri::command]
pub async fn cmd_clone_repo(
    app: AppHandle,
    url: String,
    dest: String,
    depth: Option<u32>,
    sparse_paths: Vec<String>,
) -> AppResult<RepoSummary> {
    let task_id = Uuid::new_v4().to_string();
    repo::clone_repo(&url, &dest, depth, sparse_paths, &task_id, |ev| {
        let _ = app.emit("task-progress", ev);
    })
    .await
}

#[tauri::command]
pub async fn cmd_get_workspace_status(
    repo_path: String,
    large_threshold_mb: Option<u64>,
) -> AppResult<WorkspaceStatus> {
    let threshold = large_threshold_mb.unwrap_or(5).max(1) * 1024 * 1024;
    blocking(move || repo::get_workspace_status(&repo_path, threshold)).await
}

#[tauri::command]
pub async fn cmd_stage_files(repo_path: String, paths: Vec<String>) -> AppResult<()> {
    repo::stage_files(&repo_path, paths).await
}

#[tauri::command]
pub async fn cmd_stage_all(repo_path: String) -> AppResult<()> {
    repo::stage_all(&repo_path).await
}

#[tauri::command]
pub async fn cmd_unstage_files(repo_path: String, paths: Vec<String>) -> AppResult<()> {
    repo::unstage_files(&repo_path, paths).await
}

#[tauri::command]
pub async fn cmd_unstage_all(repo_path: String) -> AppResult<()> {
    repo::unstage_all(&repo_path).await
}

#[tauri::command]
pub async fn cmd_discard_files(
    repo_path: String,
    paths: Vec<String>,
    untracked: bool,
) -> AppResult<()> {
    repo::discard_files(&repo_path, paths, untracked).await
}

#[tauri::command]
pub async fn cmd_ignore_pattern(repo_path: String, pattern: String) -> AppResult<()> {
    blocking(move || repo::ignore_pattern(&repo_path, &pattern)).await
}

// ==================== Diff 与大文件内存映射 ====================

#[tauri::command]
pub async fn cmd_get_file_diff(
    repo_path: String,
    file_path: String,
    staged: bool,
    large_threshold_mb: Option<u64>,
    force_text: Option<bool>,
) -> AppResult<DiffPayload> {
    let threshold = large_threshold_mb.unwrap_or(5).max(1) * 1024 * 1024;
    let force = force_text.unwrap_or(false);
    blocking(move || diff::get_file_diff(&repo_path, &file_path, staged, threshold, force)).await
}

#[tauri::command]
pub async fn cmd_read_large_file_chunk(
    abs_path: String,
    offset: u64,
    length: Option<usize>,
) -> AppResult<LargeFileChunk> {
    let len = length.unwrap_or(64 * 1024);
    blocking(move || diff::read_large_file_chunk(&abs_path, offset, len)).await
}

#[tauri::command]
pub async fn cmd_apply_hunk_patch(
    repo_path: String,
    raw_patch: String,
    cached: bool,
    reverse: bool,
) -> AppResult<()> {
    diff::apply_hunk_patch(&repo_path, &raw_patch, cached, reverse).await
}

// ==================== 提交与历史 ====================

#[tauri::command]
pub async fn cmd_create_commit(
    repo_path: String,
    message: String,
    amend: bool,
    sign: bool,
    no_verify: Option<bool>,
    files_subset: Option<Vec<String>>,
) -> AppResult<String> {
    commit::create_commit(
        &repo_path,
        &message,
        amend,
        sign,
        no_verify.unwrap_or(false),
        files_subset,
    )
    .await
}

#[tauri::command]
pub async fn cmd_get_commit_history(
    repo_path: String,
    skip: usize,
    limit: usize,
    branch_filter: Option<String>,
    search_query: Option<String>,
) -> AppResult<CommitHistoryPage> {
    blocking(move || {
        commit::get_commit_history(&repo_path, skip, limit, branch_filter, search_query)
    })
    .await
}

#[tauri::command]
pub async fn cmd_get_commit_detail(repo_path: String, sha: String) -> AppResult<CommitDetail> {
    blocking(move || commit::get_commit_detail(&repo_path, &sha)).await
}

#[tauri::command]
pub async fn cmd_get_commit_file_diff(
    repo_path: String,
    sha: String,
    file_path: String,
) -> AppResult<DiffPayload> {
    blocking(move || commit::get_commit_file_diff(&repo_path, &sha, &file_path)).await
}

#[tauri::command]
pub async fn cmd_get_file_history(
    repo_path: String,
    file_path: String,
    limit: Option<usize>,
) -> AppResult<Vec<CommitItem>> {
    let lim = limit.unwrap_or(100);
    blocking(move || commit::get_file_history(&repo_path, &file_path, lim)).await
}

#[tauri::command]
pub async fn cmd_get_file_blame(repo_path: String, file_path: String) -> AppResult<Vec<BlameLine>> {
    blocking(move || commit::get_file_blame(&repo_path, &file_path)).await
}

#[tauri::command]
pub async fn cmd_revert_commit(
    repo_path: String,
    sha: String,
    no_commit: bool,
) -> AppResult<String> {
    commit::revert_commit(&repo_path, &sha, no_commit).await
}

#[tauri::command]
pub async fn cmd_checkout_commit(repo_path: String, sha: String) -> AppResult<String> {
    commit::checkout_commit(&repo_path, &sha).await
}

#[tauri::command]
pub async fn cmd_create_patch(
    repo_path: String,
    sha: String,
    output_path: String,
) -> AppResult<()> {
    commit::create_patch(&repo_path, &sha, &output_path).await
}

#[tauri::command]
pub async fn cmd_export_commit_changes(
    repo_path: String,
    sha: String,
    output_path: String,
) -> AppResult<()> {
    commit::export_commit_changes(&repo_path, &sha, &output_path).await
}

#[tauri::command]
pub async fn cmd_archive_commit(
    repo_path: String,
    sha: String,
    output_path: String,
) -> AppResult<()> {
    commit::archive_commit(&repo_path, &sha, &output_path).await
}

#[tauri::command]
pub async fn cmd_reword_commit(
    repo_path: String,
    sha: String,
    new_message: String,
) -> AppResult<String> {
    merge_rebase::reword_commit(&repo_path, &sha, &new_message).await
}

#[tauri::command]
pub async fn cmd_squash_commits(
    repo_path: String,
    shas: Vec<String>,
    new_message: String,
) -> AppResult<String> {
    merge_rebase::squash_commits(&repo_path, shas, &new_message).await
}

#[tauri::command]
pub async fn cmd_sync_commit_to_branch(
    repo_path: String,
    sha: String,
    target_branch: String,
) -> AppResult<String> {
    merge_rebase::sync_commit_to_branch(&repo_path, &sha, &target_branch).await
}

// ==================== 分支、标签与 Reflog ====================

#[tauri::command]
pub async fn cmd_list_branches(repo_path: String) -> AppResult<Vec<BranchInfo>> {
    blocking(move || branch::list_branches(&repo_path)).await
}

#[tauri::command]
pub async fn cmd_create_branch(
    repo_path: String,
    name: String,
    start_point: Option<String>,
    checkout: bool,
) -> AppResult<()> {
    branch::create_branch(&repo_path, &name, start_point, checkout).await
}

#[tauri::command]
pub async fn cmd_checkout_branch(
    repo_path: String,
    branch_name: String,
    is_remote: bool,
) -> AppResult<()> {
    branch::checkout_branch(&repo_path, &branch_name, is_remote).await
}

#[tauri::command]
pub async fn cmd_rename_branch(
    repo_path: String,
    old_name: String,
    new_name: String,
) -> AppResult<()> {
    branch::rename_branch(&repo_path, &old_name, &new_name).await
}

#[tauri::command]
pub async fn cmd_delete_branch(
    repo_path: String,
    name: String,
    force: bool,
    is_remote: bool,
) -> AppResult<()> {
    branch::delete_branch(&repo_path, &name, force, is_remote).await
}

#[tauri::command]
pub async fn cmd_set_upstream(
    repo_path: String,
    local_branch: String,
    upstream: String,
) -> AppResult<()> {
    branch::set_upstream(&repo_path, &local_branch, &upstream).await
}

#[tauri::command]
pub async fn cmd_compare_branches(
    repo_path: String,
    base_ref: String,
    head_ref: String,
) -> AppResult<BranchComparison> {
    blocking(move || branch::compare_branches(&repo_path, &base_ref, &head_ref)).await
}

#[tauri::command]
pub async fn cmd_list_tags(repo_path: String) -> AppResult<Vec<TagInfo>> {
    blocking(move || branch::list_tags(&repo_path)).await
}

#[tauri::command]
pub async fn cmd_create_tag(
    repo_path: String,
    name: String,
    target: Option<String>,
    message: Option<String>,
) -> AppResult<()> {
    branch::create_tag(&repo_path, &name, target, message).await
}

#[tauri::command]
pub async fn cmd_delete_tag(
    repo_path: String,
    name: String,
    remote: Option<String>,
) -> AppResult<()> {
    branch::delete_tag(&repo_path, &name, remote).await
}

#[tauri::command]
pub async fn cmd_push_tag(repo_path: String, remote: String, name: String) -> AppResult<()> {
    branch::push_tag(&repo_path, &remote, &name).await
}

#[tauri::command]
pub async fn cmd_get_reflog(repo_path: String, limit: Option<usize>) -> AppResult<Vec<ReflogEntry>> {
    let lim = limit.unwrap_or(150);
    blocking(move || branch::get_reflog(&repo_path, lim)).await
}

#[tauri::command]
pub async fn cmd_reset_to_commit(repo_path: String, sha: String, mode: String) -> AppResult<()> {
    branch::reset_to_commit(&repo_path, &sha, &mode).await
}

// ==================== 远程操作 ====================

#[tauri::command]
pub async fn cmd_list_remotes(repo_path: String) -> AppResult<Vec<RemoteInfo>> {
    blocking(move || remote::list_remotes(&repo_path)).await
}

#[tauri::command]
pub async fn cmd_add_remote(repo_path: String, name: String, url: String) -> AppResult<()> {
    remote::add_remote(&repo_path, &name, &url).await
}

#[tauri::command]
pub async fn cmd_set_remote_url(repo_path: String, name: String, url: String) -> AppResult<()> {
    remote::set_remote_url(&repo_path, &name, &url).await
}

#[tauri::command]
pub async fn cmd_rename_remote(
    repo_path: String,
    old_name: String,
    new_name: String,
) -> AppResult<()> {
    remote::rename_remote(&repo_path, &old_name, &new_name).await
}

#[tauri::command]
pub async fn cmd_remove_remote(repo_path: String, name: String) -> AppResult<()> {
    remote::remove_remote(&repo_path, &name).await
}

#[tauri::command]
pub async fn cmd_fetch_remote(
    app: AppHandle,
    repo_path: String,
    remote_name: Option<String>,
    prune: bool,
) -> AppResult<String> {
    let task_id = Uuid::new_v4().to_string();
    remote::fetch_remote(&repo_path, remote_name, prune, &task_id, |ev| {
        let _ = app.emit("task-progress", ev);
    })
    .await
}

#[tauri::command]
pub async fn cmd_pull_remote(
    app: AppHandle,
    repo_path: String,
    remote_name: String,
    branch: String,
    rebase: bool,
) -> AppResult<String> {
    let task_id = Uuid::new_v4().to_string();
    remote::pull_remote(&repo_path, &remote_name, &branch, rebase, &task_id, |ev| {
        let _ = app.emit("task-progress", ev);
    })
    .await
}

#[tauri::command]
pub async fn cmd_push_remote(
    app: AppHandle,
    repo_path: String,
    remote_name: String,
    branch: String,
    force_with_lease: bool,
    push_tags: bool,
    set_upstream: bool,
) -> AppResult<String> {
    let task_id = Uuid::new_v4().to_string();
    remote::push_remote(
        &repo_path,
        &remote_name,
        &branch,
        force_with_lease,
        push_tags,
        set_upstream,
        &task_id,
        |ev| {
            let _ = app.emit("task-progress", ev);
        },
    )
    .await
}

// ==================== 合并、变基与冲突解决 ====================

#[tauri::command]
pub async fn cmd_merge_branch(
    repo_path: String,
    branch_name: String,
    mode: String,
) -> AppResult<String> {
    merge_rebase::merge_branch(&repo_path, &branch_name, &mode).await
}

#[tauri::command]
pub async fn cmd_rebase_branch(repo_path: String, onto_branch: String) -> AppResult<String> {
    merge_rebase::rebase_branch(&repo_path, &onto_branch).await
}

#[tauri::command]
pub async fn cmd_get_rebase_commits(
    repo_path: String,
    base_sha: String,
) -> AppResult<Vec<RebaseTodoEntry>> {
    blocking(move || merge_rebase::get_rebase_commits(&repo_path, &base_sha)).await
}

#[tauri::command]
pub async fn cmd_execute_interactive_rebase(
    repo_path: String,
    base_sha: String,
    entries: Vec<RebaseTodoEntry>,
) -> AppResult<String> {
    merge_rebase::execute_interactive_rebase(&repo_path, &base_sha, entries).await
}

#[tauri::command]
pub async fn cmd_get_conflicts(repo_path: String) -> AppResult<Vec<ConflictFile>> {
    blocking(move || merge_rebase::get_conflicts(&repo_path)).await
}

#[tauri::command]
pub async fn cmd_resolve_conflict_file(
    repo_path: String,
    file_path: String,
    resolved_content: String,
) -> AppResult<()> {
    merge_rebase::resolve_conflict_file(&repo_path, &file_path, &resolved_content).await
}

#[tauri::command]
pub async fn cmd_resolve_conflicts_with_strategy(
    repo_path: String,
    paths: Vec<String>,
    strategy: String,
) -> AppResult<()> {
    merge_rebase::resolve_conflicts_with_strategy(&repo_path, paths, &strategy).await
}

#[tauri::command]
pub async fn cmd_continue_operation(repo_path: String) -> AppResult<String> {
    merge_rebase::continue_operation(&repo_path).await
}

#[tauri::command]
pub async fn cmd_skip_operation(repo_path: String) -> AppResult<String> {
    merge_rebase::skip_operation(&repo_path).await
}

#[tauri::command]
pub async fn cmd_abort_operation(repo_path: String) -> AppResult<String> {
    merge_rebase::abort_operation(&repo_path).await
}

// ==================== Stash ====================

#[tauri::command]
pub async fn cmd_list_stashes(repo_path: String) -> AppResult<Vec<StashItem>> {
    blocking(move || stash::list_stashes(&repo_path)).await
}

#[tauri::command]
pub async fn cmd_save_stash(
    repo_path: String,
    message: Option<String>,
    include_untracked: bool,
) -> AppResult<String> {
    stash::save_stash(&repo_path, message, include_untracked).await
}

#[tauri::command]
pub async fn cmd_get_stash_diff(repo_path: String, index: usize) -> AppResult<DiffPayload> {
    blocking(move || stash::get_stash_diff(&repo_path, index)).await
}

#[tauri::command]
pub async fn cmd_apply_stash(repo_path: String, index: usize) -> AppResult<String> {
    stash::apply_stash(&repo_path, index).await
}

#[tauri::command]
pub async fn cmd_pop_stash(repo_path: String, index: usize) -> AppResult<String> {
    stash::pop_stash(&repo_path, index).await
}

#[tauri::command]
pub async fn cmd_drop_stash(repo_path: String, index: usize) -> AppResult<String> {
    stash::drop_stash(&repo_path, index).await
}

// ==================== 批量 Cherry-pick ====================

#[tauri::command]
pub async fn cmd_analyze_cherry_pick(
    repo_path: String,
    shas: Vec<String>,
) -> AppResult<CherryPickAnalysis> {
    cherry_pick::analyze_cherry_pick(&repo_path, shas).await
}

#[tauri::command]
pub async fn cmd_execute_cherry_pick_batch(
    app: AppHandle,
    repo_path: String,
    request: CherryPickBatchRequest,
) -> AppResult<CherryPickProgressEvent> {
    cherry_pick::execute_cherry_pick_batch(&repo_path, request, |ev| {
        let _ = app.emit("cherry-pick-progress", ev);
    })
    .await
}

#[tauri::command]
pub async fn cmd_continue_cherry_pick_batch(
    app: AppHandle,
    repo_path: String,
) -> AppResult<CherryPickProgressEvent> {
    cherry_pick::continue_cherry_pick_batch(&repo_path, |ev| {
        let _ = app.emit("cherry-pick-progress", ev);
    })
    .await
}

#[tauri::command]
pub async fn cmd_skip_cherry_pick_batch(
    app: AppHandle,
    repo_path: String,
) -> AppResult<CherryPickProgressEvent> {
    cherry_pick::skip_cherry_pick_batch(&repo_path, |ev| {
        let _ = app.emit("cherry-pick-progress", ev);
    })
    .await
}

#[tauri::command]
pub async fn cmd_abort_rollback_cherry_pick(repo_path: String) -> AppResult<String> {
    cherry_pick::abort_and_rollback_cherry_pick(&repo_path).await
}

// ==================== 逻辑锁、子模块与 LFS ====================

#[tauri::command]
pub async fn cmd_list_file_locks(repo_path: String) -> AppResult<Vec<FileLockEntry>> {
    blocking(move || locks::list_file_locks(&repo_path)).await
}

#[tauri::command]
pub async fn cmd_lock_file(
    repo_path: String,
    file_path: String,
    owner: Option<String>,
    reason: Option<String>,
) -> AppResult<FileLockEntry> {
    blocking(move || locks::lock_file(&repo_path, &file_path, owner, reason)).await
}

#[tauri::command]
pub async fn cmd_unlock_file(repo_path: String, file_path: String) -> AppResult<()> {
    blocking(move || locks::unlock_file(&repo_path, &file_path)).await
}

#[tauri::command]
pub async fn cmd_list_submodules(repo_path: String) -> AppResult<Vec<SubmoduleInfo>> {
    blocking(move || submodule_lfs::list_submodules(&repo_path)).await
}

#[tauri::command]
pub async fn cmd_submodule_action(
    app: AppHandle,
    repo_path: String,
    action: String,
    url: Option<String>,
    local_path: Option<String>,
) -> AppResult<String> {
    let task_id = Uuid::new_v4().to_string();
    submodule_lfs::submodule_action(&repo_path, &action, url, local_path, &task_id, |ev| {
        let _ = app.emit("task-progress", ev);
    })
    .await
}

#[tauri::command]
pub async fn cmd_get_lfs_status(repo_path: String) -> AppResult<LfsStatus> {
    submodule_lfs::get_lfs_status(&repo_path).await
}

#[tauri::command]
pub async fn cmd_lfs_install(repo_path: String) -> AppResult<String> {
    submodule_lfs::lfs_install(&repo_path).await
}

#[tauri::command]
pub async fn cmd_lfs_track(repo_path: String, pattern: String) -> AppResult<String> {
    submodule_lfs::lfs_track(&repo_path, &pattern).await
}

#[tauri::command]
pub async fn cmd_lfs_untrack(repo_path: String, pattern: String) -> AppResult<String> {
    submodule_lfs::lfs_untrack(&repo_path, &pattern).await
}

#[tauri::command]
pub async fn cmd_lfs_pull(app: AppHandle, repo_path: String) -> AppResult<String> {
    let task_id = Uuid::new_v4().to_string();
    submodule_lfs::lfs_pull(&repo_path, &task_id, |ev| {
        let _ = app.emit("task-progress", ev);
    })
    .await
}

#[tauri::command]
pub async fn cmd_lfs_push(app: AppHandle, repo_path: String, remote: String) -> AppResult<String> {
    let task_id = Uuid::new_v4().to_string();
    submodule_lfs::lfs_push(&repo_path, &remote, &task_id, |ev| {
        let _ = app.emit("task-progress", ev);
    })
    .await
}

// ==================== 设置与系统工具 ====================

#[tauri::command]
pub async fn cmd_load_settings(app: AppHandle) -> AppResult<AppSettings> {
    config::load_settings(&app)
}

#[tauri::command]
pub async fn cmd_save_settings(app: AppHandle, settings: AppSettings) -> AppResult<()> {
    config::save_settings(&app, &settings)
}

#[tauri::command]
pub async fn cmd_get_git_user_config(
    repo_path: Option<String>,
    scope: String,
) -> AppResult<GitUserConfig> {
    config::get_git_user_config(repo_path, &scope).await
}

#[tauri::command]
pub async fn cmd_set_git_user_config(
    repo_path: Option<String>,
    cfg: GitUserConfig,
) -> AppResult<()> {
    config::set_git_user_config(repo_path, cfg).await
}

#[tauri::command]
pub async fn cmd_open_in_explorer(target_path: String) -> AppResult<()> {
    config::open_in_explorer(&target_path)
}

#[tauri::command]
pub async fn cmd_open_in_terminal(
    repo_path: String,
    terminal_app: Option<String>,
) -> AppResult<()> {
    config::open_in_terminal(&repo_path, terminal_app)
}

#[tauri::command]
pub async fn cmd_open_external_diff(
    repo_path: String,
    file_path: String,
    tool_cmd: Option<String>,
) -> AppResult<()> {
    config::open_external_diff(&repo_path, &file_path, tool_cmd).await
}

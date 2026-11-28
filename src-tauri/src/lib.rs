pub mod commands;
pub mod error;
pub mod git;
pub mod models;

#[cfg(test)]
mod tests;

use git::watcher::RepoWatcherState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(RepoWatcherState::new())
        .setup(|app| {
            if let Some(window) = app.get_webview_window("main") {
                if let Ok(icon) = tauri::image::Image::from_bytes(include_bytes!("../icons/128x128@2x.png")) {
                    let _ = window.set_icon(icon);
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::cmd_open_repo,
            commands::cmd_watch_repo,
            commands::cmd_init_repo,
            commands::cmd_clone_repo,
            commands::cmd_get_workspace_status,
            commands::cmd_stage_files,
            commands::cmd_stage_all,
            commands::cmd_unstage_files,
            commands::cmd_unstage_all,
            commands::cmd_discard_files,
            commands::cmd_ignore_pattern,
            commands::cmd_get_file_diff,
            commands::cmd_read_large_file_chunk,
            commands::cmd_apply_hunk_patch,
            commands::cmd_create_commit,
            commands::cmd_get_commit_history,
            commands::cmd_get_commit_detail,
            commands::cmd_get_commit_file_diff,
            commands::cmd_get_file_history,
            commands::cmd_get_file_blame,
            commands::cmd_revert_commit,
            commands::cmd_checkout_commit,
            commands::cmd_create_patch,
            commands::cmd_export_commit_changes,
            commands::cmd_archive_commit,
            commands::cmd_reword_commit,
            commands::cmd_squash_commits,
            commands::cmd_sync_commit_to_branch,
            commands::cmd_list_branches,
            commands::cmd_create_branch,
            commands::cmd_checkout_branch,
            commands::cmd_rename_branch,
            commands::cmd_delete_branch,
            commands::cmd_set_upstream,
            commands::cmd_compare_branches,
            commands::cmd_list_tags,
            commands::cmd_create_tag,
            commands::cmd_delete_tag,
            commands::cmd_push_tag,
            commands::cmd_get_reflog,
            commands::cmd_reset_to_commit,
            commands::cmd_list_remotes,
            commands::cmd_add_remote,
            commands::cmd_set_remote_url,
            commands::cmd_rename_remote,
            commands::cmd_remove_remote,
            commands::cmd_fetch_remote,
            commands::cmd_pull_remote,
            commands::cmd_push_remote,
            commands::cmd_merge_branch,
            commands::cmd_rebase_branch,
            commands::cmd_get_rebase_commits,
            commands::cmd_execute_interactive_rebase,
            commands::cmd_get_conflicts,
            commands::cmd_resolve_conflict_file,
            commands::cmd_resolve_conflicts_with_strategy,
            commands::cmd_continue_operation,
            commands::cmd_skip_operation,
            commands::cmd_abort_operation,
            commands::cmd_list_stashes,
            commands::cmd_save_stash,
            commands::cmd_get_stash_diff,
            commands::cmd_apply_stash,
            commands::cmd_pop_stash,
            commands::cmd_drop_stash,
            commands::cmd_analyze_cherry_pick,
            commands::cmd_execute_cherry_pick_batch,
            commands::cmd_continue_cherry_pick_batch,
            commands::cmd_skip_cherry_pick_batch,
            commands::cmd_abort_rollback_cherry_pick,
            commands::cmd_list_file_locks,
            commands::cmd_lock_file,
            commands::cmd_unlock_file,
            commands::cmd_list_submodules,
            commands::cmd_submodule_action,
            commands::cmd_get_lfs_status,
            commands::cmd_lfs_install,
            commands::cmd_lfs_track,
            commands::cmd_lfs_untrack,
            commands::cmd_lfs_pull,
            commands::cmd_lfs_push,
            commands::cmd_load_settings,
            commands::cmd_save_settings,
            commands::cmd_get_git_user_config,
            commands::cmd_set_git_user_config,
            commands::cmd_open_in_explorer,
            commands::cmd_open_in_terminal,
            commands::cmd_open_external_diff,
        ])
        .run(tauri::generate_context!())
        .expect("启动 GitMach 桌面应用失败");
}

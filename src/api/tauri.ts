import { invoke } from '@tauri-apps/api/core'
import type {
  AppSettings,
  BlameLine,
  BranchComparison,
  BranchInfo,
  CherryPickAnalysis,
  CherryPickBatchRequest,
  CherryPickProgressEvent,
  CommitDetail,
  CommitHistoryPage,
  CommitItem,
  ConflictFile,
  DiffPayload,
  FileLockEntry,
  GitUserConfig,
  LargeFileChunk,
  LfsStatus,
  RebaseTodoEntry,
  ReflogEntry,
  RemoteInfo,
  RepoSummary,
  StashItem,
  SubmoduleInfo,
  TagInfo,
  WorkspaceStatus,
} from '@/types/git'

export function extractErrorMessage(err: unknown): string {
  if (typeof err === 'string') return err
  if (err && typeof err === 'object') {
    const obj = err as Record<string, unknown>
    if (typeof obj.message === 'string') return obj.message
  }
  return '发生未知错误'
}

export const gitApi = {
  openRepo: (path: string) => invoke<RepoSummary>('cmd_open_repo', { path }),
  watchRepo: (path: string | null) => invoke<void>('cmd_watch_repo', { path }),
  initRepo: (path: string) => invoke<RepoSummary>('cmd_init_repo', { path }),
  cloneRepo: (url: string, dest: string, depth: number | null, sparsePaths: string[]) =>
    invoke<RepoSummary>('cmd_clone_repo', { url, dest, depth, sparsePaths }),

  getWorkspaceStatus: (repoPath: string, largeThresholdMb?: number) =>
    invoke<WorkspaceStatus>('cmd_get_workspace_status', { repoPath, largeThresholdMb }),
  stageFiles: (repoPath: string, paths: string[]) =>
    invoke<void>('cmd_stage_files', { repoPath, paths }),
  stageAll: (repoPath: string) => invoke<void>('cmd_stage_all', { repoPath }),
  unstageFiles: (repoPath: string, paths: string[]) =>
    invoke<void>('cmd_unstage_files', { repoPath, paths }),
  unstageAll: (repoPath: string) => invoke<void>('cmd_unstage_all', { repoPath }),
  discardFiles: (repoPath: string, paths: string[], untracked: boolean) =>
    invoke<void>('cmd_discard_files', { repoPath, paths, untracked }),
  ignorePattern: (repoPath: string, pattern: string) =>
    invoke<void>('cmd_ignore_pattern', { repoPath, pattern }),

  getFileDiff: (
    repoPath: string,
    filePath: string,
    staged: boolean,
    largeThresholdMb?: number,
    forceText?: boolean,
  ) =>
    invoke<DiffPayload>('cmd_get_file_diff', {
      repoPath,
      filePath,
      staged,
      largeThresholdMb,
      forceText,
    }),
  readLargeFileChunk: (absPath: string, offset: number, length?: number) =>
    invoke<LargeFileChunk>('cmd_read_large_file_chunk', { absPath, offset, length }),
  applyHunkPatch: (repoPath: string, rawPatch: string, cached: boolean, reverse: boolean) =>
    invoke<void>('cmd_apply_hunk_patch', { repoPath, rawPatch, cached, reverse }),

  createCommit: (
    repoPath: string,
    message: string,
    amend: boolean,
    sign: boolean,
    noVerify: boolean,
    filesSubset: string[] | null,
  ) =>
    invoke<string>('cmd_create_commit', {
      repoPath,
      message,
      amend,
      sign,
      noVerify,
      filesSubset,
    }),

  getCommitHistory: (
    repoPath: string,
    skip: number,
    limit: number,
    branchFilter?: string | null,
    searchQuery?: string | null,
  ) =>
    invoke<CommitHistoryPage>('cmd_get_commit_history', {
      repoPath,
      skip,
      limit,
      branchFilter,
      searchQuery,
    }),
  getCommitDetail: (repoPath: string, sha: string) =>
    invoke<CommitDetail>('cmd_get_commit_detail', { repoPath, sha }),
  getCommitFileDiff: (repoPath: string, sha: string, filePath: string) =>
    invoke<DiffPayload>('cmd_get_commit_file_diff', { repoPath, sha, filePath }),
  getFileHistory: (repoPath: string, filePath: string, limit?: number) =>
    invoke<CommitItem[]>('cmd_get_file_history', { repoPath, filePath, limit }),
  getFileBlame: (repoPath: string, filePath: string) =>
    invoke<BlameLine[]>('cmd_get_file_blame', { repoPath, filePath }),
  revertCommit: (repoPath: string, sha: string, noCommit: boolean) =>
    invoke<string>('cmd_revert_commit', { repoPath, sha, noCommit }),
  checkoutCommit: (repoPath: string, sha: string) =>
    invoke<string>('cmd_checkout_commit', { repoPath, sha }),
  createPatch: (repoPath: string, sha: string, outputPath: string) =>
    invoke<void>('cmd_create_patch', { repoPath, sha, outputPath }),
  exportCommitChanges: (repoPath: string, sha: string, outputPath: string) =>
    invoke<void>('cmd_export_commit_changes', { repoPath, sha, outputPath }),
  archiveCommit: (repoPath: string, sha: string, outputPath: string) =>
    invoke<void>('cmd_archive_commit', { repoPath, sha, outputPath }),
  rewordCommit: (repoPath: string, sha: string, newMessage: string) =>
    invoke<string>('cmd_reword_commit', { repoPath, sha, newMessage }),
  squashCommits: (repoPath: string, shas: string[], newMessage: string) =>
    invoke<string>('cmd_squash_commits', { repoPath, shas, newMessage }),
  syncCommitToBranch: (repoPath: string, sha: string, targetBranch: string) =>
    invoke<string>('cmd_sync_commit_to_branch', { repoPath, sha, targetBranch }),

  listBranches: (repoPath: string) => invoke<BranchInfo[]>('cmd_list_branches', { repoPath }),
  createBranch: (repoPath: string, name: string, startPoint: string | null, checkout: boolean) =>
    invoke<void>('cmd_create_branch', { repoPath, name, startPoint, checkout }),
  checkoutBranch: (repoPath: string, branchName: string, isRemote: boolean) =>
    invoke<void>('cmd_checkout_branch', { repoPath, branchName, isRemote }),
  renameBranch: (repoPath: string, oldName: string, newName: string) =>
    invoke<void>('cmd_rename_branch', { repoPath, oldName, newName }),
  deleteBranch: (repoPath: string, name: string, force: boolean, isRemote: boolean) =>
    invoke<void>('cmd_delete_branch', { repoPath, name, force, isRemote }),
  setUpstream: (repoPath: string, localBranch: string, upstream: string) =>
    invoke<void>('cmd_set_upstream', { repoPath, localBranch, upstream }),
  compareBranches: (repoPath: string, baseRef: string, headRef: string) =>
    invoke<BranchComparison>('cmd_compare_branches', { repoPath, baseRef, headRef }),

  listTags: (repoPath: string) => invoke<TagInfo[]>('cmd_list_tags', { repoPath }),
  createTag: (repoPath: string, name: string, target: string | null, message: string | null) =>
    invoke<void>('cmd_create_tag', { repoPath, name, target, message }),
  deleteTag: (repoPath: string, name: string, remote: string | null) =>
    invoke<void>('cmd_delete_tag', { repoPath, name, remote }),
  pushTag: (repoPath: string, remote: string, name: string) =>
    invoke<void>('cmd_push_tag', { repoPath, remote, name }),

  getReflog: (repoPath: string, limit?: number) =>
    invoke<ReflogEntry[]>('cmd_get_reflog', { repoPath, limit }),
  resetToCommit: (repoPath: string, sha: string, mode: 'soft' | 'mixed' | 'hard') =>
    invoke<void>('cmd_reset_to_commit', { repoPath, sha, mode }),

  listRemotes: (repoPath: string) => invoke<RemoteInfo[]>('cmd_list_remotes', { repoPath }),
  addRemote: (repoPath: string, name: string, url: string) =>
    invoke<void>('cmd_add_remote', { repoPath, name, url }),
  setRemoteUrl: (repoPath: string, name: string, url: string) =>
    invoke<void>('cmd_set_remote_url', { repoPath, name, url }),
  renameRemote: (repoPath: string, oldName: string, newName: string) =>
    invoke<void>('cmd_rename_remote', { repoPath, oldName, newName }),
  removeRemote: (repoPath: string, name: string) =>
    invoke<void>('cmd_remove_remote', { repoPath, name }),

  fetchRemote: (repoPath: string, remoteName: string | null, prune: boolean) =>
    invoke<string>('cmd_fetch_remote', { repoPath, remoteName, prune }),
  pullRemote: (repoPath: string, remoteName: string, branch: string, rebase: boolean) =>
    invoke<string>('cmd_pull_remote', { repoPath, remoteName, branch, rebase }),
  pushRemote: (
    repoPath: string,
    remoteName: string,
    branch: string,
    forceWithLease: boolean,
    pushTags: boolean,
    setUpstream: boolean,
  ) =>
    invoke<string>('cmd_push_remote', {
      repoPath,
      remoteName,
      branch,
      forceWithLease,
      pushTags,
      setUpstream,
    }),

  mergeBranch: (repoPath: string, branchName: string, mode: 'normal' | 'no-ff' | 'squash') =>
    invoke<string>('cmd_merge_branch', { repoPath, branchName, mode }),
  rebaseBranch: (repoPath: string, ontoBranch: string) =>
    invoke<string>('cmd_rebase_branch', { repoPath, ontoBranch }),
  getRebaseCommits: (repoPath: string, baseSha: string) =>
    invoke<RebaseTodoEntry[]>('cmd_get_rebase_commits', { repoPath, baseSha }),
  executeInteractiveRebase: (repoPath: string, baseSha: string, entries: RebaseTodoEntry[]) =>
    invoke<string>('cmd_execute_interactive_rebase', { repoPath, baseSha, entries }),

  getConflicts: (repoPath: string) => invoke<ConflictFile[]>('cmd_get_conflicts', { repoPath }),
  resolveConflictFile: (repoPath: string, filePath: string, resolvedContent: string) =>
    invoke<void>('cmd_resolve_conflict_file', { repoPath, filePath, resolvedContent }),
  resolveConflictsWithStrategy: (
    repoPath: string,
    paths: string[],
    strategy: 'ours' | 'theirs' | 'mark-resolved' | 'mark-unresolved',
  ) =>
    invoke<void>('cmd_resolve_conflicts_with_strategy', { repoPath, paths, strategy }),
  continueOperation: (repoPath: string) => invoke<string>('cmd_continue_operation', { repoPath }),
  skipOperation: (repoPath: string) => invoke<string>('cmd_skip_operation', { repoPath }),
  abortOperation: (repoPath: string) => invoke<string>('cmd_abort_operation', { repoPath }),

  listStashes: (repoPath: string) => invoke<StashItem[]>('cmd_list_stashes', { repoPath }),
  saveStash: (repoPath: string, message: string | null, includeUntracked: boolean) =>
    invoke<string>('cmd_save_stash', { repoPath, message, includeUntracked }),
  getStashDiff: (repoPath: string, index: number) =>
    invoke<DiffPayload>('cmd_get_stash_diff', { repoPath, index }),
  applyStash: (repoPath: string, index: number) =>
    invoke<string>('cmd_apply_stash', { repoPath, index }),
  popStash: (repoPath: string, index: number) =>
    invoke<string>('cmd_pop_stash', { repoPath, index }),
  dropStash: (repoPath: string, index: number) =>
    invoke<string>('cmd_drop_stash', { repoPath, index }),

  analyzeCherryPick: (repoPath: string, shas: string[]) =>
    invoke<CherryPickAnalysis>('cmd_analyze_cherry_pick', { repoPath, shas }),
  executeCherryPickBatch: (repoPath: string, request: CherryPickBatchRequest) =>
    invoke<CherryPickProgressEvent>('cmd_execute_cherry_pick_batch', { repoPath, request }),
  continueCherryPickBatch: (repoPath: string) =>
    invoke<CherryPickProgressEvent>('cmd_continue_cherry_pick_batch', { repoPath }),
  skipCherryPickBatch: (repoPath: string) =>
    invoke<CherryPickProgressEvent>('cmd_skip_cherry_pick_batch', { repoPath }),
  abortRollbackCherryPick: (repoPath: string) =>
    invoke<string>('cmd_abort_rollback_cherry_pick', { repoPath }),

  listFileLocks: (repoPath: string) => invoke<FileLockEntry[]>('cmd_list_file_locks', { repoPath }),
  lockFile: (repoPath: string, filePath: string, owner?: string, reason?: string) =>
    invoke<FileLockEntry>('cmd_lock_file', { repoPath, filePath, owner, reason }),
  unlockFile: (repoPath: string, filePath: string) =>
    invoke<void>('cmd_unlock_file', { repoPath, filePath }),

  listSubmodules: (repoPath: string) =>
    invoke<SubmoduleInfo[]>('cmd_list_submodules', { repoPath }),
  submoduleAction: (
    repoPath: string,
    action: 'init' | 'sync' | 'update' | 'add',
    url?: string,
    localPath?: string,
  ) => invoke<string>('cmd_submodule_action', { repoPath, action, url, localPath }),

  getLfsStatus: (repoPath: string) => invoke<LfsStatus>('cmd_get_lfs_status', { repoPath }),
  lfsInstall: (repoPath: string) => invoke<string>('cmd_lfs_install', { repoPath }),
  lfsTrack: (repoPath: string, pattern: string) =>
    invoke<string>('cmd_lfs_track', { repoPath, pattern }),
  lfsUntrack: (repoPath: string, pattern: string) =>
    invoke<string>('cmd_lfs_untrack', { repoPath, pattern }),
  lfsPull: (repoPath: string) => invoke<string>('cmd_lfs_pull', { repoPath }),
  lfsPush: (repoPath: string, remote: string) =>
    invoke<string>('cmd_lfs_push', { repoPath, remote }),

  loadSettings: () => invoke<AppSettings>('cmd_load_settings'),
  saveSettings: (settings: AppSettings) => invoke<void>('cmd_save_settings', { settings }),
  getGitUserConfig: (repoPath: string | null, scope: 'global' | 'local') =>
    invoke<GitUserConfig>('cmd_get_git_user_config', { repoPath, scope }),
  setGitUserConfig: (repoPath: string | null, cfg: GitUserConfig) =>
    invoke<void>('cmd_set_git_user_config', { repoPath, cfg }),
  openInExplorer: (targetPath: string) => invoke<void>('cmd_open_in_explorer', { targetPath }),
  openInTerminal: (repoPath: string, terminalApp?: string) =>
    invoke<void>('cmd_open_in_terminal', { repoPath, terminalApp }),
  openExternalDiff: (repoPath: string, filePath: string, toolCmd?: string) =>
    invoke<void>('cmd_open_external_diff', { repoPath, filePath, toolCmd }),
}

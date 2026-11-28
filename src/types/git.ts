export interface RepoSummary {
  path: string
  name: string
  headBranch: string
  headSha: string
  isDetached: boolean
  isBare: boolean
  ahead: number
  behind: number
  repoState: string
  hasConflicts: boolean
  stagedCount: number
  unstagedCount: number
}

export interface FileLockEntry {
  path: string
  owner: string
  reason: string
  lockedAt: number
}

export interface FileStatusEntry {
  path: string
  oldPath?: string | null
  status: string
  staged: boolean
  unstaged: boolean
  untracked: boolean
  conflicted: boolean
  sizeBytes: number
  isLargeFile: boolean
  isBinary: boolean
  lockInfo?: FileLockEntry | null
}

export interface WorkspaceStatus {
  staged: FileStatusEntry[]
  unstaged: FileStatusEntry[]
  untracked: FileStatusEntry[]
  conflicted: FileStatusEntry[]
  totalChanged: number
  elapsedMs: number
}

export interface DiffLine {
  origin: string
  oldLineno?: number | null
  newLineno?: number | null
  content: string
}

export interface DiffHunk {
  index: number
  header: string
  oldStart: number
  oldLines: number
  newStart: number
  newLines: number
  rawPatch: string
  lines: DiffLine[]
}

export interface DiffPayload {
  filePath: string
  absPath: string
  isBinary: boolean
  isImage: boolean
  isLargeFile: boolean
  fileSize: number
  additions: number
  deletions: number
  hunks: DiffHunk[]
  rawUnified: string
}

export interface LargeFileChunk {
  absPath: string
  offset: number
  nextOffset?: number | null
  totalSize: number
  content: string
}

export interface RefBadge {
  name: string
  kind: 'branch' | 'remote' | 'tag' | 'head' | string
  isHead: boolean
}

export interface CommitItem {
  sha: string
  shortSha: string
  parents: string[]
  authorName: string
  authorEmail: string
  timestamp: number
  summary: string
  refs: RefBadge[]
}

export interface CommitHistoryPage {
  commits: CommitItem[]
  hasMore: boolean
  nextSkip: number
}

export interface CommitFileChange {
  path: string
  oldPath?: string | null
  status: string
  additions: number
  deletions: number
}

export interface CommitDetail {
  sha: string
  shortSha: string
  parents: string[]
  authorName: string
  authorEmail: string
  committerName: string
  timestamp: number
  message: string
  files: CommitFileChange[]
  totalAdditions: number
  totalDeletions: number
}

export interface BlameLine {
  lineNo: number
  sha: string
  shortSha: string
  author: string
  timestamp: number
  content: string
}

export interface BranchInfo {
  name: string
  fullName: string
  isRemote: boolean
  isHead: boolean
  upstream?: string | null
  targetSha: string
  ahead: number
  behind: number
  lastCommitTime: number
  lastCommitSummary: string
}

export interface BranchComparison {
  baseRef: string
  headRef: string
  commits: CommitItem[]
  files: CommitFileChange[]
}

export interface RemoteInfo {
  name: string
  fetchUrl: string
  pushUrl: string
}

export interface TagInfo {
  name: string
  targetSha: string
  message?: string | null
  tagger?: string | null
  timestamp?: number | null
  isAnnotated: boolean
}

export interface StashItem {
  index: number
  sha: string
  message: string
  branch: string
  timestamp: number
}

export interface ReflogEntry {
  index: number
  sha: string
  shortSha: string
  action: string
  message: string
  committer: string
  timestamp: number
}

export interface SubmoduleInfo {
  name: string
  path: string
  url?: string | null
  headSha?: string | null
  status: string
}

export interface LfsTrackedFile {
  oid: string
  path: string
  downloaded: boolean
}

export interface LfsStatus {
  installed: boolean
  version?: string | null
  initialized: boolean
  patterns: string[]
  files: LfsTrackedFile[]
}

export interface ConflictHunk {
  id: number
  startLine: number
  endLine: number
  oursLabel: string
  theirsLabel: string
  oursContent: string
  theirsContent: string
  baseContent?: string | null
}

export interface ConflictFile {
  path: string
  rawContent: string
  hunks: ConflictHunk[]
}

export interface RebaseTodoEntry {
  sha: string
  shortSha: string
  action: 'pick' | 'reword' | 'edit' | 'squash' | 'fixup' | 'drop'
  message: string
  author: string
}

export interface MergeParentOption {
  index: number
  sha: string
  summary: string
}

export interface CherryPickCommitAnalysis {
  sha: string
  shortSha: string
  summary: string
  authorName: string
  timestamp: number
  alreadyApplied: boolean
  isEmpty: boolean
  isMerge: boolean
  mergeParents: MergeParentOption[]
  selectedMainline?: number | null
  warnings: string[]
}

export interface CherryPickAnalysis {
  orderedCommits: CherryPickCommitAnalysis[]
  reordered: boolean
  isContiguous: boolean
  gapWarnings: string[]
  hasWarnings: boolean
}

export interface CherryPickItemRequest {
  sha: string
  mainline?: number | null
}

export interface CherryPickBatchRequest {
  items: CherryPickItemRequest[]
  noCommit: boolean
  emptyStrategy: 'skip' | 'allow'
  preserveAuthor: boolean
}

export interface CherryPickProgressEvent {
  phase: string
  currentIndex: number
  total: number
  currentSha: string
  currentSummary: string
  message: string
  status: 'running' | 'done' | 'skipped' | 'conflict' | 'completed'
  canUndo: boolean
}

export interface TaskProgressEvent {
  taskId: string
  operation: string
  progress?: number | null
  message: string
  done: boolean
}

export interface RecentRepo {
  path: string
  name: string
  lastOpened: number
  pinned: boolean
}

export interface CommitTemplate {
  id: string
  name: string
  content: string
}

export interface ShortcutBinding {
  action: string
  label: string
  keys: string
}

export interface AppSettings {
  theme: string
  followSystemTheme: boolean
  largeFileThresholdMb: number
  historyPageSize: number
  externalDiffTool: string
  externalMergeTool: string
  terminalApp: string
  recentRepos: RecentRepo[]
  openRepoPaths?: string[]
  lastActiveRepoPath?: string | null
  commitTemplates: CommitTemplate[]
  shortcuts: ShortcutBinding[]
}

export interface GitUserConfig {
  scope: 'global' | 'local'
  name: string
  email: string
  signingKey: string
  gpgSign: boolean
}

export type ActiveView = 'workspace' | 'history' | 'stash' | 'submodule-lfs' | 'reflog'

export interface ChangelistGroup {
  id: string
  name: string
  files: string[]
}

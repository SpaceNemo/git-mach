import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { gitApi, extractErrorMessage } from '@/api/tauri'
import { useAppStore } from './useAppStore'
import type {
  ChangelistGroup,
  DiffPayload,
  FileStatusEntry,
  LargeFileChunk,
  WorkspaceStatus,
} from '@/types/git'

export const useWorkspaceStore = defineStore('workspace', () => {
  const status = ref<WorkspaceStatus>({
    staged: [],
    unstaged: [],
    untracked: [],
    conflicted: [],
    totalChanged: 0,
    elapsedMs: 0,
  })
  const loading = ref(false)
  const filterQuery = ref('')
  const selectedFile = ref<FileStatusEntry | null>(null)
  const diffPayload = ref<DiffPayload | null>(null)
  const diffLoading = ref(false)
  const diffMode = ref<'unified' | 'split'>('unified')
  const largeChunk = ref<LargeFileChunk | null>(null)
  const largeChunkLoading = ref(false)

  // UGit 变更集分组：Map<GroupId, File[]> 持久化到 localStorage
  const changelists = ref<ChangelistGroup[]>([])
  const activeCommitGroupId = ref<string | null>(null)

  function changelistStorageKey(repoPath: string) {
    return `gitmach:changelists:${repoPath}`
  }

  function loadChangelists(repoPath: string) {
    try {
      const raw = localStorage.getItem(changelistStorageKey(repoPath))
      if (raw) {
        changelists.value = JSON.parse(raw)
        return
      }
    } catch {
      // ignore
    }
    changelists.value = [
      { id: 'default', name: '默认变更集', files: [] },
    ]
  }

  function persistChangelists(repoPath: string) {
    try {
      localStorage.setItem(changelistStorageKey(repoPath), JSON.stringify(changelists.value))
    } catch {
      // ignore
    }
  }

  function createChangelist(repoPath: string, name: string) {
    const trimmed = name.trim()
    if (!trimmed) return
    changelists.value.push({
      id: `cl-${Date.now()}`,
      name: trimmed,
      files: [],
    })
    persistChangelists(repoPath)
  }

  function deleteChangelist(repoPath: string, id: string) {
    if (id === 'default') return
    changelists.value = changelists.value.filter((g) => g.id !== id)
    if (activeCommitGroupId.value === id) activeCommitGroupId.value = null
    persistChangelists(repoPath)
  }

  function assignFileToChangelist(repoPath: string, filePath: string, groupId: string) {
    for (const g of changelists.value) {
      g.files = g.files.filter((f) => f !== filePath)
    }
    const target = changelists.value.find((g) => g.id === groupId)
    if (target && !target.files.includes(filePath)) {
      target.files.push(filePath)
    }
    persistChangelists(repoPath)
  }

  const allUnstagedAndUntracked = computed(() => [
    ...status.value.unstaged,
    ...status.value.untracked,
  ])

  const filteredStaged = computed(() => {
    const q = filterQuery.value.trim().toLowerCase()
    if (!q) return status.value.staged
    return status.value.staged.filter((f) => f.path.toLowerCase().includes(q))
  })

  const filteredUnstaged = computed(() => {
    const q = filterQuery.value.trim().toLowerCase()
    const list = allUnstagedAndUntracked.value
    if (!q) return list
    return list.filter((f) => f.path.toLowerCase().includes(q))
  })

  async function refreshStatus(repoPath: string) {
    const app = useAppStore()
    loading.value = true
    try {
      const res = await gitApi.getWorkspaceStatus(
        repoPath,
        app.settings.largeFileThresholdMb,
      )
      status.value = res
      loadChangelists(repoPath)

      // 保持当前选中文件或自动选中第一项
      if (selectedFile.value) {
        const match =
          res.staged.find(
            (f) => f.path === selectedFile.value?.path && selectedFile.value.staged,
          ) ??
          res.unstaged.find((f) => f.path === selectedFile.value?.path) ??
          res.untracked.find((f) => f.path === selectedFile.value?.path) ??
          res.conflicted.find((f) => f.path === selectedFile.value?.path)
        if (match) {
          selectedFile.value = match
          await loadDiff(repoPath, match)
        } else {
          selectedFile.value = null
          diffPayload.value = null
        }
      }
    } catch (e) {
      app.pushToast('error', '刷新工作区失败', extractErrorMessage(e))
    } finally {
      loading.value = false
    }
  }

  async function selectFile(repoPath: string, file: FileStatusEntry) {
    selectedFile.value = file
    await loadDiff(repoPath, file, false)
  }

  async function loadDiff(repoPath: string, file: FileStatusEntry, forceText = false) {
    const app = useAppStore()
    diffLoading.value = true
    largeChunk.value = null
    try {
      const payload = await gitApi.getFileDiff(
        repoPath,
        file.path,
        file.staged,
        app.settings.largeFileThresholdMb,
        forceText,
      )
      diffPayload.value = payload
    } catch (e) {
      app.pushToast('error', '加载文件差异失败', extractErrorMessage(e))
      diffPayload.value = null
    } finally {
      diffLoading.value = false
    }
  }

  async function loadLargeChunk(absPath: string, offset: number) {
    const app = useAppStore()
    largeChunkLoading.value = true
    try {
      largeChunk.value = await gitApi.readLargeFileChunk(absPath, offset, 64 * 1024)
    } catch (e) {
      app.pushToast('error', '读取大文件分块失败', extractErrorMessage(e))
    } finally {
      largeChunkLoading.value = false
    }
  }

  async function stageFiles(repoPath: string, paths: string[]) {
    const app = useAppStore()
    try {
      await gitApi.stageFiles(repoPath, paths)
      await Promise.all([refreshStatus(repoPath), app.refreshActiveSummary()])
    } catch (e) {
      app.pushToast('error', '暂存失败', extractErrorMessage(e))
    }
  }

  async function stageAll(repoPath: string) {
    const app = useAppStore()
    try {
      await gitApi.stageAll(repoPath)
      await Promise.all([refreshStatus(repoPath), app.refreshActiveSummary()])
    } catch (e) {
      app.pushToast('error', '全部暂存失败', extractErrorMessage(e))
    }
  }

  async function unstageFiles(repoPath: string, paths: string[]) {
    const app = useAppStore()
    try {
      await gitApi.unstageFiles(repoPath, paths)
      await Promise.all([refreshStatus(repoPath), app.refreshActiveSummary()])
    } catch (e) {
      app.pushToast('error', '取消暂存失败', extractErrorMessage(e))
    }
  }

  async function unstageAll(repoPath: string) {
    const app = useAppStore()
    try {
      await gitApi.unstageAll(repoPath)
      await Promise.all([refreshStatus(repoPath), app.refreshActiveSummary()])
    } catch (e) {
      app.pushToast('error', '全部取消暂存失败', extractErrorMessage(e))
    }
  }

  async function discardFiles(repoPath: string, paths: string[], untracked: boolean) {
    const app = useAppStore()
    try {
      await gitApi.discardFiles(repoPath, paths, untracked)
      app.pushToast('success', '已丢弃工作区变更')
      await Promise.all([refreshStatus(repoPath), app.refreshActiveSummary()])
    } catch (e) {
      app.pushToast('error', '丢弃变更失败', extractErrorMessage(e))
    }
  }

  async function applyHunk(
    repoPath: string,
    rawPatch: string,
    action: 'stage' | 'unstage' | 'discard',
  ) {
    const app = useAppStore()
    try {
      const cached = action === 'stage' || action === 'unstage'
      const reverse = action === 'unstage' || action === 'discard'
      await gitApi.applyHunkPatch(repoPath, rawPatch, cached, reverse)
      await Promise.all([refreshStatus(repoPath), app.refreshActiveSummary()])
    } catch (e) {
      app.pushToast('error', '块级操作失败', extractErrorMessage(e))
    }
  }

  async function toggleFileLock(repoPath: string, file: FileStatusEntry) {
    const app = useAppStore()
    try {
      if (file.lockInfo) {
        await gitApi.unlockFile(repoPath, file.path)
        app.pushToast('info', '已解除文件锁定', file.path)
      } else {
        await gitApi.lockFile(repoPath, file.path)
        app.pushToast('success', '已锁定二进制文件', file.path)
      }
      await refreshStatus(repoPath)
    } catch (e) {
      app.pushToast('error', '文件锁操作失败', extractErrorMessage(e))
    }
  }

  function resetForRepo() {
    status.value = {
      staged: [],
      unstaged: [],
      untracked: [],
      conflicted: [],
      totalChanged: 0,
      elapsedMs: 0,
    }
    selectedFile.value = null
    diffPayload.value = null
    largeChunk.value = null
    activeCommitGroupId.value = null
    filterQuery.value = ''
  }

  return {
    status,
    loading,
    filterQuery,
    selectedFile,
    diffPayload,
    diffLoading,
    diffMode,
    largeChunk,
    largeChunkLoading,
    changelists,
    activeCommitGroupId,
    filteredStaged,
    filteredUnstaged,
    resetForRepo,
    refreshStatus,
    selectFile,
    loadDiff,
    loadLargeChunk,
    stageFiles,
    stageAll,
    unstageFiles,
    unstageAll,
    discardFiles,
    applyHunk,
    toggleFileLock,
    createChangelist,
    deleteChangelist,
    assignFileToChangelist,
  }
})

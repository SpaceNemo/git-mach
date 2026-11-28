import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { gitApi, extractErrorMessage } from '@/api/tauri'
import { useAppStore } from './useAppStore'
import { computeCommitGraph, type CommitGraphRow } from '@/utils/graphLayout'
import type { CommitDetail, CommitItem, DiffPayload } from '@/types/git'

export const useHistoryStore = defineStore('history', () => {
  const commits = ref<CommitItem[]>([])
  const hasMore = ref(false)
  const nextSkip = ref(0)
  const loading = ref(false)
  const loadingMore = ref(false)

  const branchFilter = ref<string>('__ALL__')
  const searchQuery = ref('')

  const activeCommitSha = ref<string | null>(null)
  const commitDetail = ref<CommitDetail | null>(null)
  const detailLoading = ref(false)
  const selectedDetailFile = ref<string | null>(null)
  const commitFileDiff = ref<DiffPayload | null>(null)

  // CP-01 多选支持 & 版本对比起点 & 图谱定位
  const selectedShas = ref<string[]>([])
  const lastClickedIndex = ref<number>(-1)
  const compareStartSha = ref<string | null>(null)
  const scrollTargetSha = ref<string | null>(null)
  const scrollTrigger = ref(0)
  const flashSha = ref<string | null>(null)

  const graphMap = computed<Map<string, CommitGraphRow>>(() =>
    computeCommitGraph(commits.value),
  )

  const maxGraphLanes = computed(() => {
    let max = 1
    for (const row of graphMap.value.values()) {
      if (row.maxLanes > max) max = row.maxLanes
    }
    return max
  })

  async function loadInitialHistory(repoPath: string) {
    const app = useAppStore()
    loading.value = true
    commits.value = []
    nextSkip.value = 0
    selectedShas.value = []
    try {
      const page = await gitApi.getCommitHistory(
        repoPath,
        0,
        app.settings.historyPageSize || 150,
        branchFilter.value,
        searchQuery.value,
      )
      commits.value = page.commits
      hasMore.value = page.hasMore
      nextSkip.value = page.nextSkip
      if (page.commits.length > 0) {
        await selectSingleCommit(repoPath, page.commits[0].sha, 0)
      } else {
        activeCommitSha.value = null
        commitDetail.value = null
      }
    } catch (e) {
      app.pushToast('error', '加载提交历史失败', extractErrorMessage(e))
    } finally {
      loading.value = false
    }
  }

  async function loadMoreHistory(repoPath: string) {
    if (!hasMore.value || loadingMore.value || loading.value) return
    const app = useAppStore()
    loadingMore.value = true
    try {
      const page = await gitApi.getCommitHistory(
        repoPath,
        nextSkip.value,
        app.settings.historyPageSize || 150,
        branchFilter.value,
        searchQuery.value,
      )
      const existing = new Set(commits.value.map((c) => c.sha))
      const fresh = page.commits.filter((c) => !existing.has(c.sha))
      commits.value = [...commits.value, ...fresh]
      hasMore.value = page.hasMore
      nextSkip.value = page.nextSkip
    } catch (e) {
      app.pushToast('error', '增量加载历史失败', extractErrorMessage(e))
    } finally {
      loadingMore.value = false
    }
  }

  async function selectSingleCommit(repoPath: string, sha: string, index: number) {
    activeCommitSha.value = sha
    lastClickedIndex.value = index
    selectedShas.value = [sha]
    await loadCommitDetail(repoPath, sha)
  }

  function handleCommitClick(
    repoPath: string,
    sha: string,
    index: number,
    ev: MouseEvent,
  ) {
    if (ev.shiftKey && lastClickedIndex.value >= 0) {
      const start = Math.min(lastClickedIndex.value, index)
      const end = Math.max(lastClickedIndex.value, index)
      const range = commits.value.slice(start, end + 1).map((c) => c.sha)
      const set = new Set([...selectedShas.value, ...range])
      selectedShas.value = Array.from(set)
      activeCommitSha.value = sha
      void loadCommitDetail(repoPath, sha)
      return
    }
    if (ev.ctrlKey || ev.metaKey) {
      if (selectedShas.value.includes(sha)) {
        selectedShas.value = selectedShas.value.filter((s) => s !== sha)
      } else {
        selectedShas.value = [...selectedShas.value, sha]
      }
      lastClickedIndex.value = index
      activeCommitSha.value = sha
      void loadCommitDetail(repoPath, sha)
      return
    }
    void selectSingleCommit(repoPath, sha, index)
  }

  function setBoxSelectedRange(startIndex: number, endIndex: number) {
    const start = Math.max(0, Math.min(startIndex, endIndex))
    const end = Math.min(commits.value.length - 1, Math.max(startIndex, endIndex))
    selectedShas.value = commits.value.slice(start, end + 1).map((c) => c.sha)
  }

  function clearSelection() {
    selectedShas.value = []
  }

  async function loadCommitDetail(repoPath: string, sha: string) {
    const app = useAppStore()
    detailLoading.value = true
    selectedDetailFile.value = null
    commitFileDiff.value = null
    try {
      const detail = await gitApi.getCommitDetail(repoPath, sha)
      commitDetail.value = detail
      if (detail.files.length > 0) {
        await loadCommitFileDiff(repoPath, sha, detail.files[0].path)
      }
    } catch (e) {
      app.pushToast('error', '读取提交详情失败', extractErrorMessage(e))
    } finally {
      detailLoading.value = false
    }
  }

  async function loadCommitFileDiff(repoPath: string, sha: string, filePath: string) {
    selectedDetailFile.value = filePath
    try {
      commitFileDiff.value = await gitApi.getCommitFileDiff(repoPath, sha, filePath)
    } catch {
      commitFileDiff.value = null
    }
  }

  function resetForRepo() {
    commits.value = []
    hasMore.value = false
    nextSkip.value = 0
    branchFilter.value = '__ALL__'
    searchQuery.value = ''
    activeCommitSha.value = null
    commitDetail.value = null
    selectedDetailFile.value = null
    commitFileDiff.value = null
    selectedShas.value = []
    lastClickedIndex.value = -1
    compareStartSha.value = null
    scrollTargetSha.value = null
    flashSha.value = null
  }

  async function locateCommit(repoPath: string, sha: string) {
    if (!sha) return
    let idx = commits.value.findIndex((c) => c.sha === sha)
    if (idx === -1 && branchFilter.value !== '__ALL__') {
      branchFilter.value = '__ALL__'
      await loadInitialHistory(repoPath)
      idx = commits.value.findIndex((c) => c.sha === sha)
    }
    let guard = 0
    while (idx === -1 && hasMore.value && guard < 10) {
      guard++
      await loadMoreHistory(repoPath)
      idx = commits.value.findIndex((c) => c.sha === sha)
    }
    if (idx !== -1) {
      await selectSingleCommit(repoPath, sha, idx)
      scrollTargetSha.value = sha
      flashSha.value = sha
      scrollTrigger.value++
      setTimeout(() => {
        if (flashSha.value === sha) {
          flashSha.value = null
        }
      }, 2200)
    } else {
      useAppStore().pushToast('info', '暂未在当前历史视图找到该提交', sha.slice(0, 7))
    }
  }

  return {
    commits,
    hasMore,
    loading,
    loadingMore,
    branchFilter,
    searchQuery,
    activeCommitSha,
    commitDetail,
    detailLoading,
    selectedDetailFile,
    commitFileDiff,
    selectedShas,
    compareStartSha,
    scrollTargetSha,
    scrollTrigger,
    flashSha,
    graphMap,
    maxGraphLanes,
    resetForRepo,
    locateCommit,
    loadInitialHistory,
    loadMoreHistory,
    selectSingleCommit,
    handleCommitClick,
    setBoxSelectedRange,
    clearSelection,
    loadCommitDetail,
    loadCommitFileDiff,
  }
})

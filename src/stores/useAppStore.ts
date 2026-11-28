import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { listen } from '@tauri-apps/api/event'
import { gitApi, extractErrorMessage } from '@/api/tauri'
import { applyThemeToDom } from '@/themes/themes'
import type {
  ActiveView,
  AppSettings,
  RecentRepo,
  RepoSummary,
  TaskProgressEvent,
} from '@/types/git'

export interface ToastItem {
  id: string
  type: 'info' | 'success' | 'warning' | 'error'
  title: string
  message?: string
}

export interface RepoTab {
  path: string
  name: string
  summary: RepoSummary
}

export const useAppStore = defineStore('app', () => {
  const settings = ref<AppSettings>({
    theme: 'obsidian-mach',
    followSystemTheme: false,
    largeFileThresholdMb: 5,
    historyPageSize: 150,
    externalDiffTool: '',
    externalMergeTool: '',
    terminalApp: '',
    recentRepos: [],
    openRepoPaths: [],
    lastActiveRepoPath: null,
    commitTemplates: [],
    shortcuts: [],
  })

  const initialized = ref(false)
  const openTabs = ref<RepoTab[]>([])
  const activeRepoPath = ref<string | null>(null)
  const activeView = ref<ActiveView>('history')
  const repoHubTab = ref<'local' | 'clone' | 'add' | 'create'>('local')

  function openNewRepoTab(tab: 'local' | 'clone' | 'add' | 'create' = 'local') {
    repoHubTab.value = tab
    activeRepoPath.value = null
  }

  const toasts = ref<ToastItem[]>([])
  const currentTask = ref<TaskProgressEvent | null>(null)

  const showCloneModal = ref(false)
  const showSettingsModal = ref(false)
  const showCommandPalette = ref(false)
  const showConflictModal = ref(false)
  const showRebaseModal = ref(false)
  const showBranchCompareModal = ref(false)
  const showBatchCherryPickModal = ref(false)
  const fileInspectorTarget = ref<{ path: string; mode: 'history' | 'blame' } | null>(null)
  const compareRefs = ref<{ base: string; head: string } | null>(null)

  function openCompareWith(base: string, head: string) {
    compareRefs.value = { base, head }
    showBranchCompareModal.value = true
  }

  const activeTab = computed(() =>
    openTabs.value.find((t) => t.path === activeRepoPath.value) ?? null,
  )
  const activeSummary = computed(() => activeTab.value?.summary ?? null)

  let listenersBound = false

  function pushToast(
    type: ToastItem['type'],
    title: string,
    message?: string,
    durationMs = 3600,
  ) {
    const id = `${Date.now()}-${Math.random().toString(36).slice(2, 7)}`
    toasts.value.push({ id, type, title, message })
    setTimeout(() => {
      toasts.value = toasts.value.filter((t) => t.id !== id)
    }, durationMs)
  }

  function resolveRepoDisplayName(path: string, fallbackName: string): string {
    const custom = settings.value.recentRepos.find((r) => r.path === path)?.name?.trim()
    return custom || fallbackName
  }

  async function persistSessionState(nextRecentRepos?: RecentRepo[]) {
    const openRepoPaths = openTabs.value.map((t) => t.path)
    const lastActiveRepoPath =
      activeRepoPath.value ??
      (openRepoPaths.length > 0
        ? settings.value.lastActiveRepoPath && openRepoPaths.includes(settings.value.lastActiveRepoPath)
          ? settings.value.lastActiveRepoPath
          : openRepoPaths[0]
        : null)
    await saveSettings({
      ...settings.value,
      recentRepos: nextRecentRepos ?? settings.value.recentRepos,
      openRepoPaths,
      lastActiveRepoPath,
    })
  }

  async function initApp(onRepoChangeCallback?: (repoPath: string) => void) {
    try {
      try {
        const loaded = await gitApi.loadSettings()
        settings.value = {
          ...loaded,
          recentRepos: loaded.recentRepos ?? [],
          openRepoPaths: loaded.openRepoPaths ?? [],
          lastActiveRepoPath: loaded.lastActiveRepoPath ?? null,
        }
        applyThemeToDom(settings.value.theme, settings.value.followSystemTheme)
      } catch (e) {
        applyThemeToDom('obsidian-mach', false)
        pushToast('warning', '读取配置失败，已使用默认配置', extractErrorMessage(e))
      }

      if (!listenersBound) {
        listenersBound = true
        await listen<TaskProgressEvent>('task-progress', (ev) => {
          currentTask.value = ev.payload
          if (ev.payload.done) {
            setTimeout(() => {
              if (currentTask.value?.taskId === ev.payload.taskId) {
                currentTask.value = null
              }
            }, 2600)
          }
        })

        await listen<string>('workspace-changed', (ev) => {
          if (ev.payload === activeRepoPath.value && onRepoChangeCallback) {
            onRepoChangeCallback(ev.payload)
          }
        })
      }

      // 恢复历史打开的顶部仓库 Tab 与上次激活仓库；首次无记录时保留欢迎/添加仓库页面
      const savedOpen = Array.from(new Set(settings.value.openRepoPaths ?? []))
      const fromOpenList = savedOpen.length > 0
      const candidatePaths = fromOpenList
        ? savedOpen
        : [...settings.value.recentRepos]
            .sort((a, b) => Number(b.pinned) - Number(a.pinned) || b.lastOpened - a.lastOpened)
            .slice(0, 8)
            .map((r) => r.path)

      if (candidatePaths.length > 0) {
        const opened = await Promise.all(
          candidatePaths.map(async (p) => {
            try {
              return await gitApi.openRepo(p)
            } catch {
              return null
            }
          }),
        )

        const seen = new Set<string>()
        const restoredTabs: RepoTab[] = []
        for (const summary of opened) {
          if (!summary || seen.has(summary.path)) continue
          seen.add(summary.path)
          restoredTabs.push({
            path: summary.path,
            name: resolveRepoDisplayName(summary.path, summary.name),
            summary,
          })
        }

        if (restoredTabs.length > 0) {
          openTabs.value = restoredTabs
          const preferred = settings.value.lastActiveRepoPath
          const targetPath =
            preferred && restoredTabs.some((t) => t.path === preferred)
              ? preferred
              : restoredTabs[0].path
          activeRepoPath.value = targetPath
          activeView.value = 'history'
          await gitApi.watchRepo(targetPath).catch(() => {})

          if (!fromOpenList || restoredTabs.length !== candidatePaths.length) {
            await persistSessionState()
          }
        } else if (fromOpenList) {
          await persistSessionState()
        }
      }
    } finally {
      initialized.value = true
    }
  }

  async function saveSettings(next: AppSettings) {
    settings.value = next
    applyThemeToDom(next.theme, next.followSystemTheme)
    try {
      await gitApi.saveSettings(next)
    } catch (e) {
      pushToast('error', '保存设置失败', extractErrorMessage(e))
    }
  }

  async function setTheme(themeId: string) {
    await saveSettings({ ...settings.value, theme: themeId })
  }

  async function openRepository(path: string): Promise<RepoSummary | null> {
    try {
      const summary = await gitApi.openRepo(path)
      const displayName = resolveRepoDisplayName(summary.path, summary.name)
      const existing = openTabs.value.find((t) => t.path === summary.path)
      if (existing) {
        existing.summary = summary
        existing.name = displayName
      } else {
        openTabs.value.push({
          path: summary.path,
          name: displayName,
          summary,
        })
      }
      activeRepoPath.value = summary.path
      activeView.value = 'history'
      await recordRecentRepo(summary.path, displayName)
      return summary
    } catch (e) {
      pushToast('error', '打开仓库失败', extractErrorMessage(e))
      return null
    }
  }

  async function refreshActiveSummary(): Promise<RepoSummary | null> {
    if (!activeRepoPath.value) return null
    try {
      const summary = await gitApi.openRepo(activeRepoPath.value)
      const tab = openTabs.value.find((t) => t.path === summary.path)
      if (tab) {
        tab.summary = summary
        tab.name = resolveRepoDisplayName(summary.path, summary.name)
      }
      return summary
    } catch {
      return null
    }
  }

  async function switchTab(path: string) {
    activeRepoPath.value = path
    await gitApi.watchRepo(path)
    await refreshActiveSummary()
    await persistSessionState()
  }

  async function closeTab(path: string) {
    const idx = openTabs.value.findIndex((t) => t.path === path)
    if (idx === -1) return
    openTabs.value.splice(idx, 1)
    if (activeRepoPath.value === path) {
      const next = openTabs.value[idx] ?? openTabs.value[idx - 1] ?? null
      activeRepoPath.value = next ? next.path : null
      await gitApi.watchRepo(activeRepoPath.value)
    }
    await persistSessionState()
  }

  async function recordRecentRepo(path: string, name: string) {
    const prev = settings.value.recentRepos.find((r) => r.path === path)
    const filtered = settings.value.recentRepos.filter((r) => r.path !== path)
    const nextList: RecentRepo[] = [
      {
        path,
        name: prev?.name?.trim() || name,
        lastOpened: Math.floor(Date.now() / 1000),
        pinned: prev?.pinned ?? false,
      },
      ...filtered,
    ].slice(0, 20)
    await persistSessionState(nextList)
  }

  async function togglePinRecent(path: string) {
    const nextList = settings.value.recentRepos.map((r) =>
      r.path === path ? { ...r, pinned: !r.pinned } : r,
    )
    await saveSettings({ ...settings.value, recentRepos: nextList })
  }

  async function renameRecentRepo(path: string, newName: string) {
    const defaultName = path.replace(/[\\/]+$/, '').split(/[\\/]/).pop() || path
    const finalName = newName.trim() || defaultName
    const nextList = settings.value.recentRepos.map((r) =>
      r.path === path ? { ...r, name: finalName } : r,
    )
    const tab = openTabs.value.find((t) => t.path === path)
    if (tab) {
      tab.name = finalName
    }
    await saveSettings({ ...settings.value, recentRepos: nextList })
  }

  async function removeRecentRepo(path: string) {
    const nextList = settings.value.recentRepos.filter((r) => r.path !== path)
    const openIdx = openTabs.value.findIndex((t) => t.path === path)
    if (openIdx !== -1) {
      openTabs.value.splice(openIdx, 1)
      if (activeRepoPath.value === path) {
        const next = openTabs.value[openIdx] ?? openTabs.value[openIdx - 1] ?? null
        activeRepoPath.value = next ? next.path : null
        await gitApi.watchRepo(activeRepoPath.value)
      }
      await persistSessionState(nextList)
      return
    }
    await saveSettings({ ...settings.value, recentRepos: nextList })
  }

  return {
    settings,
    initialized,
    openTabs,
    activeRepoPath,
    activeView,
    repoHubTab,
    openNewRepoTab,
    activeTab,
    activeSummary,
    toasts,
    currentTask,
    showCloneModal,
    showSettingsModal,
    showCommandPalette,
    showConflictModal,
    showRebaseModal,
    showBranchCompareModal,
    showBatchCherryPickModal,
    fileInspectorTarget,
    compareRefs,
    openCompareWith,
    pushToast,
    initApp,
    saveSettings,
    setTheme,
    openRepository,
    refreshActiveSummary,
    switchTab,
    closeTab,
    togglePinRecent,
    renameRecentRepo,
    removeRecentRepo,
  }
})

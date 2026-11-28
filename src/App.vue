<template>
  <div class="h-screen w-screen flex flex-col overflow-hidden bg-[var(--gm-bg)] text-[var(--gm-text)]">
    <TitleBar @repo-ready="refreshAll" />

    <ActionToolbar v-if="appStore.activeRepoPath" @refresh-all="refreshAll" />

    <main class="flex-1 min-h-0 overflow-hidden">
      <div v-if="!appStore.initialized" class="h-full w-full bg-[var(--gm-bg)]" />
      <WelcomeView v-else-if="!appStore.activeRepoPath" @repo-ready="refreshAll" />

      <SplitPane v-else direction="horizontal" :initial-size="240" :min-size="180" :max-size="380">
        <template #first>
          <SidebarNav @refresh-all="refreshAll" />
        </template>

        <template #second>
          <WorkspaceView
            v-if="appStore.activeView === 'workspace'"
            @refresh-all="refreshAll"
          />
          <HistoryView
            v-else-if="appStore.activeView === 'history'"
            @refresh-all="refreshAll"
          />
          <StashView
            v-else-if="appStore.activeView === 'stash'"
            @refresh-all="refreshAll"
          />
          <SubmoduleLfsView v-else-if="appStore.activeView === 'submodule-lfs'" />
          <ReflogView
            v-else-if="appStore.activeView === 'reflog'"
            @refresh-all="refreshAll"
          />
        </template>
      </SplitPane>
    </main>

    <StatusBar />

    <!-- 全局弹窗 -->
    <CloneModal v-if="appStore.showCloneModal" @repo-ready="refreshAll" />
    <SettingsModal v-if="appStore.showSettingsModal" />
    <CommandPalette v-if="appStore.showCommandPalette" @refresh-all="refreshAll" />
    <ConflictResolverModal v-if="appStore.showConflictModal" @refresh-all="refreshAll" />
    <InteractiveRebaseModal v-if="appStore.showRebaseModal" @refresh-all="refreshAll" />
    <BranchCompareModal v-if="appStore.showBranchCompareModal" />
    <BatchCherryPickModal v-if="appStore.showBatchCherryPickModal" @refresh-all="refreshAll" />
    <FileInspectorModal v-if="appStore.fileInspectorTarget" />

    <ToastHost />
  </div>
</template>

<script setup lang="ts">
import { onBeforeUnmount, onMounted, watch } from 'vue'
import TitleBar from '@/components/layout/TitleBar.vue'
import ActionToolbar from '@/components/layout/ActionToolbar.vue'
import SidebarNav from '@/components/layout/SidebarNav.vue'
import StatusBar from '@/components/layout/StatusBar.vue'
import SplitPane from '@/components/common/SplitPane.vue'
import ToastHost from '@/components/common/ToastHost.vue'
import WorkspaceView from '@/components/workspace/WorkspaceView.vue'
import HistoryView from '@/components/history/HistoryView.vue'
import StashView from '@/components/views/StashView.vue'
import SubmoduleLfsView from '@/components/views/SubmoduleLfsView.vue'
import ReflogView from '@/components/views/ReflogView.vue'
import WelcomeView from '@/components/modals/WelcomeView.vue'
import CloneModal from '@/components/modals/CloneModal.vue'
import SettingsModal from '@/components/modals/SettingsModal.vue'
import CommandPalette from '@/components/modals/CommandPalette.vue'
import ConflictResolverModal from '@/components/modals/ConflictResolverModal.vue'
import InteractiveRebaseModal from '@/components/modals/InteractiveRebaseModal.vue'
import BranchCompareModal from '@/components/modals/BranchCompareModal.vue'
import BatchCherryPickModal from '@/components/modals/BatchCherryPickModal.vue'
import FileInspectorModal from '@/components/modals/FileInspectorModal.vue'
import { useAppStore } from '@/stores/useAppStore'
import { useWorkspaceStore } from '@/stores/useWorkspaceStore'
import { useHistoryStore } from '@/stores/useHistoryStore'
import { useBranchStore } from '@/stores/useBranchStore'

const appStore = useAppStore()
const workspaceStore = useWorkspaceStore()
const historyStore = useHistoryStore()
const branchStore = useBranchStore()

let refreshSeq = 0

async function refreshAll(targetPath?: string) {
  const path = targetPath || appStore.activeRepoPath
  if (!path) return
  const seq = ++refreshSeq
  await Promise.all([
    appStore.refreshActiveSummary(),
    workspaceStore.refreshStatus(path),
    branchStore.refreshSidebarData(path),
    historyStore.loadInitialHistory(path),
  ])
  if (seq !== refreshSeq) return
}

watch(
  () => appStore.activeRepoPath,
  (newPath, oldPath) => {
    if (newPath && newPath !== oldPath) {
      workspaceStore.resetForRepo()
      historyStore.resetForRepo()
      branchStore.focusedBranchFullName = null
      appStore.activeView = 'history'
      void refreshAll(newPath)
    } else if (!newPath) {
      workspaceStore.resetForRepo()
      historyStore.resetForRepo()
      branchStore.focusedBranchFullName = null
    }
  },
  { immediate: true },
)

function handleKeydown(ev: KeyboardEvent) {
  if ((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === 'k') {
    ev.preventDefault()
    appStore.showCommandPalette = !appStore.showCommandPalette
  } else if ((ev.ctrlKey || ev.metaKey) && ev.key === ',') {
    ev.preventDefault()
    appStore.showSettingsModal = true
  } else if ((ev.ctrlKey || ev.metaKey) && ev.key === '1') {
    ev.preventDefault()
    appStore.activeView = 'workspace'
  } else if ((ev.ctrlKey || ev.metaKey) && ev.key === '2') {
    ev.preventDefault()
    appStore.activeView = 'history'
  } else if (ev.key === 'F5') {
    ev.preventDefault()
    void refreshAll()
  }
}

function handleGlobalContextMenu(ev: MouseEvent) {
  if (ev.defaultPrevented) return
  const target = ev.target as HTMLElement | null
  if (target) {
    const tag = target.tagName
    if (tag === 'INPUT' || tag === 'TEXTAREA' || target.isContentEditable) {
      return
    }
  }
  const selection = window.getSelection()?.toString().trim()
  if (selection) return
  ev.preventDefault()
}

onMounted(async () => {
  window.addEventListener('keydown', handleKeydown)
  window.addEventListener('contextmenu', handleGlobalContextMenu)
  await appStore.initApp((changedRepo) => {
    void workspaceStore.refreshStatus(changedRepo)
    void appStore.refreshActiveSummary()
  })
})

onBeforeUnmount(() => {
  window.removeEventListener('keydown', handleKeydown)
  window.removeEventListener('contextmenu', handleGlobalContextMenu)
})
</script>

<template>
  <footer
    class="h-[26px] shrink-0 flex items-center justify-between px-3 border-t border-[var(--gm-border)] bg-[var(--gm-sidebar)] text-[11px] text-[var(--gm-text-secondary)] select-none"
  >
    <div class="flex items-center gap-3 min-w-0">
      <template v-if="appStore.activeSummary">
        <div class="flex items-center gap-1.5 font-medium text-[var(--gm-text)]">
          <GitBranch :size="12" class="text-[var(--gm-accent)]" />
          <span>{{ appStore.activeSummary.headBranch }}</span>
        </div>

        <div class="font-mono text-[var(--gm-text-muted)] flex items-center gap-2">
          <span
            v-if="appStore.activeSummary.ahead > 0"
            class="px-1.5 py-0.5 rounded bg-[var(--gm-info-soft)] text-[var(--gm-info)] font-semibold leading-none"
          >
            ↑{{ appStore.activeSummary.ahead }}
          </span>
          <span
            v-if="appStore.activeSummary.behind > 0"
            class="px-1.5 py-0.5 rounded bg-[var(--gm-warning-soft)] text-[var(--gm-warning)] font-semibold leading-none"
          >
            ↓{{ appStore.activeSummary.behind }}
          </span>
          <span v-if="workspaceStore.status.elapsedMs > 0">
            状态刷新 {{ workspaceStore.status.elapsedMs }} ms
          </span>
        </div>

        <button
          v-if="appStore.activeSummary.repoState !== 'clean' || appStore.activeSummary.hasConflicts"
          class="flex items-center gap-1 px-2 py-0.5 rounded bg-[var(--gm-danger-soft)] text-[var(--gm-danger)] font-medium hover:opacity-90"
          @click="appStore.showConflictModal = true"
        >
          <AlertTriangle :size="11" />
          <span>
            处于 {{ stateLabel(appStore.activeSummary.repoState) }} 状态
            <template v-if="appStore.activeSummary.hasConflicts">（存在冲突，点击解决）</template>
          </span>
        </button>
      </template>
      <span v-else class="text-[var(--gm-text-muted)]">就绪 · 请打开或克隆一个 Git 仓库</span>
    </div>

    <!-- 右侧实时任务进度 -->
    <div class="flex items-center gap-3 shrink-0">
      <div v-if="appStore.currentTask" class="flex items-center gap-2 min-w-[220px] max-w-[360px]">
        <div class="flex-1 h-[5px] rounded-full bg-[var(--gm-surface)] overflow-hidden">
          <div
            v-if="appStore.currentTask.progress != null"
            class="h-full bg-[var(--gm-accent)] transition-all duration-150"
            :style="{ width: `${appStore.currentTask.progress}%` }"
          />
          <div v-else class="h-full w-full gm-mach-shimmer" />
        </div>
        <span class="truncate text-[11px] text-[var(--gm-text)] max-w-[200px]">
          {{ appStore.currentTask.message }}
        </span>
      </div>

      <span class="font-mono text-[var(--gm-text-muted)]">GitMach v1.0.0</span>
    </div>
  </footer>
</template>

<script setup lang="ts">
import { AlertTriangle, GitBranch } from 'lucide-vue-next'
import { useAppStore } from '@/stores/useAppStore'
import { useWorkspaceStore } from '@/stores/useWorkspaceStore'

const appStore = useAppStore()
const workspaceStore = useWorkspaceStore()

function stateLabel(state: string): string {
  switch (state) {
    case 'merge':
      return '合并 (Merge)'
    case 'rebase':
      return '变基 (Rebase)'
    case 'cherry-pick':
      return '拣选 (Cherry-pick)'
    case 'revert':
      return '还原 (Revert)'
    default:
      return state
  }
}
</script>

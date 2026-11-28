<template>
  <div class="h-full flex flex-col bg-[var(--gm-bg)] overflow-hidden">
    <div class="px-4 py-3 border-b border-[var(--gm-border)] bg-[var(--gm-surface)] flex items-center justify-between">
      <div>
        <h3 class="text-[13.5px] font-semibold text-[var(--gm-text)]">引用日志 (HEAD Reflog)</h3>
        <p class="text-[11.5px] text-[var(--gm-text-muted)]">
          记录本地 HEAD 指针的所有变更轨迹，支持安全回退误操作的 Reset / Rebase / Cherry-pick
        </p>
      </div>
      <button
        class="gm-btn h-7 px-3 text-[11.5px] border border-[var(--gm-border)]"
        @click="reload"
      >
        刷新日志
      </button>
    </div>

    <div class="flex-1 overflow-y-auto divide-y divide-[var(--gm-border)]/60">
      <div
        v-for="entry in branchStore.reflog"
        :key="entry.index"
        class="px-4 py-2.5 flex items-center justify-between gap-4 hover:bg-[var(--gm-surface-hover)] text-[12px]"
      >
        <div class="flex items-center gap-3 min-w-0">
          <span class="font-mono text-[11px] px-1.5 py-0.5 rounded bg-[var(--gm-surface)] border border-[var(--gm-border)] text-[var(--gm-text-muted)] shrink-0">
            HEAD@{{ `{${entry.index}\}` }}
          </span>
          <span class="font-mono text-[11.5px] text-[var(--gm-accent)] shrink-0">
            {{ entry.shortSha }}
          </span>
          <div class="min-w-0 select-text cursor-text">
            <div class="text-[var(--gm-text)] truncate">{{ entry.message }}</div>
            <div class="text-[11px] text-[var(--gm-text-muted)]">
              {{ entry.committer }} · {{ formatFullDateTime(entry.timestamp) }}
            </div>
          </div>
        </div>

        <div class="flex items-center gap-1.5 shrink-0">
          <button class="reflog-btn" @click="resetTo(entry.sha, 'soft')">Soft 回退</button>
          <button class="reflog-btn" @click="resetTo(entry.sha, 'mixed')">Mixed 回退</button>
          <button class="reflog-btn text-[var(--gm-danger)]" @click="resetTo(entry.sha, 'hard')">Hard 回退</button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onMounted } from 'vue'
import { gitApi, extractErrorMessage } from '@/api/tauri'
import { useAppStore } from '@/stores/useAppStore'
import { useBranchStore } from '@/stores/useBranchStore'
import { formatFullDateTime } from '@/utils/format'

const emit = defineEmits<{
  (e: 'refresh-all'): void
}>()

const appStore = useAppStore()
const branchStore = useBranchStore()

function reload() {
  if (appStore.activeRepoPath) {
    void branchStore.refreshReflog(appStore.activeRepoPath)
  }
}

async function resetTo(sha: string, mode: 'soft' | 'mixed' | 'hard') {
  if (!appStore.activeRepoPath) return
  if (
    mode === 'hard' &&
    !window.confirm(`确定要执行 Hard 回退至 ${sha.slice(0, 7)} 吗？未提交改动将被覆盖。`)
  ) {
    return
  }
  try {
    await gitApi.resetToCommit(appStore.activeRepoPath, sha, mode)
    appStore.pushToast('success', 'Reflog 回退成功', `${mode} -> ${sha.slice(0, 7)}`)
    emit('refresh-all')
    reload()
  } catch (e) {
    appStore.pushToast('error', '回退失败', extractErrorMessage(e))
  }
}

onMounted(reload)
</script>

<style scoped>
.reflog-btn {
  padding: 3px 8px;
  border-radius: 5px;
  font-size: 11px;
  border: 1px solid var(--gm-border);
  background: var(--gm-surface);
  cursor: pointer;
}
.reflog-btn:hover {
  border-color: var(--gm-accent);
}
</style>

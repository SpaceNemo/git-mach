<template>
  <SplitPane direction="horizontal" :initial-size="360" :min-size="260" :max-size="520">
    <template #first>
      <div class="h-full flex flex-col bg-[var(--gm-sidebar)] overflow-hidden">
        <div class="px-3 py-2.5 border-b border-[var(--gm-border)] bg-[var(--gm-surface)] flex items-center justify-between">
          <span class="text-[12.5px] font-semibold">贮藏区 (Stash · {{ branchStore.stashes.length }})</span>
          <button
            class="gm-btn h-7 px-2.5 text-[11.5px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]"
            @click="saveStashPrompt"
          >
            新建贮藏
          </button>
        </div>

        <div v-if="branchStore.stashes.length === 0" class="flex-1 flex flex-col items-center justify-center text-[12px] text-[var(--gm-text-muted)]">
          <Archive :size="28" class="mb-2" />
          <span>暂无 Stash 贮藏记录</span>
        </div>

        <div v-else class="flex-1 overflow-y-auto divide-y divide-[var(--gm-border)]/60">
          <div
            v-for="s in branchStore.stashes"
            :key="s.index"
            class="p-3 cursor-pointer hover:bg-[var(--gm-surface-hover)] space-y-2"
            :class="activeIndex === s.index ? 'bg-[var(--gm-accent-soft)]' : ''"
            @click="selectStash(s.index)"
          >
            <div class="flex items-center justify-between gap-2">
              <span class="font-mono text-[11px] text-[var(--gm-accent)]">stash@{{ `{${s.index}\}` }}</span>
              <span class="text-[11px] text-[var(--gm-text-muted)]">{{ formatRelativeTime(s.timestamp) }}</span>
            </div>
            <div class="text-[12.5px] font-medium text-[var(--gm-text)] line-clamp-2">
              {{ s.message }}
            </div>
            <div class="flex items-center gap-1.5 pt-0.5">
              <button class="stash-op-btn" @click.stop="apply(s.index)">应用 (Apply)</button>
              <button class="stash-op-btn" @click.stop="pop(s.index)">弹出 (Pop)</button>
              <button class="stash-op-btn text-[var(--gm-danger)]" @click.stop="drop(s.index)">删除</button>
            </div>
          </div>
        </div>
      </div>
    </template>

    <template #second>
      <DiffViewer
        :repo-path="appStore.activeRepoPath"
        :diff="stashDiff"
        v-model:mode="workspaceStore.diffMode"
      />
    </template>
  </SplitPane>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { Archive } from 'lucide-vue-next'
import SplitPane from '@/components/common/SplitPane.vue'
import DiffViewer from '@/components/workspace/DiffViewer.vue'
import { gitApi, extractErrorMessage } from '@/api/tauri'
import { useAppStore } from '@/stores/useAppStore'
import { useBranchStore } from '@/stores/useBranchStore'
import { useWorkspaceStore } from '@/stores/useWorkspaceStore'
import { formatRelativeTime } from '@/utils/format'
import type { DiffPayload } from '@/types/git'

const emit = defineEmits<{
  (e: 'refresh-all'): void
}>()

const appStore = useAppStore()
const branchStore = useBranchStore()
const workspaceStore = useWorkspaceStore()
const activeIndex = ref<number | null>(null)
const stashDiff = ref<DiffPayload | null>(null)

async function selectStash(idx: number) {
  if (!appStore.activeRepoPath) return
  activeIndex.value = idx
  try {
    stashDiff.value = await gitApi.getStashDiff(appStore.activeRepoPath, idx)
  } catch {
    stashDiff.value = null
  }
}

async function saveStashPrompt() {
  if (!appStore.activeRepoPath) return
  const msg = window.prompt('请输入 Stash 备注（可选）：')
  if (msg === null) return
  try {
    await gitApi.saveStash(appStore.activeRepoPath, msg.trim() || null, true)
    appStore.pushToast('success', '已保存贮藏')
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('error', '保存贮藏失败', extractErrorMessage(e))
  }
}

async function apply(idx: number) {
  if (!appStore.activeRepoPath) return
  try {
    await gitApi.applyStash(appStore.activeRepoPath, idx)
    appStore.pushToast('success', '已应用 Stash')
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('error', '应用失败', extractErrorMessage(e))
  }
}

async function pop(idx: number) {
  if (!appStore.activeRepoPath) return
  try {
    await gitApi.popStash(appStore.activeRepoPath, idx)
    appStore.pushToast('success', '已弹出 Stash')
    stashDiff.value = null
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('error', '弹出失败', extractErrorMessage(e))
  }
}

async function drop(idx: number) {
  if (!appStore.activeRepoPath) return
  if (!window.confirm(`确定删除 stash@{${idx}} 吗？`)) return
  try {
    await gitApi.dropStash(appStore.activeRepoPath, idx)
    appStore.pushToast('info', '已删除 Stash')
    stashDiff.value = null
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('error', '删除失败', extractErrorMessage(e))
  }
}

onMounted(() => {
  if (branchStore.stashes.length > 0) {
    void selectStash(branchStore.stashes[0].index)
  }
})
</script>

<style scoped>
.stash-op-btn {
  padding: 2px 8px;
  border-radius: 4px;
  font-size: 11px;
  border: 1px solid var(--gm-border);
  background: var(--gm-surface);
  cursor: pointer;
}
.stash-op-btn:hover {
  border-color: var(--gm-accent);
}
</style>

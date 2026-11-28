<template>
  <div
    class="h-[46px] shrink-0 flex items-center justify-between px-3 border-b border-[var(--gm-border)] bg-[var(--gm-surface)] select-none gap-2 overflow-x-auto"
  >
    <!-- 左侧主 Git 操作组 -->
    <div class="flex items-center gap-1.5">
      <button
        class="gm-btn h-[30px] px-3 text-[12px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)] hover:bg-[var(--gm-accent-hover)]"
        @click="appStore.activeView = 'workspace'"
      >
        <CheckSquare :size="14" />
        <span>提交</span>
        <span
          v-if="workspaceStore.status.totalChanged > 0"
          class="font-mono text-[10.5px] px-1.5 rounded-full bg-black/20"
        >
          {{ workspaceStore.status.totalChanged }}
        </span>
      </button>

      <div class="h-5 w-px bg-[var(--gm-border)] mx-0.5" />

      <button class="toolbar-btn" :disabled="busy" @click="doFetch">
        <RefreshCw :size="14" :class="busy ? 'animate-spin' : ''" />
        <span>抓取</span>
      </button>

      <button class="toolbar-btn" :disabled="busy" @click="openPullPopover = true">
        <ArrowDownToLine :size="14" />
        <span>拉取</span>
        <span
          v-if="(appStore.activeSummary?.behind ?? 0) > 0"
          class="font-mono text-[11.5px] font-semibold px-1.5 py-0.5 rounded-md border border-[var(--gm-warning)]/45 bg-[var(--gm-warning-soft)] text-[var(--gm-warning)] leading-none"
        >
          ↓{{ appStore.activeSummary?.behind }}
        </span>
      </button>

      <button class="toolbar-btn" :disabled="busy" @click="openPushPopover = true">
        <ArrowUpFromLine :size="14" />
        <span>推送</span>
        <span
          v-if="(appStore.activeSummary?.ahead ?? 0) > 0"
          class="font-mono text-[11.5px] font-semibold px-1.5 py-0.5 rounded-md border border-[var(--gm-info)]/45 bg-[var(--gm-info-soft)] text-[var(--gm-info)] leading-none"
        >
          ↑{{ appStore.activeSummary?.ahead }}
        </span>
      </button>

      <div class="h-5 w-px bg-[var(--gm-border)] mx-0.5" />

      <button class="toolbar-btn" @click="showCreateBranch = true">
        <GitBranchPlus :size="14" />
        <span>新建分支</span>
      </button>

      <button class="toolbar-btn" @click="showMergeDialog = true">
        <GitMerge :size="14" />
        <span>合并</span>
      </button>

      <button class="toolbar-btn" @click="appStore.showRebaseModal = true">
        <Layers :size="14" />
        <span>交互变基</span>
      </button>

      <button class="toolbar-btn" @click="showStashDialog = true">
        <Archive :size="14" />
        <span>贮藏</span>
      </button>

      <button class="toolbar-btn" @click="appStore.showBranchCompareModal = true">
        <GitCompare :size="14" />
        <span>分支对比</span>
      </button>
    </div>

    <!-- 右侧工具按钮 -->
    <div class="flex items-center gap-1.5 shrink-0">
      <button class="toolbar-btn" @click="emit('refresh-all')">
        <RotateCw :size="13" />
        <span>刷新</span>
      </button>

      <button class="toolbar-btn" @click="openTerminal">
        <Terminal :size="13" />
        <span>终端</span>
      </button>

      <button class="toolbar-btn" @click="openExplorer">
        <FolderOpen :size="13" />
        <span>目录</span>
      </button>
    </div>

    <!-- 拉取弹窗 -->
    <div
      v-if="openPullPopover"
      class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 backdrop-blur-[2px]"
      @click.self="openPullPopover = false"
    >
      <div class="w-[400px] rounded-xl border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] p-5 shadow-[var(--gm-shadow)]">
        <h3 class="text-[14px] font-semibold text-[var(--gm-text)] mb-3">拉取远程更新 (Pull)</h3>
        <div class="space-y-3">
          <div>
            <label class="block text-[11.5px] text-[var(--gm-text-secondary)] mb-1">远程仓库</label>
            <select v-model="selectedRemote" class="gm-input w-full h-8 px-2.5 text-[12.5px]">
              <option v-for="r in branchStore.remotes" :key="r.name" :value="r.name">{{ r.name }}</option>
            </select>
          </div>
          <div>
            <label class="block text-[11.5px] text-[var(--gm-text-secondary)] mb-1">远程分支（留空则使用当前跟踪分支）</label>
            <input v-model="targetBranch" class="gm-input w-full h-8 px-2.5 text-[12.5px]" placeholder="例如 main" />
          </div>
          <label class="flex items-center gap-2 text-[12px] text-[var(--gm-text)] cursor-pointer">
            <input v-model="pullRebase" type="checkbox" class="accent-[var(--gm-accent)]" />
            <span>使用 Rebase 方式拉取（--rebase）</span>
          </label>
        </div>
        <div class="flex justify-end gap-2 mt-5">
          <button class="gm-btn h-8 px-3 text-[12px] border border-[var(--gm-border)] text-[var(--gm-text-secondary)]" @click="openPullPopover = false">取消</button>
          <button class="gm-btn h-8 px-4 text-[12px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]" @click="doPull">立即拉取</button>
        </div>
      </div>
    </div>

    <!-- 推送弹窗 -->
    <div
      v-if="openPushPopover"
      class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 backdrop-blur-[2px]"
      @click.self="openPushPopover = false"
    >
      <div class="w-[420px] rounded-xl border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] p-5 shadow-[var(--gm-shadow)]">
        <h3 class="text-[14px] font-semibold text-[var(--gm-text)] mb-3">推送提交到远端 (Push)</h3>
        <div class="space-y-3">
          <div>
            <label class="block text-[11.5px] text-[var(--gm-text-secondary)] mb-1">远程仓库</label>
            <select v-model="selectedRemote" class="gm-input w-full h-8 px-2.5 text-[12.5px]">
              <option v-for="r in branchStore.remotes" :key="r.name" :value="r.name">{{ r.name }}</option>
            </select>
          </div>
          <div>
            <label class="block text-[11.5px] text-[var(--gm-text-secondary)] mb-1">分支</label>
            <input v-model="pushBranchName" class="gm-input w-full h-8 px-2.5 text-[12.5px]" />
          </div>
          <label class="flex items-center gap-2 text-[12px] text-[var(--gm-text)] cursor-pointer">
            <input v-model="forceWithLease" type="checkbox" class="accent-[var(--gm-accent)]" />
            <span>安全强制推送（--force-with-lease）</span>
          </label>
          <label class="flex items-center gap-2 text-[12px] text-[var(--gm-text)] cursor-pointer">
            <input v-model="pushTags" type="checkbox" class="accent-[var(--gm-accent)]" />
            <span>同时推送所有本地标签（--tags）</span>
          </label>
          <label class="flex items-center gap-2 text-[12px] text-[var(--gm-text)] cursor-pointer">
            <input v-model="setUpstream" type="checkbox" class="accent-[var(--gm-accent)]" />
            <span>关联上游跟踪分支（-u）</span>
          </label>
        </div>
        <div class="flex justify-end gap-2 mt-5">
          <button class="gm-btn h-8 px-3 text-[12px] border border-[var(--gm-border)] text-[var(--gm-text-secondary)]" @click="openPushPopover = false">取消</button>
          <button class="gm-btn h-8 px-4 text-[12px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]" @click="doPush">执行推送</button>
        </div>
      </div>
    </div>

    <!-- 新建分支弹窗 -->
    <div
      v-if="showCreateBranch"
      class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 backdrop-blur-[2px]"
      @click.self="showCreateBranch = false"
    >
      <div class="w-[380px] rounded-xl border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] p-5 shadow-[var(--gm-shadow)]">
        <h3 class="text-[14px] font-semibold text-[var(--gm-text)] mb-3">创建新分支</h3>
        <div class="space-y-3">
          <div>
            <label class="block text-[11.5px] text-[var(--gm-text-secondary)] mb-1">分支名称</label>
            <input v-model="newBranchName" class="gm-input w-full h-8 px-2.5 text-[12.5px]" placeholder="例如 feat/batch-cherry-pick" @keydown.enter="doCreateBranch" />
          </div>
          <div>
            <label class="block text-[11.5px] text-[var(--gm-text-secondary)] mb-1">起点引用（默认 HEAD）</label>
            <input v-model="newBranchStart" class="gm-input w-full h-8 px-2.5 text-[12.5px]" placeholder="HEAD 或分支/SHA" />
          </div>
          <label class="flex items-center gap-2 text-[12px] text-[var(--gm-text)] cursor-pointer">
            <input v-model="newBranchCheckout" type="checkbox" class="accent-[var(--gm-accent)]" />
            <span>创建后立即切换到该分支</span>
          </label>
        </div>
        <div class="flex justify-end gap-2 mt-5">
          <button class="gm-btn h-8 px-3 text-[12px] border border-[var(--gm-border)] text-[var(--gm-text-secondary)]" @click="showCreateBranch = false">取消</button>
          <button class="gm-btn h-8 px-4 text-[12px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]" @click="doCreateBranch">创建</button>
        </div>
      </div>
    </div>

    <!-- 合并分支弹窗 -->
    <div
      v-if="showMergeDialog"
      class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 backdrop-blur-[2px]"
      @click.self="showMergeDialog = false"
    >
      <div class="w-[400px] rounded-xl border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] p-5 shadow-[var(--gm-shadow)]">
        <h3 class="text-[14px] font-semibold text-[var(--gm-text)] mb-3">合并分支到当前分支</h3>
        <div class="space-y-3">
          <div>
            <label class="block text-[11.5px] text-[var(--gm-text-secondary)] mb-1">来源分支</label>
            <select v-model="mergeSource" class="gm-input w-full h-8 px-2.5 text-[12.5px]">
              <option v-for="b in branchStore.branches.filter(x => !x.isHead)" :key="b.fullName" :value="b.name">
                {{ b.name }}
              </option>
            </select>
          </div>
          <div>
            <label class="block text-[11.5px] text-[var(--gm-text-secondary)] mb-1">合并策略</label>
            <select v-model="mergeMode" class="gm-input w-full h-8 px-2.5 text-[12.5px]">
              <option value="normal">默认合并（允许 Fast-forward）</option>
              <option value="no-ff">保留合并节点（--no-ff）</option>
              <option value="squash">压缩提交（--squash）</option>
            </select>
          </div>
        </div>
        <div class="flex justify-end gap-2 mt-5">
          <button class="gm-btn h-8 px-3 text-[12px] border border-[var(--gm-border)] text-[var(--gm-text-secondary)]" @click="showMergeDialog = false">取消</button>
          <button class="gm-btn h-8 px-4 text-[12px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]" @click="doMerge">执行合并</button>
        </div>
      </div>
    </div>

    <!-- Stash 快速保存弹窗 -->
    <div
      v-if="showStashDialog"
      class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 backdrop-blur-[2px]"
      @click.self="showStashDialog = false"
    >
      <div class="w-[380px] rounded-xl border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] p-5 shadow-[var(--gm-shadow)]">
        <h3 class="text-[14px] font-semibold text-[var(--gm-text)] mb-3">贮藏当前变更 (Stash)</h3>
        <div class="space-y-3">
          <div>
            <label class="block text-[11.5px] text-[var(--gm-text-secondary)] mb-1">贮藏备注</label>
            <input v-model="stashMessage" class="gm-input w-full h-8 px-2.5 text-[12.5px]" placeholder="可选：描述临时保存的改动" />
          </div>
          <label class="flex items-center gap-2 text-[12px] text-[var(--gm-text)] cursor-pointer">
            <input v-model="stashIncludeUntracked" type="checkbox" class="accent-[var(--gm-accent)]" />
            <span>包含未追踪的新增文件（-u）</span>
          </label>
        </div>
        <div class="flex justify-end gap-2 mt-5">
          <button class="gm-btn h-8 px-3 text-[12px] border border-[var(--gm-border)] text-[var(--gm-text-secondary)]" @click="showStashDialog = false">取消</button>
          <button class="gm-btn h-8 px-4 text-[12px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]" @click="doSaveStash">保存贮藏</button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, watch } from 'vue'
import {
  Archive,
  ArrowDownToLine,
  ArrowUpFromLine,
  CheckSquare,
  FolderOpen,
  GitBranchPlus,
  GitCompare,
  GitMerge,
  Layers,
  RefreshCw,
  RotateCw,
  Terminal,
} from 'lucide-vue-next'
import { gitApi, extractErrorMessage } from '@/api/tauri'
import { useAppStore } from '@/stores/useAppStore'
import { useBranchStore } from '@/stores/useBranchStore'
import { useWorkspaceStore } from '@/stores/useWorkspaceStore'

const emit = defineEmits<{
  (e: 'refresh-all'): void
}>()

const appStore = useAppStore()
const workspaceStore = useWorkspaceStore()
const branchStore = useBranchStore()

const busy = ref(false)
const openPullPopover = ref(false)
const openPushPopover = ref(false)
const showCreateBranch = ref(false)
const showMergeDialog = ref(false)
const showStashDialog = ref(false)

const selectedRemote = ref('origin')
const targetBranch = ref('')
const pullRebase = ref(false)

const pushBranchName = ref('')
const forceWithLease = ref(false)
const pushTags = ref(false)
const setUpstream = ref(false)

const newBranchName = ref('')
const newBranchStart = ref('HEAD')
const newBranchCheckout = ref(true)

const mergeSource = ref('')
const mergeMode = ref<'normal' | 'no-ff' | 'squash'>('normal')

const stashMessage = ref('')
const stashIncludeUntracked = ref(true)

watch(
  () => appStore.activeSummary,
  (s) => {
    if (s && !s.isDetached) {
      pushBranchName.value = s.headBranch
    }
    if (branchStore.remotes.length > 0) {
      selectedRemote.value = branchStore.remotes[0].name
    }
  },
  { immediate: true },
)

async function doFetch() {
  if (!appStore.activeRepoPath) return
  busy.value = true
  try {
    await gitApi.fetchRemote(appStore.activeRepoPath, null, true)
    appStore.pushToast('success', '抓取远端完成')
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('error', '抓取远端失败', extractErrorMessage(e))
  } finally {
    busy.value = false
  }
}

async function doPull() {
  if (!appStore.activeRepoPath) return
  openPullPopover.value = false
  busy.value = true
  try {
    await gitApi.pullRemote(
      appStore.activeRepoPath,
      selectedRemote.value,
      targetBranch.value,
      pullRebase.value,
    )
    appStore.pushToast('success', '拉取更新完成')
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('error', '拉取失败', extractErrorMessage(e))
    emit('refresh-all')
  } finally {
    busy.value = false
  }
}

async function doPush() {
  if (!appStore.activeRepoPath) return
  openPushPopover.value = false
  busy.value = true
  try {
    await gitApi.pushRemote(
      appStore.activeRepoPath,
      selectedRemote.value,
      pushBranchName.value,
      forceWithLease.value,
      pushTags.value,
      setUpstream.value,
    )
    appStore.pushToast('success', '推送成功')
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('error', '推送失败', extractErrorMessage(e))
  } finally {
    busy.value = false
  }
}

async function doCreateBranch() {
  if (!appStore.activeRepoPath || !newBranchName.value.trim()) return
  try {
    await gitApi.createBranch(
      appStore.activeRepoPath,
      newBranchName.value.trim(),
      newBranchStart.value.trim() || 'HEAD',
      newBranchCheckout.value,
    )
    appStore.pushToast('success', '分支创建成功', newBranchName.value.trim())
    const didCheckout = newBranchCheckout.value
    newBranchName.value = ''
    showCreateBranch.value = false
    if (didCheckout) {
      appStore.activeView = 'history'
    }
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('error', '创建分支失败', extractErrorMessage(e))
  }
}

async function doMerge() {
  if (!appStore.activeRepoPath || !mergeSource.value) return
  showMergeDialog.value = false
  try {
    await gitApi.mergeBranch(appStore.activeRepoPath, mergeSource.value, mergeMode.value)
    appStore.pushToast('success', '合并完成', mergeSource.value)
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('warning', '合并未自动完成，请检查冲突', extractErrorMessage(e))
    emit('refresh-all')
  }
}

async function doSaveStash() {
  if (!appStore.activeRepoPath) return
  showStashDialog.value = false
  try {
    await gitApi.saveStash(
      appStore.activeRepoPath,
      stashMessage.value.trim() || null,
      stashIncludeUntracked.value,
    )
    stashMessage.value = ''
    appStore.pushToast('success', '已保存至 Stash 贮藏区')
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('error', '保存贮藏失败', extractErrorMessage(e))
  }
}

async function openTerminal() {
  if (!appStore.activeRepoPath) return
  try {
    await gitApi.openInTerminal(
      appStore.activeRepoPath,
      appStore.settings.terminalApp || undefined,
    )
  } catch (e) {
    appStore.pushToast('error', '无法打开终端', extractErrorMessage(e))
  }
}

async function openExplorer() {
  if (!appStore.activeRepoPath) return
  try {
    await gitApi.openInExplorer(appStore.activeRepoPath)
  } catch (e) {
    appStore.pushToast('error', '无法打开资源管理器', extractErrorMessage(e))
  }
}
</script>

<style scoped>
.toolbar-btn {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  height: 30px;
  padding: 0 10px;
  border-radius: 6px;
  font-size: 12px;
  font-weight: 500;
  color: var(--gm-text);
  background: transparent;
  border: 1px solid transparent;
  transition: transform 0.12s cubic-bezier(0.16, 1, 0.3, 1), background-color 0.14s ease, border-color 0.14s ease;
  cursor: pointer;
}
.toolbar-btn:hover:not(:disabled) {
  background: var(--gm-surface-hover);
  border-color: var(--gm-border);
}
.toolbar-btn:active:not(:disabled) {
  transform: scale(0.97);
}
.toolbar-btn:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}
</style>

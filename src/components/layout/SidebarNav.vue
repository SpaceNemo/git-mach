<template>
  <aside class="h-full flex flex-col bg-[var(--gm-sidebar)] select-none overflow-hidden">
    <!-- 主导航分组 -->
    <div class="p-2 space-y-0.5 border-b border-[var(--gm-border)]">
      <div class="px-2 py-1 text-[10.5px] font-semibold uppercase tracking-wider text-[var(--gm-text-muted)]">
        工作视图
      </div>
      <button
        v-for="nav in navItems"
        :key="nav.id"
        class="w-full flex items-center justify-between px-2.5 py-1.5 rounded-md text-[12.5px] transition-colors cursor-pointer"
        :class="
          appStore.activeView === nav.id
            ? 'bg-[var(--gm-accent-soft)] text-[var(--gm-accent)] font-medium'
            : 'text-[var(--gm-text-secondary)] hover:bg-[var(--gm-menu-hover)] hover:text-[var(--gm-text)]'
        "
        @click="appStore.activeView = nav.id"
      >
        <span class="flex items-center gap-2">
          <component :is="nav.icon" :size="14" />
          <span>{{ nav.label }}</span>
        </span>
        <span
          v-if="nav.badge > 0"
          class="font-mono text-[11.5px] font-semibold px-2 py-0.5 rounded-full bg-[var(--gm-accent-soft)] border border-[var(--gm-accent)]/35 text-[var(--gm-accent)]"
        >
          {{ nav.badge }}
        </span>
      </button>
    </div>

    <!-- 分支搜索框 -->
    <div class="px-2 pt-2 pb-1 shrink-0">
      <div class="relative flex items-center">
        <Search :size="12" class="absolute left-2 text-[var(--gm-text-muted)] pointer-events-none" />
        <input
          v-model="branchSearch"
          type="text"
          placeholder="搜索本地 / 远程分支..."
          class="gm-input w-full !py-1 !pl-6 !pr-6 text-[11px]"
        />
        <button
          v-if="branchSearch"
          type="button"
          title="清空搜索"
          class="absolute right-1.5 p-0.5 rounded text-[var(--gm-text-muted)] hover:text-[var(--gm-text)] hover:bg-[var(--gm-menu-hover)]"
          @click="branchSearch = ''"
        >
          <X :size="11" />
        </button>
      </div>
    </div>

    <!-- 分支、远端、标签树 -->
    <div class="flex-1 overflow-y-auto p-2 space-y-3">
      <!-- 本地分支 -->
      <div>
        <button
          class="w-full flex items-center justify-between px-2 py-1 text-[11px] font-semibold uppercase tracking-wider text-[var(--gm-text-muted)] hover:text-[var(--gm-text)]"
          @click="openSections.local = !openSections.local"
        >
          <span class="flex items-center gap-1">
            <ChevronDown v-if="isBranchSearching || openSections.local" :size="12" />
            <ChevronRight v-else :size="12" />
            本地分支 ({{
              isBranchSearching
                ? `${filteredLocalBranches.length}/${branchStore.localBranches.length}`
                : branchStore.localBranches.length
            }})
          </span>
        </button>
        <div v-if="isBranchSearching || openSections.local" class="mt-0.5 space-y-0.5">
          <div
            v-if="isBranchSearching && filteredLocalBranches.length === 0"
            class="px-2 py-1 text-[11px] text-[var(--gm-text-muted)]"
          >
            无匹配分支
          </div>
          <div
            v-for="b in filteredLocalBranches"
            :key="b.fullName"
            class="group relative flex items-center justify-between px-2 py-1.5 rounded-md text-[12px] cursor-pointer border transition-colors"
            :class="branchRowClass(b)"
            :title="`单击定位到 ${b.name} 最新提交，双击切换分支`"
            @click="focusBranch(b)"
            @dblclick.stop="checkout(b)"
            @contextmenu.prevent="openBranchContextMenu($event, b)"
          >
            <div class="flex items-center gap-1.5 min-w-0">
              <Check v-if="b.isHead" :size="12" class="text-[var(--gm-accent)] shrink-0" />
              <GitBranch v-else :size="12" class="text-[var(--gm-text-muted)] shrink-0" />
              <span class="truncate">{{ b.name }}</span>
              <span
                v-if="b.isHead"
                class="text-[10px] px-1 py-0.2 rounded bg-[var(--gm-accent-soft)] text-[var(--gm-accent)] font-medium shrink-0"
              >
                当前
              </span>
            </div>
            <div class="flex items-center gap-1 font-mono text-[11.5px] font-semibold shrink-0">
              <span
                v-if="b.ahead > 0"
                class="px-1.5 py-0.5 rounded-md border border-[var(--gm-info)]/45 bg-[var(--gm-info-soft)] text-[var(--gm-info)] leading-none"
                :title="`领先上游分支 ${b.ahead} 个提交`"
              >
                ↑{{ b.ahead }}
              </span>
              <span
                v-if="b.behind > 0"
                class="px-1.5 py-0.5 rounded-md border border-[var(--gm-warning)]/45 bg-[var(--gm-warning-soft)] text-[var(--gm-warning)] leading-none"
                :title="`落后上游分支 ${b.behind} 个提交`"
              >
                ↓{{ b.behind }}
              </span>
            </div>
          </div>
        </div>
      </div>

      <!-- 远程分支 -->
      <div>
        <button
          class="w-full flex items-center justify-between px-2 py-1 text-[11px] font-semibold uppercase tracking-wider text-[var(--gm-text-muted)] hover:text-[var(--gm-text)]"
          @click="openSections.remote = !openSections.remote"
        >
          <span class="flex items-center gap-1">
            <ChevronDown v-if="isBranchSearching || openSections.remote" :size="12" />
            <ChevronRight v-else :size="12" />
            远程分支 ({{
              isBranchSearching
                ? `${filteredRemoteBranches.length}/${branchStore.remoteBranches.length}`
                : branchStore.remoteBranches.length
            }})
          </span>
        </button>
        <div v-if="isBranchSearching || openSections.remote" class="mt-0.5 space-y-0.5">
          <div
            v-if="isBranchSearching && filteredRemoteBranches.length === 0"
            class="px-2 py-1 text-[11px] text-[var(--gm-text-muted)]"
          >
            无匹配分支
          </div>
          <div
            v-for="b in filteredRemoteBranches"
            :key="b.fullName"
            class="flex items-center gap-1.5 px-2 py-1.5 rounded-md text-[12px] border cursor-pointer transition-colors"
            :class="branchRowClass(b)"
            :title="`单击定位到 ${b.name} 最新提交，双击检出到本地分支`"
            @click="focusBranch(b)"
            @dblclick.stop="checkout(b)"
            @contextmenu.prevent="openBranchContextMenu($event, b)"
          >
            <Cloud :size="12" class="text-[var(--gm-text-muted)] shrink-0" />
            <span class="truncate">{{ b.name }}</span>
          </div>
        </div>
      </div>

      <!-- 标签 -->
      <div>
        <div class="flex items-center justify-between px-2 py-1">
          <button
            class="flex items-center gap-1 text-[11px] font-semibold uppercase tracking-wider text-[var(--gm-text-muted)] hover:text-[var(--gm-text)]"
            @click="openSections.tags = !openSections.tags"
          >
            <ChevronDown v-if="openSections.tags" :size="12" />
            <ChevronRight v-else :size="12" />
            标签 ({{ branchStore.tags.length }})
          </button>
          <button
            class="text-[var(--gm-text-muted)] hover:text-[var(--gm-accent)]"
            title="新建标签"
            @click="showCreateTagModal = true"
          >
            <Plus :size="12" />
          </button>
        </div>
        <div v-if="openSections.tags" class="mt-0.5 space-y-0.5">
          <div
            v-for="t in branchStore.tags"
            :key="t.name"
            class="group flex items-center justify-between px-2 py-1 rounded-md text-[12px] text-[var(--gm-text-secondary)] hover:bg-[var(--gm-menu-hover)] cursor-pointer"
            @click="locateSha(t.targetSha)"
          >
            <span class="flex items-center gap-1.5 truncate">
              <Tag :size="12" class="text-[var(--gm-warning)] shrink-0" />
              <span class="truncate">{{ t.name }}</span>
            </span>
            <button
              class="opacity-0 group-hover:opacity-100 text-[var(--gm-text-muted)] hover:text-[var(--gm-danger)]"
              title="删除标签"
              @click.stop="deleteTag(t.name)"
            >
              <Trash2 :size="11" />
            </button>
          </div>
        </div>
      </div>

      <!-- 远程仓库管理 -->
      <div>
        <div class="flex items-center justify-between px-2 py-1">
          <button
            class="flex items-center gap-1 text-[11px] font-semibold uppercase tracking-wider text-[var(--gm-text-muted)] hover:text-[var(--gm-text)]"
            @click="openSections.remotes = !openSections.remotes"
          >
            <ChevronDown v-if="openSections.remotes" :size="12" />
            <ChevronRight v-else :size="12" />
            远端地址 ({{ branchStore.remotes.length }})
          </button>
          <button
            class="text-[var(--gm-text-muted)] hover:text-[var(--gm-accent)]"
            title="添加远程仓库"
            @click="showAddRemoteModal = true"
          >
            <Plus :size="12" />
          </button>
        </div>
        <div v-if="openSections.remotes" class="mt-0.5 space-y-1">
          <div
            v-if="branchStore.remotes.length === 0"
            class="px-2 py-1.5 text-[11px] text-[var(--gm-text-muted)]"
          >
            暂无远端地址，点击右上角 + 添加
          </div>
          <div
            v-for="r in branchStore.remotes"
            :key="r.name"
            class="group px-2 py-1.5 rounded-md text-[11.5px] text-[var(--gm-text-secondary)] hover:bg-[var(--gm-menu-hover)] transition-colors"
            :title="r.fetchUrl"
          >
            <div class="flex items-center justify-between gap-1">
              <span class="font-medium text-[var(--gm-text)] truncate">{{ r.name }}</span>
              <div class="flex items-center gap-1 opacity-70 group-hover:opacity-100 shrink-0">
                <button
                  class="p-0.5 rounded hover:bg-[var(--gm-bg)] hover:text-[var(--gm-accent)] cursor-pointer"
                  title="修改远端地址"
                  @click.stop="openEditRemote(r)"
                >
                  <Pencil :size="11" />
                </button>
                <button
                  class="p-0.5 rounded hover:bg-[var(--gm-bg)] hover:text-[var(--gm-danger)] cursor-pointer"
                  title="删除远端"
                  @click.stop="deleteRemote(r.name)"
                >
                  <Trash2 :size="11" />
                </button>
              </div>
            </div>
            <div class="truncate text-[10.5px] font-mono text-[var(--gm-text-muted)]">{{ r.fetchUrl }}</div>
          </div>
        </div>
      </div>
    </div>

    <!-- 分支右键菜单 -->
    <Teleport to="body">
      <div
        v-if="ctxMenu.visible && ctxMenu.branch"
        class="fixed z-50 w-[186px] rounded-lg border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] p-1 shadow-[var(--gm-shadow)] text-[12px]"
        :style="{ left: `${ctxMenu.x}px`, top: `${ctxMenu.y}px` }"
        @click.stop
      >
        <button class="ctx-item" @click="focusBranch(ctxMenu.branch); ctxMenu.visible = false">
          在图谱中定位最新提交
        </button>
        <button class="ctx-item" @click="checkout(ctxMenu.branch); ctxMenu.visible = false">
          检出分支 (Checkout)
        </button>
        <button
          v-if="!ctxMenu.branch.isHead"
          class="ctx-item"
          @click="mergeFromCtx(ctxMenu.branch); ctxMenu.visible = false"
        >
          合并到当前分支
        </button>
        <button
          v-if="!ctxMenu.branch.isHead"
          class="ctx-item"
          @click="rebaseFromCtx(ctxMenu.branch); ctxMenu.visible = false"
        >
          变基到此分支 (Rebase)
        </button>
        <button
          v-if="!ctxMenu.branch.isRemote"
          class="ctx-item"
          @click="renameBranchPrompt(ctxMenu.branch); ctxMenu.visible = false"
        >
          重命名分支
        </button>
        <button
          v-if="!ctxMenu.branch.isHead"
          class="ctx-item text-[var(--gm-danger)]"
          @click="deleteBranchPrompt(ctxMenu.branch); ctxMenu.visible = false"
        >
          删除分支
        </button>
      </div>
    </Teleport>

    <!-- 新建标签弹窗 -->
    <div
      v-if="showCreateTagModal"
      class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 backdrop-blur-[2px]"
      @click.self="showCreateTagModal = false"
    >
      <div class="w-[360px] rounded-xl border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] p-5 shadow-[var(--gm-shadow)]">
        <h3 class="text-[14px] font-semibold mb-3">创建新标签</h3>
        <div class="space-y-3">
          <div>
            <label class="block text-[11.5px] text-[var(--gm-text-secondary)] mb-1">标签名称</label>
            <input v-model="newTagName" class="gm-input w-full h-8 px-2.5 text-[12.5px]" placeholder="例如 v1.0.0" />
          </div>
          <div>
            <label class="block text-[11.5px] text-[var(--gm-text-secondary)] mb-1">附注信息（可选）</label>
            <input v-model="newTagMsg" class="gm-input w-full h-8 px-2.5 text-[12.5px]" placeholder="发布说明" />
          </div>
        </div>
        <div class="flex justify-end gap-2 mt-4">
          <button class="gm-btn h-8 px-3 text-[12px] border border-[var(--gm-border)]" @click="showCreateTagModal = false">取消</button>
          <button class="gm-btn h-8 px-4 text-[12px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]" @click="createTag">创建</button>
        </div>
      </div>
    </div>

    <!-- 添加远程弹窗 -->
    <div
      v-if="showAddRemoteModal"
      class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 backdrop-blur-[2px]"
      @click.self="showAddRemoteModal = false"
    >
      <div class="w-[400px] rounded-xl border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] p-5 shadow-[var(--gm-shadow)]">
        <h3 class="text-[14px] font-semibold mb-3">添加远程仓库</h3>
        <div class="space-y-3">
          <div>
            <label class="block text-[11.5px] text-[var(--gm-text-secondary)] mb-1">远端名称</label>
            <input v-model="newRemoteName" class="gm-input w-full h-8 px-2.5 text-[12.5px]" placeholder="origin / upstream" />
          </div>
          <div>
            <label class="block text-[11.5px] text-[var(--gm-text-secondary)] mb-1">仓库 URL</label>
            <input v-model="newRemoteUrl" class="gm-input w-full h-8 px-2.5 text-[12.5px] font-mono" placeholder="https://github.com/..." />
          </div>
        </div>
        <div class="flex justify-end gap-2 mt-4">
          <button class="gm-btn h-8 px-3 text-[12px] border border-[var(--gm-border)]" @click="showAddRemoteModal = false">取消</button>
          <button class="gm-btn h-8 px-4 text-[12px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]" @click="addRemote">添加</button>
        </div>
      </div>
    </div>

    <!-- 修改远端弹窗（支持修改远端名称与 URL） -->
    <div
      v-if="editingRemote"
      class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 backdrop-blur-[2px]"
      @click.self="editingRemote = null"
    >
      <div class="w-[440px] rounded-xl border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] p-5 shadow-[var(--gm-shadow)]">
        <h3 class="text-[14px] font-semibold mb-3">修改远程仓库（{{ editingRemote.oldName }}）</h3>
        <div class="space-y-3">
          <div>
            <label class="block text-[11.5px] text-[var(--gm-text-secondary)] mb-1">远端名称</label>
            <input
              v-model="editingRemote.name"
              class="gm-input w-full h-8 px-2.5 text-[12.5px]"
              placeholder="例如 origin 或 upstream"
            />
          </div>
          <div>
            <label class="block text-[11.5px] text-[var(--gm-text-secondary)] mb-1">远程仓库 URL</label>
            <input
              v-model="editingRemote.url"
              class="gm-input w-full h-8 px-2.5 text-[12.5px] font-mono"
              placeholder="https://... 或 git@..."
              @keydown.enter="saveEditRemote"
            />
          </div>
        </div>
        <div class="flex justify-end gap-2 mt-4">
          <button class="gm-btn h-8 px-3 text-[12px] border border-[var(--gm-border)]" @click="editingRemote = null">取消</button>
          <button class="gm-btn h-8 px-4 text-[12px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]" @click="saveEditRemote">保存修改</button>
        </div>
      </div>
    </div>
  </aside>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue'
import {
  Archive,
  Box,
  Check,
  ChevronDown,
  ChevronRight,
  Cloud,
  FileDiff,
  GitBranch,
  History,
  Pencil,
  Plus,
  RotateCcw,
  Search,
  Tag,
  Trash2,
  X,
} from 'lucide-vue-next'
import { gitApi, extractErrorMessage } from '@/api/tauri'
import { useAppStore } from '@/stores/useAppStore'
import { useBranchStore } from '@/stores/useBranchStore'
import { useHistoryStore } from '@/stores/useHistoryStore'
import { useWorkspaceStore } from '@/stores/useWorkspaceStore'
import type { ActiveView, BranchInfo, RemoteInfo } from '@/types/git'

const emit = defineEmits<{
  (e: 'refresh-all'): void
}>()

const appStore = useAppStore()
const workspaceStore = useWorkspaceStore()
const branchStore = useBranchStore()
const historyStore = useHistoryStore()

const openSections = reactive({
  local: true,
  remote: true,
  tags: false,
  remotes: true,
})

const branchSearch = ref('')
const normalizedBranchSearch = computed(() => branchSearch.value.trim().toLowerCase())
const isBranchSearching = computed(() => normalizedBranchSearch.value.length > 0)

function filterBranches(list: BranchInfo[]): BranchInfo[] {
  const query = normalizedBranchSearch.value
  if (!query) return list
  return list.filter((b) => b.name.toLowerCase().includes(query))
}

const filteredLocalBranches = computed(() => filterBranches(branchStore.localBranches))
const filteredRemoteBranches = computed(() => filterBranches(branchStore.remoteBranches))

watch(
  () => appStore.activeRepoPath,
  () => {
    branchSearch.value = ''
  },
)

const navItems = computed<{ id: ActiveView; label: string; icon: unknown; badge: number }[]>(() => [
  { id: 'history', label: '提交历史与图谱', icon: History, badge: 0 },
  {
    id: 'workspace',
    label: '工作区与提交',
    icon: FileDiff,
    badge: workspaceStore.status.totalChanged,
  },
  { id: 'stash', label: '贮藏区 (Stash)', icon: Archive, badge: branchStore.stashes.length },
  { id: 'submodule-lfs', label: '子模块与 LFS', icon: Box, badge: branchStore.submodules.length },
  { id: 'reflog', label: '引用日志 (Reflog)', icon: RotateCcw, badge: 0 },
])

const ctxMenu = reactive<{
  visible: boolean
  x: number
  y: number
  branch: BranchInfo | null
}>({
  visible: false,
  x: 0,
  y: 0,
  branch: null,
})

const showCreateTagModal = ref(false)
const newTagName = ref('')
const newTagMsg = ref('')

const showAddRemoteModal = ref(false)
const newRemoteName = ref('')
const newRemoteUrl = ref('')

const editingRemote = ref<{ oldName: string; name: string; oldUrl: string; url: string } | null>(null)

function branchRowClass(b: BranchInfo) {
  const isFocused = branchStore.focusedBranchFullName === b.fullName
  if (isFocused) {
    return 'bg-[var(--gm-accent-soft)] border-[var(--gm-accent)]/60 text-[var(--gm-text)] font-medium'
  }
  if (b.isHead) {
    return 'bg-[var(--gm-surface)] border-[var(--gm-border)] text-[var(--gm-text)] font-medium hover:bg-[var(--gm-menu-hover)]'
  }
  return 'border-transparent text-[var(--gm-text-secondary)] hover:bg-[var(--gm-menu-hover)] hover:text-[var(--gm-text)]'
}

function focusBranch(b: BranchInfo) {
  branchStore.focusedBranchFullName = b.fullName
  if (!appStore.activeRepoPath) return
  appStore.activeView = 'history'
  if (b.targetSha) {
    void historyStore.locateCommit(appStore.activeRepoPath, b.targetSha)
  }
}

function locateSha(sha: string) {
  if (!appStore.activeRepoPath || !sha) return
  appStore.activeView = 'history'
  void historyStore.locateCommit(appStore.activeRepoPath, sha)
}

function openBranchContextMenu(ev: MouseEvent, b: BranchInfo) {
  ctxMenu.x = Math.min(ev.clientX, window.innerWidth - 200)
  ctxMenu.y = Math.min(ev.clientY, window.innerHeight - 220)
  ctxMenu.branch = b
  ctxMenu.visible = true
}

async function checkout(b: BranchInfo) {
  if (!appStore.activeRepoPath) return
  const repoPath = appStore.activeRepoPath
  try {
    await gitApi.checkoutBranch(repoPath, b.name, b.isRemote)
    appStore.pushToast('success', '已切换分支', b.name)
    branchStore.focusedBranchFullName = b.fullName
    appStore.activeView = 'history'
    await Promise.all([
      appStore.refreshActiveSummary(),
      workspaceStore.refreshStatus(repoPath),
      branchStore.refreshSidebarData(repoPath),
      historyStore.loadInitialHistory(repoPath),
    ])
    if (b.targetSha) {
      await historyStore.locateCommit(repoPath, b.targetSha)
    }
  } catch (e) {
    appStore.pushToast('error', '切换分支失败', extractErrorMessage(e))
  }
}

async function mergeFromCtx(b: BranchInfo) {
  if (!appStore.activeRepoPath) return
  try {
    await gitApi.mergeBranch(appStore.activeRepoPath, b.name, 'normal')
    appStore.pushToast('success', '合并完成', b.name)
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('warning', '合并存在冲突或提示', extractErrorMessage(e))
    emit('refresh-all')
  }
}

async function rebaseFromCtx(b: BranchInfo) {
  if (!appStore.activeRepoPath) return
  try {
    await gitApi.rebaseBranch(appStore.activeRepoPath, b.name)
    appStore.pushToast('success', '变基完成', b.name)
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('warning', '变基存在冲突或提示', extractErrorMessage(e))
    emit('refresh-all')
  }
}

async function renameBranchPrompt(b: BranchInfo) {
  if (!appStore.activeRepoPath) return
  const next = window.prompt(`重命名分支 ${b.name} 为：`, b.name)
  if (!next || next.trim() === b.name) return
  try {
    await gitApi.renameBranch(appStore.activeRepoPath, b.name, next.trim())
    appStore.pushToast('success', '分支重命名成功')
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('error', '重命名失败', extractErrorMessage(e))
  }
}

async function deleteBranchPrompt(b: BranchInfo) {
  if (!appStore.activeRepoPath) return
  if (!window.confirm(`确定要删除分支 "${b.name}" 吗？`)) return
  try {
    await gitApi.deleteBranch(appStore.activeRepoPath, b.name, true, b.isRemote)
    appStore.pushToast('success', '分支已删除', b.name)
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('error', '删除分支失败', extractErrorMessage(e))
  }
}

async function createTag() {
  if (!appStore.activeRepoPath || !newTagName.value.trim()) return
  try {
    await gitApi.createTag(
      appStore.activeRepoPath,
      newTagName.value.trim(),
      null,
      newTagMsg.value.trim() || null,
    )
    appStore.pushToast('success', '标签创建成功', newTagName.value.trim())
    newTagName.value = ''
    newTagMsg.value = ''
    showCreateTagModal.value = false
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('error', '创建标签失败', extractErrorMessage(e))
  }
}

async function deleteTag(name: string) {
  if (!appStore.activeRepoPath) return
  if (!window.confirm(`确定删除本地标签 ${name}？`)) return
  try {
    await gitApi.deleteTag(appStore.activeRepoPath, name, null)
    appStore.pushToast('success', '已删除标签', name)
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('error', '删除标签失败', extractErrorMessage(e))
  }
}

async function addRemote() {
  if (!appStore.activeRepoPath || !newRemoteName.value.trim() || !newRemoteUrl.value.trim()) return
  try {
    await gitApi.addRemote(
      appStore.activeRepoPath,
      newRemoteName.value.trim(),
      newRemoteUrl.value.trim(),
    )
    appStore.pushToast('success', '已添加远程仓库', newRemoteName.value.trim())
    newRemoteName.value = ''
    newRemoteUrl.value = ''
    showAddRemoteModal.value = false
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('error', '添加远程仓库失败', extractErrorMessage(e))
  }
}

function openEditRemote(r: RemoteInfo) {
  editingRemote.value = {
    oldName: r.name,
    name: r.name,
    oldUrl: r.fetchUrl,
    url: r.fetchUrl,
  }
}

async function saveEditRemote() {
  if (!appStore.activeRepoPath || !editingRemote.value) return
  const oldName = editingRemote.value.oldName
  const nextName = editingRemote.value.name.trim()
  const oldUrl = editingRemote.value.oldUrl
  const nextUrl = editingRemote.value.url.trim()
  if (!nextName || !nextUrl) return
  try {
    if (nextName !== oldName) {
      await gitApi.renameRemote(appStore.activeRepoPath, oldName, nextName)
    }
    if (nextUrl !== oldUrl) {
      await gitApi.setRemoteUrl(appStore.activeRepoPath, nextName, nextUrl)
    }
    appStore.pushToast('success', `已更新远程仓库 ${nextName}`)
    editingRemote.value = null
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('error', '修改远程仓库失败', extractErrorMessage(e))
  }
}

async function deleteRemote(name: string) {
  if (!appStore.activeRepoPath) return
  if (!window.confirm(`确定要移除远程仓库 "${name}" 吗？`)) return
  try {
    await gitApi.removeRemote(appStore.activeRepoPath, name)
    appStore.pushToast('info', '已删除远程仓库', name)
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('error', '删除远程仓库失败', extractErrorMessage(e))
  }
}

function hideCtx() {
  ctxMenu.visible = false
}

onMounted(() => window.addEventListener('click', hideCtx))
onBeforeUnmount(() => window.removeEventListener('click', hideCtx))
</script>

<style scoped>
.ctx-item {
  width: 100%;
  text-align: left;
  padding: 6px 10px;
  border-radius: 5px;
  color: var(--gm-text);
  cursor: pointer;
}
.ctx-item:hover {
  background: var(--gm-menu-hover);
  color: var(--gm-accent);
}
</style>

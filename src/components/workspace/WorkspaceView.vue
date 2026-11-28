<template>
  <div class="h-full w-full overflow-hidden">
  <SplitPane direction="horizontal" :initial-size="380" :min-size="280" :max-size="600">
    <!-- 左栏：冲突区 + 暂存区 + 未暂存/未追踪 + Changelist 分组 + 提交面板 -->
    <template #first>
      <div
        class="h-full flex flex-col bg-[var(--gm-sidebar)] overflow-hidden outline-none"
        tabindex="0"
        @keydown="onWorkspaceKeydown"
      >
        <!-- 顶部筛选与分组切换 -->
        <div class="p-2 border-b border-[var(--gm-border)] space-y-2 shrink-0">
          <div class="flex items-center gap-1.5">
            <div class="relative flex-1">
              <Search :size="13" class="absolute left-2.5 top-2 text-[var(--gm-text-muted)]" />
              <input
                v-model="workspaceStore.filterQuery"
                class="gm-input w-full h-7 pl-7 pr-2 text-[12px]"
                placeholder="过滤文件路径..."
              />
            </div>
            <button
              class="gm-btn h-7 px-2 text-[11.5px] border border-[var(--gm-border)]"
              :class="viewMode === 'changelist' ? 'bg-[var(--gm-accent-soft)] text-[var(--gm-accent)]' : 'text-[var(--gm-text-secondary)]'"
              title="切换标准视图 / 变更集分组视图"
              @click="viewMode = viewMode === 'standard' ? 'changelist' : 'standard'"
            >
              <FolderKanban :size="13" />
              <span>{{ viewMode === 'changelist' ? '分组' : '标准' }}</span>
            </button>
          </div>
        </div>

        <!-- 文件列表主区域 -->
        <div class="flex-1 min-h-0 flex flex-col overflow-hidden">
          <template v-if="viewMode === 'standard'">
            <!-- 冲突文件列表（存在冲突时展示，支持多选与右键解决） -->
            <div
              v-if="filteredConflicted.length > 0"
              class="max-h-[160px] shrink-0 flex flex-col border-b border-[var(--gm-danger)]/35 overflow-hidden"
            >
              <div class="h-7 px-2.5 flex items-center justify-between bg-[var(--gm-danger-soft)] border-b border-[var(--gm-danger)]/25 shrink-0">
                <span class="text-[11.5px] font-semibold text-[var(--gm-danger)]">
                  冲突文件 ({{ filteredConflicted.length }})
                  <template v-if="selectedConflicted.length > 0">
                    · 已选 {{ selectedConflicted.length }}
                  </template>
                </span>
                <button
                  class="gm-btn h-5 px-2 text-[10.5px] bg-[var(--gm-danger)] text-white"
                  @click="appStore.showConflictModal = true"
                >
                  三向解决器
                </button>
              </div>
              <div class="flex-1 overflow-auto divide-y divide-[var(--gm-border)]/30">
                <div
                  v-for="(cf, idx) in filteredConflicted"
                  :key="`cf-${cf.path}`"
                  class="px-2 h-[28px] flex items-center justify-between gap-2 text-[12px] cursor-pointer select-none"
                  :class="isSelected('conflicted', cf.path) ? 'bg-[var(--gm-accent-soft)]' : 'hover:bg-[var(--gm-menu-hover)]'"
                  @click="handleFileClick('conflicted', cf, idx, $event)"
                  @contextmenu.prevent.stop="openFileCtx($event, 'conflicted', cf)"
                >
                  <div class="flex items-center gap-1.5 min-w-0">
                    <span class="font-mono text-[10.5px] font-bold w-3.5 text-center shrink-0 text-[var(--gm-danger)]">!</span>
                    <span class="truncate text-[var(--gm-text)]">{{ cf.path }}</span>
                  </div>
                  <span class="text-[10px] px-1.5 py-0.2 rounded bg-[var(--gm-danger-soft)] text-[var(--gm-danger)] shrink-0">
                    冲突
                  </span>
                </div>
              </div>
            </div>

            <!-- 已暂存区 -->
            <div class="flex-1 min-h-[110px] flex flex-col border-b border-[var(--gm-border)] overflow-hidden">
              <div class="h-7 px-2.5 flex items-center justify-between bg-[var(--gm-surface)] border-b border-[var(--gm-border)] shrink-0 gap-2">
                <span class="text-[11.5px] font-semibold text-[var(--gm-text)] truncate">
                  已暂存的变更 ({{ workspaceStore.filteredStaged.length }})
                  <template v-if="selectedStaged.length > 1">
                    · <span class="text-[var(--gm-accent)]">已选 {{ selectedStaged.length }}</span>
                  </template>
                </span>
                <div class="flex items-center gap-2 shrink-0">
                  <button
                    v-if="selectedStaged.length > 1"
                    class="text-[11px] text-[var(--gm-warning)] hover:underline cursor-pointer"
                    @click="unstagePaths(selectedStaged)"
                  >
                    取消暂存已选 ({{ selectedStaged.length }})
                  </button>
                  <button
                    v-if="workspaceStore.status.staged.length > 0"
                    class="text-[11px] text-[var(--gm-text-secondary)] hover:text-[var(--gm-accent)] cursor-pointer"
                    @click="unstageAll"
                  >
                    全部取消
                  </button>
                </div>
              </div>
              <div ref="stagedScrollRef" class="flex-1 overflow-auto">
                <div
                  v-if="workspaceStore.filteredStaged.length === 0"
                  class="py-6 text-center text-[11.5px] text-[var(--gm-text-muted)]"
                >
                  暂无已暂存文件
                </div>
                <div
                  v-else
                  class="relative w-full"
                  :style="{ height: `${stagedVirtualizer.getTotalSize()}px` }"
                >
                  <div
                    v-for="vRow in stagedVirtualizer.getVirtualItems()"
                    :key="`st-${workspaceStore.filteredStaged[vRow.index].path}`"
                    class="absolute top-0 left-0 w-full px-2 flex items-center justify-between gap-2 text-[12px] cursor-pointer select-none transition-colors"
                    :class="
                      isSelected('staged', workspaceStore.filteredStaged[vRow.index].path)
                        ? 'bg-[var(--gm-accent-soft)]'
                        : 'hover:bg-[var(--gm-menu-hover)]'
                    "
                    :style="{ height: `${vRow.size}px`, transform: `translateY(${vRow.start}px)` }"
                    @click="handleFileClick('staged', workspaceStore.filteredStaged[vRow.index], vRow.index, $event)"
                    @contextmenu.prevent.stop="openFileCtx($event, 'staged', workspaceStore.filteredStaged[vRow.index])"
                  >
                    <div class="flex items-center gap-1.5 min-w-0">
                      <span
                        class="font-mono text-[10.5px] font-bold w-3.5 text-center shrink-0"
                        :style="{ color: statusBadgeLabel(workspaceStore.filteredStaged[vRow.index].status).tone }"
                      >
                        {{ statusBadgeLabel(workspaceStore.filteredStaged[vRow.index].status).short }}
                      </span>
                      <span class="truncate text-[var(--gm-text)]">
                        {{ workspaceStore.filteredStaged[vRow.index].path }}
                      </span>
                    </div>
                    <div class="flex items-center gap-1 shrink-0">
                      <Lock
                        v-if="workspaceStore.filteredStaged[vRow.index].lockInfo"
                        :size="11"
                        class="text-[var(--gm-warning)]"
                        title="已锁定"
                      />
                      <span
                        v-if="workspaceStore.filteredStaged[vRow.index].isLargeFile"
                        class="text-[9.5px] px-1 rounded bg-[var(--gm-warning-soft)] text-[var(--gm-warning)]"
                      >
                        大文件
                      </span>
                      <button
                        class="p-0.5 rounded hover:bg-[var(--gm-bg)] text-[var(--gm-text-secondary)] hover:text-[var(--gm-danger)]"
                        title="取消暂存"
                        @click.stop="unstageOne(workspaceStore.filteredStaged[vRow.index].path)"
                      >
                        <Minus :size="12" />
                      </button>
                    </div>
                  </div>
                </div>
              </div>
            </div>

            <!-- 未暂存区 -->
            <div class="flex-[1.3] min-h-[120px] flex flex-col overflow-hidden">
              <div class="h-7 px-2.5 flex items-center justify-between bg-[var(--gm-surface)] border-b border-[var(--gm-border)] shrink-0 gap-2">
                <span class="text-[11.5px] font-semibold text-[var(--gm-text)] truncate">
                  未暂存 / 未追踪 ({{ workspaceStore.filteredUnstaged.length }})
                  <template v-if="selectedUnstaged.length > 1">
                    · <span class="text-[var(--gm-accent)]">已选 {{ selectedUnstaged.length }}</span>
                  </template>
                </span>
                <div class="flex items-center gap-2 shrink-0">
                  <button
                    v-if="selectedUnstaged.length > 1"
                    class="text-[11px] text-[var(--gm-success)] hover:underline cursor-pointer"
                    @click="stagePaths(selectedUnstaged)"
                  >
                    暂存已选 ({{ selectedUnstaged.length }})
                  </button>
                  <button
                    v-if="workspaceStore.filteredUnstaged.length > 0"
                    class="text-[11px] text-[var(--gm-accent)] hover:underline cursor-pointer"
                    @click="stageAll"
                  >
                    全部暂存
                  </button>
                </div>
              </div>
              <div ref="unstagedScrollRef" class="flex-1 overflow-auto">
                <div
                  v-if="workspaceStore.filteredUnstaged.length === 0"
                  class="py-8 text-center text-[11.5px] text-[var(--gm-text-muted)]"
                >
                  工作区干净，暂无待处理文件
                </div>
                <div
                  v-else
                  class="relative w-full"
                  :style="{ height: `${unstagedVirtualizer.getTotalSize()}px` }"
                >
                  <div
                    v-for="vRow in unstagedVirtualizer.getVirtualItems()"
                    :key="`un-${workspaceStore.filteredUnstaged[vRow.index].path}`"
                    class="absolute top-0 left-0 w-full px-2 flex items-center justify-between gap-2 text-[12px] cursor-pointer select-none transition-colors"
                    :class="
                      isSelected('unstaged', workspaceStore.filteredUnstaged[vRow.index].path)
                        ? 'bg-[var(--gm-accent-soft)]'
                        : 'hover:bg-[var(--gm-menu-hover)]'
                    "
                    :style="{ height: `${vRow.size}px`, transform: `translateY(${vRow.start}px)` }"
                    @click="handleFileClick('unstaged', workspaceStore.filteredUnstaged[vRow.index], vRow.index, $event)"
                    @contextmenu.prevent.stop="openFileCtx($event, 'unstaged', workspaceStore.filteredUnstaged[vRow.index])"
                  >
                    <div class="flex items-center gap-1.5 min-w-0">
                      <span
                        class="font-mono text-[10.5px] font-bold w-3.5 text-center shrink-0"
                        :style="{ color: statusBadgeLabel(workspaceStore.filteredUnstaged[vRow.index].status).tone }"
                      >
                        {{ statusBadgeLabel(workspaceStore.filteredUnstaged[vRow.index].status).short }}
                      </span>
                      <span class="truncate text-[var(--gm-text)]">
                        {{ workspaceStore.filteredUnstaged[vRow.index].path }}
                      </span>
                    </div>
                    <div class="flex items-center gap-1 shrink-0">
                      <Lock
                        v-if="workspaceStore.filteredUnstaged[vRow.index].lockInfo"
                        :size="11"
                        class="text-[var(--gm-warning)]"
                        title="已锁定"
                      />
                      <span
                        v-if="workspaceStore.filteredUnstaged[vRow.index].isLargeFile"
                        class="text-[9.5px] px-1 rounded bg-[var(--gm-warning-soft)] text-[var(--gm-warning)]"
                      >
                        大文件
                      </span>
                      <button
                        class="p-0.5 rounded hover:bg-[var(--gm-bg)] text-[var(--gm-text-secondary)] hover:text-[var(--gm-success)]"
                        title="暂存文件"
                        @click.stop="stageOne(workspaceStore.filteredUnstaged[vRow.index].path)"
                      >
                        <Plus :size="12" />
                      </button>
                    </div>
                  </div>
                </div>
              </div>
            </div>
          </template>

          <!-- UGit 变更集分组视图 -->
          <template v-else>
            <div class="h-8 px-2.5 flex items-center justify-between bg-[var(--gm-surface)] border-b border-[var(--gm-border)] shrink-0">
              <span class="text-[11.5px] font-semibold">变更集分组 (Changelists)</span>
              <button
                class="text-[11px] text-[var(--gm-accent)] hover:underline cursor-pointer"
                @click="createGroupPrompt"
              >
                + 新建分组
              </button>
            </div>
            <div class="flex-1 overflow-y-auto p-2 space-y-2">
              <div
                v-for="grp in changelistBuckets"
                :key="grp.id"
                class="rounded-lg border border-[var(--gm-border)] bg-[var(--gm-surface)] overflow-hidden"
              >
                <div class="flex items-center justify-between px-2.5 py-1.5 border-b border-[var(--gm-border)] text-[11.5px]">
                  <span class="font-medium text-[var(--gm-text)]">
                    {{ grp.name }} ({{ grp.entries.length }})
                  </span>
                  <div class="flex items-center gap-2">
                    <button
                      v-if="grp.entries.length > 0"
                      class="text-[10.5px] text-[var(--gm-accent)] hover:underline cursor-pointer"
                      @click="workspaceStore.activeCommitGroupId = grp.id"
                    >
                      仅提交此组
                    </button>
                    <button
                      v-if="grp.id !== 'default'"
                      class="text-[var(--gm-text-muted)] hover:text-[var(--gm-danger)]"
                      @click="appStore.activeRepoPath && workspaceStore.deleteChangelist(appStore.activeRepoPath, grp.id)"
                    >
                      <X :size="11" />
                    </button>
                  </div>
                </div>
                <div v-if="grp.entries.length === 0" class="px-2.5 py-3 text-[11px] text-[var(--gm-text-muted)]">
                  右键任意变更文件可移入此分组
                </div>
                <div v-else class="divide-y divide-[var(--gm-border)]">
                  <div
                    v-for="item in grp.entries"
                    :key="item.path"
                    class="px-2.5 py-1 flex items-center justify-between text-[12px] hover:bg-[var(--gm-menu-hover)] cursor-pointer"
                    @click="selectSingleFile(item)"
                    @contextmenu.prevent.stop="openFileCtx($event, item.staged ? 'staged' : 'unstaged', item)"
                  >
                    <span class="truncate">{{ item.path }}</span>
                    <span class="font-mono text-[10.5px]" :style="{ color: statusBadgeLabel(item.status).tone }">
                      {{ statusBadgeLabel(item.status).short }}
                    </span>
                  </div>
                </div>
              </div>
            </div>
          </template>
        </div>

        <!-- 提交编辑器 -->
        <CommitComposer @committed="emit('refresh-all')" />
      </div>
    </template>

    <!-- 右栏：高性能 Diff 检视器 -->
    <template #second>
      <DiffViewer
        :repo-path="appStore.activeRepoPath"
        :diff="workspaceStore.diffPayload"
        :loading="workspaceStore.diffLoading"
        v-model:mode="workspaceStore.diffMode"
        :staged="workspaceStore.selectedFile?.staged ?? false"
        :allow-hunk-actions="!(workspaceStore.selectedFile?.untracked ?? false) && !(workspaceStore.selectedFile?.conflicted ?? false)"
        :large-chunk="workspaceStore.largeChunk"
        @hunk-action="onHunkAction"
        @load-large-chunk="onLoadLargeChunk"
        @force-text-diff="onForceTextDiff"
      />
    </template>

    <!-- 文件右键菜单（支持多选、资源管理器定位与解决冲突子菜单） -->
    <Teleport to="body">
      <div
        v-if="fileCtx.visible && fileCtx.file"
        ref="fileMenuRef"
        class="fixed z-50 w-[230px] rounded-lg border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] py-1.5 px-1 shadow-[var(--gm-shadow)] text-[12px] select-none"
        :style="{ left: `${fileCtx.x}px`, top: `${fileCtx.y}px` }"
        @click.stop
      >
        <button
          v-if="!fileCtx.file.staged"
          class="ctx-item"
          @click="stagePaths(ctxTargetPaths); closeFileCtx()"
        >
          暂存文件{{ ctxTargetPaths.length > 1 ? ` (${ctxTargetPaths.length})` : '' }}
        </button>
        <button
          v-else
          class="ctx-item"
          @click="unstagePaths(ctxTargetPaths); closeFileCtx()"
        >
          取消暂存{{ ctxTargetPaths.length > 1 ? ` (${ctxTargetPaths.length})` : '' }}
        </button>

        <button
          class="ctx-item"
          @click="openFileInExplorer(fileCtx.file.path); closeFileCtx()"
        >
          在资源管理器中打开
        </button>

        <!-- 解决冲突子菜单 -->
        <div
          class="relative"
          @mouseenter="showConflictSubmenu = true"
          @mouseleave="showConflictSubmenu = false"
        >
          <button
            class="ctx-item flex items-center justify-between"
            @click="showConflictSubmenu = !showConflictSubmenu"
          >
            <span>解决冲突{{ ctxTargetPaths.length > 1 ? ` (${ctxTargetPaths.length})` : '' }}</span>
            <ChevronRight :size="13" class="text-[var(--gm-text-muted)]" />
          </button>

          <div
            v-if="showConflictSubmenu"
            class="absolute top-0 w-[210px] rounded-lg border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] py-1.5 px-1 shadow-[var(--gm-shadow)]"
            :style="submenuPosStyle"
          >
            <button
              class="ctx-item"
              @click="resolveStrategy('ours'); closeFileCtx()"
            >
              使用我的版本解决冲突
            </button>
            <button
              class="ctx-item"
              @click="resolveStrategy('theirs'); closeFileCtx()"
            >
              使用他人版本解决冲突
            </button>
            <button
              class="ctx-item"
              @click="resolveStrategy('mark-resolved'); closeFileCtx()"
            >
              标记为已解决
            </button>
            <button
              class="ctx-item"
              @click="resolveStrategy('mark-unresolved'); closeFileCtx()"
            >
              标记为未解决
            </button>
            <div class="my-1 border-t border-[var(--gm-border)]" />
            <button
              class="ctx-item"
              @click="appStore.showConflictModal = true; closeFileCtx()"
            >
              打开三向冲突解决器...
            </button>
          </div>
        </div>

        <button
          v-if="fileCtx.file.isBinary && ctxTargetPaths.length === 1"
          class="ctx-item"
          @click="toggleLock(fileCtx.file); closeFileCtx()"
        >
          {{ fileCtx.file.lockInfo ? '解除二进制文件锁' : '锁定二进制文件 (防覆盖)' }}
        </button>

        <template v-if="ctxTargetPaths.length === 1">
          <button
            class="ctx-item"
            @click="inspectFile(fileCtx.file.path, 'history'); closeFileCtx()"
          >
            查看单文件提交历史
          </button>
          <button
            class="ctx-item"
            @click="inspectFile(fileCtx.file.path, 'blame'); closeFileCtx()"
          >
            逐行溯源 (Blame)
          </button>
        </template>

        <div class="my-1 border-t border-[var(--gm-border)]" />
        <div class="px-2 py-0.5 text-[10.5px] text-[var(--gm-text-muted)]">
          移动到变更集{{ ctxTargetPaths.length > 1 ? ` (${ctxTargetPaths.length})` : '' }}
        </div>
        <button
          v-for="g in workspaceStore.changelists"
          :key="g.id"
          class="ctx-item pl-4"
          @click="moveBatchToGroup(ctxTargetPaths, g.id); closeFileCtx()"
        >
          {{ g.name }}
        </button>

        <div class="my-1 border-t border-[var(--gm-border)]" />
        <button
          v-if="ctxTargetPaths.length === 1"
          class="ctx-item"
          @click="ignoreFile(fileCtx.file.path); closeFileCtx()"
        >
          添加到 .gitignore
        </button>
        <button
          v-if="!fileCtx.file.staged"
          class="ctx-item text-[var(--gm-danger)]"
          @click="discardCtxFiles(); closeFileCtx()"
        >
          丢弃变更{{ ctxTargetPaths.length > 1 ? ` (${ctxTargetPaths.length})` : '' }}
        </button>
      </div>
    </Teleport>
  </SplitPane>
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue'
import { useVirtualizer } from '@tanstack/vue-virtual'
import { ChevronRight, FolderKanban, Lock, Minus, Plus, Search, X } from 'lucide-vue-next'
import SplitPane from '@/components/common/SplitPane.vue'
import DiffViewer from './DiffViewer.vue'
import CommitComposer from './CommitComposer.vue'
import { gitApi, extractErrorMessage } from '@/api/tauri'
import { useAppStore } from '@/stores/useAppStore'
import { useWorkspaceStore } from '@/stores/useWorkspaceStore'
import { statusBadgeLabel } from '@/utils/format'
import type { FileStatusEntry } from '@/types/git'

type AreaKind = 'conflicted' | 'staged' | 'unstaged'

const emit = defineEmits<{
  (e: 'refresh-all'): void
}>()

const appStore = useAppStore()
const workspaceStore = useWorkspaceStore()

const viewMode = ref<'standard' | 'changelist'>('standard')
const stagedScrollRef = ref<HTMLElement | null>(null)
const unstagedScrollRef = ref<HTMLElement | null>(null)
const fileMenuRef = ref<HTMLElement | null>(null)
const showConflictSubmenu = ref(false)

// 多选状态（每个区域各自维护）
const focusedArea = ref<AreaKind>('unstaged')
const selectedMap = reactive<Record<AreaKind, string[]>>({
  conflicted: [],
  staged: [],
  unstaged: [],
})
const lastIndexMap = reactive<Record<AreaKind, number>>({
  conflicted: -1,
  staged: -1,
  unstaged: -1,
})

const selectedConflicted = computed(() => selectedMap.conflicted)
const selectedStaged = computed(() => selectedMap.staged)
const selectedUnstaged = computed(() => selectedMap.unstaged)

const filteredConflicted = computed(() => {
  const q = workspaceStore.filterQuery.trim().toLowerCase()
  const list = workspaceStore.status.conflicted
  if (!q) return list
  return list.filter((f) => f.path.toLowerCase().includes(q))
})

watch(
  () => [
    workspaceStore.status.conflicted,
    workspaceStore.status.staged,
    workspaceStore.status.unstaged,
    workspaceStore.status.untracked,
  ],
  () => {
    const cfSet = new Set(workspaceStore.status.conflicted.map((f) => f.path))
    const stSet = new Set(workspaceStore.status.staged.map((f) => f.path))
    const unSet = new Set([
      ...workspaceStore.status.unstaged.map((f) => f.path),
      ...workspaceStore.status.untracked.map((f) => f.path),
    ])
    selectedMap.conflicted = selectedMap.conflicted.filter((p) => cfSet.has(p))
    selectedMap.staged = selectedMap.staged.filter((p) => stSet.has(p))
    selectedMap.unstaged = selectedMap.unstaged.filter((p) => unSet.has(p))
  },
)

const stagedVirtualizer = useVirtualizer(
  computed(() => ({
    count: workspaceStore.filteredStaged.length,
    getScrollElement: () => stagedScrollRef.value,
    estimateSize: () => 28,
    overscan: 16,
  })),
)

const unstagedVirtualizer = useVirtualizer(
  computed(() => ({
    count: workspaceStore.filteredUnstaged.length,
    getScrollElement: () => unstagedScrollRef.value,
    estimateSize: () => 28,
    overscan: 16,
  })),
)

const changelistBuckets = computed(() => {
  const allMap = new Map<string, FileStatusEntry>()
  for (const f of [
    ...workspaceStore.status.staged,
    ...workspaceStore.status.unstaged,
    ...workspaceStore.status.untracked,
  ]) {
    if (!allMap.has(f.path)) allMap.set(f.path, f)
  }
  const assigned = new Set<string>()
  const customGroups = workspaceStore.changelists.filter((g) => g.id !== 'default')
  for (const g of customGroups) {
    for (const p of g.files) assigned.add(p)
  }

  return workspaceStore.changelists.map((g) => {
    if (g.id === 'default') {
      const entries = Array.from(allMap.values()).filter((f) => !assigned.has(f.path))
      return { id: g.id, name: g.name, entries }
    }
    const entries = g.files
      .map((p) => allMap.get(p))
      .filter((x): x is FileStatusEntry => Boolean(x))
    return { id: g.id, name: g.name, entries }
  })
})

function isSelected(area: AreaKind, path: string): boolean {
  if (selectedMap[area].includes(path)) return true
  if (workspaceStore.selectedFile?.path === path) {
    if (area === 'staged' && workspaceStore.selectedFile.staged) return true
    if (area === 'conflicted' && workspaceStore.selectedFile.conflicted) return true
    if (
      area === 'unstaged' &&
      !workspaceStore.selectedFile.staged &&
      !workspaceStore.selectedFile.conflicted
    ) {
      return true
    }
  }
  return false
}

function getListByArea(area: AreaKind): FileStatusEntry[] {
  if (area === 'conflicted') return filteredConflicted.value
  if (area === 'staged') return workspaceStore.filteredStaged
  return workspaceStore.filteredUnstaged
}

function handleFileClick(
  area: AreaKind,
  file: FileStatusEntry,
  index: number,
  ev: MouseEvent,
) {
  focusedArea.value = area
  const list = getListByArea(area)

  if (ev.shiftKey && lastIndexMap[area] >= 0) {
    const start = Math.min(lastIndexMap[area], index)
    const end = Math.max(lastIndexMap[area], index)
    const range = list.slice(start, end + 1).map((f) => f.path)
    selectedMap[area] = Array.from(new Set([...selectedMap[area], ...range]))
  } else if (ev.ctrlKey || ev.metaKey) {
    if (selectedMap[area].includes(file.path)) {
      selectedMap[area] = selectedMap[area].filter((p) => p !== file.path)
    } else {
      selectedMap[area] = [...selectedMap[area], file.path]
    }
    lastIndexMap[area] = index
  } else {
    selectedMap.conflicted = area === 'conflicted' ? [file.path] : []
    selectedMap.staged = area === 'staged' ? [file.path] : []
    selectedMap.unstaged = area === 'unstaged' ? [file.path] : []
    lastIndexMap[area] = index
  }

  selectSingleFile(file)
}

function selectAllInFocusedArea() {
  let area = focusedArea.value
  let list = getListByArea(area)
  if (list.length === 0) {
    if (workspaceStore.filteredUnstaged.length > 0) {
      area = 'unstaged'
      list = workspaceStore.filteredUnstaged
    } else if (workspaceStore.filteredStaged.length > 0) {
      area = 'staged'
      list = workspaceStore.filteredStaged
    } else if (filteredConflicted.value.length > 0) {
      area = 'conflicted'
      list = filteredConflicted.value
    }
  }
  focusedArea.value = area
  selectedMap[area] = list.map((f) => f.path)
  if (list.length > 0) {
    selectSingleFile(list[0])
  }
}

function onWorkspaceKeydown(ev: KeyboardEvent) {
  const tag = (ev.target as HTMLElement | null)?.tagName
  if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return
  if ((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === 'a') {
    ev.preventDefault()
    ev.stopPropagation()
    selectAllInFocusedArea()
  } else if (ev.key === 'Escape') {
    fileCtx.visible = false
  }
}

function handleGlobalKeydown(ev: KeyboardEvent) {
  if (appStore.activeView !== 'workspace' || !appStore.activeRepoPath) return
  const tag = (ev.target as HTMLElement | null)?.tagName
  if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return
  if ((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === 'a') {
    ev.preventDefault()
    selectAllInFocusedArea()
  } else if (ev.key === 'Escape') {
    fileCtx.visible = false
  }
}

const fileCtx = reactive<{
  visible: boolean
  x: number
  y: number
  area: AreaKind
  file: FileStatusEntry | null
}>({
  visible: false,
  x: 0,
  y: 0,
  area: 'unstaged',
  file: null,
})

const ctxTargetPaths = computed<string[]>(() => {
  if (!fileCtx.file) return []
  const areaList = selectedMap[fileCtx.area]
  if (areaList.includes(fileCtx.file.path) && areaList.length > 0) {
    return areaList
  }
  return [fileCtx.file.path]
})

const submenuPosStyle = computed(() => {
  const openLeft = fileCtx.x + 230 + 215 > window.innerWidth
  return openLeft ? { right: '100%', left: 'auto' } : { left: '100%' }
})

async function openFileCtx(ev: MouseEvent, area: AreaKind, file: FileStatusEntry) {
  focusedArea.value = area
  if (!selectedMap[area].includes(file.path)) {
    selectedMap[area] = [file.path]
    selectSingleFile(file)
  }
  showConflictSubmenu.value = false
  fileCtx.area = area
  fileCtx.file = file
  fileCtx.x = Math.min(ev.clientX, window.innerWidth - 240)
  fileCtx.y = ev.clientY
  fileCtx.visible = true

  await nextTick()
  if (fileMenuRef.value) {
    const rect = fileMenuRef.value.getBoundingClientRect()
    if (rect.bottom > window.innerHeight - 10) {
      fileCtx.y = Math.max(8, window.innerHeight - rect.height - 10)
    }
  }
}

function closeFileCtx() {
  fileCtx.visible = false
  showConflictSubmenu.value = false
}

function selectSingleFile(file: FileStatusEntry) {
  if (!appStore.activeRepoPath) return
  void workspaceStore.selectFile(appStore.activeRepoPath, file)
}

function stageOne(path: string) {
  if (!appStore.activeRepoPath) return
  void workspaceStore.stageFiles(appStore.activeRepoPath, [path])
}

function stagePaths(paths: string[]) {
  if (!appStore.activeRepoPath || paths.length === 0) return
  void workspaceStore.stageFiles(appStore.activeRepoPath, paths)
}

function stageAll() {
  if (!appStore.activeRepoPath) return
  void workspaceStore.stageAll(appStore.activeRepoPath)
}

function unstageOne(path: string) {
  if (!appStore.activeRepoPath) return
  void workspaceStore.unstageFiles(appStore.activeRepoPath, [path])
}

function unstagePaths(paths: string[]) {
  if (!appStore.activeRepoPath || paths.length === 0) return
  void workspaceStore.unstageFiles(appStore.activeRepoPath, paths)
}

function unstageAll() {
  if (!appStore.activeRepoPath) return
  void workspaceStore.unstageAll(appStore.activeRepoPath)
}

async function discardCtxFiles() {
  if (!appStore.activeRepoPath || !fileCtx.file) return
  const paths = ctxTargetPaths.value
  const label = paths.length > 1 ? `${paths.length} 个文件` : `"${paths[0]}"`
  if (!window.confirm(`确定要永久丢弃 ${label} 的未提交变更吗？此操作不可撤销。`)) return

  const untrackedSet = new Set(workspaceStore.status.untracked.map((f) => f.path))
  const untrackedPaths = paths.filter((p) => untrackedSet.has(p))
  const trackedPaths = paths.filter((p) => !untrackedSet.has(p))

  if (trackedPaths.length > 0) {
    await workspaceStore.discardFiles(appStore.activeRepoPath, trackedPaths, false)
  }
  if (untrackedPaths.length > 0) {
    await workspaceStore.discardFiles(appStore.activeRepoPath, untrackedPaths, true)
  }
}

async function openFileInExplorer(relPath: string) {
  if (!appStore.activeRepoPath) return
  const sep = appStore.activeRepoPath.includes('\\') ? '\\' : '/'
  const normRel = relPath.replace(/[\\/]/g, sep)
  const base = appStore.activeRepoPath.replace(/[\\/]+$/, '')
  const fullPath = `${base}${sep}${normRel}`
  try {
    await gitApi.openInExplorer(fullPath)
  } catch {
    // 若文件在工作区已被删除，则打开其父目录或仓库根目录
    try {
      await gitApi.openInExplorer(appStore.activeRepoPath)
    } catch (e) {
      appStore.pushToast('error', '无法在资源管理器中打开', extractErrorMessage(e))
    }
  }
}

async function resolveStrategy(
  strategy: 'ours' | 'theirs' | 'mark-resolved' | 'mark-unresolved',
) {
  if (!appStore.activeRepoPath || ctxTargetPaths.value.length === 0) return
  const labels: Record<typeof strategy, string> = {
    ours: '已使用我的版本解决冲突',
    theirs: '已使用他人版本解决冲突',
    'mark-resolved': '已标记为已解决',
    'mark-unresolved': '已标记为未解决',
  }
  try {
    await gitApi.resolveConflictsWithStrategy(
      appStore.activeRepoPath,
      ctxTargetPaths.value,
      strategy,
    )
    appStore.pushToast('success', labels[strategy], `${ctxTargetPaths.value.length} 个文件`)
    await Promise.all([
      workspaceStore.refreshStatus(appStore.activeRepoPath),
      appStore.refreshActiveSummary(),
    ])
  } catch (e) {
    appStore.pushToast('error', '冲突处理失败', extractErrorMessage(e))
  }
}

async function ignoreFile(path: string) {
  if (!appStore.activeRepoPath) return
  try {
    await gitApi.ignorePattern(appStore.activeRepoPath, path)
    appStore.pushToast('success', '已添加至 .gitignore', path)
    await workspaceStore.refreshStatus(appStore.activeRepoPath)
  } catch (e) {
    appStore.pushToast('error', '添加忽略失败', extractErrorMessage(e))
  }
}

function toggleLock(file: FileStatusEntry) {
  if (!appStore.activeRepoPath) return
  void workspaceStore.toggleFileLock(appStore.activeRepoPath, file)
}

function inspectFile(path: string, mode: 'history' | 'blame') {
  appStore.fileInspectorTarget = { path, mode }
}

function moveBatchToGroup(paths: string[], groupId: string) {
  if (!appStore.activeRepoPath) return
  for (const p of paths) {
    workspaceStore.assignFileToChangelist(appStore.activeRepoPath, p, groupId)
  }
}

function createGroupPrompt() {
  if (!appStore.activeRepoPath) return
  const name = window.prompt('请输入新变更集名称：')
  if (name) {
    workspaceStore.createChangelist(appStore.activeRepoPath, name)
  }
}

function onHunkAction(rawPatch: string, action: 'stage' | 'unstage' | 'discard') {
  if (!appStore.activeRepoPath) return
  if (action === 'discard' && !window.confirm('确定丢弃该代码块变更吗？')) return
  void workspaceStore.applyHunk(appStore.activeRepoPath, rawPatch, action)
}

function onLoadLargeChunk(absPath: string, offset: number) {
  void workspaceStore.loadLargeChunk(absPath, offset)
}

function onForceTextDiff() {
  if (!appStore.activeRepoPath || !workspaceStore.selectedFile) return
  void workspaceStore.loadDiff(appStore.activeRepoPath, workspaceStore.selectedFile, true)
}

onMounted(() => {
  window.addEventListener('click', closeFileCtx)
  window.addEventListener('keydown', handleGlobalKeydown)
})
onBeforeUnmount(() => {
  window.removeEventListener('click', closeFileCtx)
  window.removeEventListener('keydown', handleGlobalKeydown)
})
</script>

<style scoped>
.ctx-item {
  width: 100%;
  text-align: left;
  padding: 5px 10px;
  border-radius: 5px;
  color: var(--gm-text);
  cursor: pointer;
}
.ctx-item:hover {
  background: var(--gm-menu-hover);
  color: var(--gm-accent);
}
</style>

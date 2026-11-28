<template>
  <div class="h-full w-full overflow-hidden">
  <SplitPane direction="vertical" :initial-size="410" :min-size="220" :max-size="680">
    <!-- 上半区：提交历史与图谱 -->
    <template #first>
      <div class="h-full flex flex-col bg-[var(--gm-bg)] relative overflow-hidden">
        <!-- 顶部筛选栏 -->
        <div class="h-10 shrink-0 px-3 flex items-center justify-between gap-2 border-b border-[var(--gm-border)] bg-[var(--gm-surface)]">
          <div class="flex items-center gap-2">
            <select
              v-model="historyStore.branchFilter"
              class="gm-input h-7 px-2 text-[12px]"
              @change="reloadHistory"
            >
              <option value="__ALL__">所有分支历史</option>
              <option value="__HEAD__">
                当前分支历史 ({{ appStore.activeSummary?.headBranch || 'HEAD' }})
              </option>
              <option
                v-for="b in branchStore.branches"
                :key="b.fullName"
                :value="b.name"
              >
                {{ b.isRemote ? `[远程] ${b.name}` : b.name }}
              </option>
            </select>

            <div class="relative">
              <Search :size="13" class="absolute left-2.5 top-2 text-[var(--gm-text-muted)]" />
              <input
                v-model="historyStore.searchQuery"
                class="gm-input h-7 w-[240px] pl-7 pr-2 text-[12px]"
                placeholder="搜索提交信息 / 作者 / SHA..."
                @keydown.enter="reloadHistory"
              />
            </div>

            <button
              class="gm-btn h-7 px-2.5 text-[11.5px] border border-[var(--gm-border)] text-[var(--gm-text-secondary)]"
              @click="reloadHistory"
            >
              查询
            </button>
          </div>

          <div class="text-[11px] text-[var(--gm-text-muted)] hidden xl:block">
            提示：Ctrl+点击多选 · Shift+点击连选 · 拖拽空白区框选提交进行批量 Cherry-pick
          </div>
        </div>

        <!-- 列表表头 -->
        <div class="h-7 shrink-0 px-3 flex items-center text-[11px] font-medium text-[var(--gm-text-muted)] border-b border-[var(--gm-border)] bg-[var(--gm-sidebar)] select-none">
          <div class="flex-1 min-w-0">提交图谱 / 分支标签 / 提交摘要</div>
          <div class="w-[150px] shrink-0">作者</div>
          <div class="w-[110px] shrink-0">时间</div>
          <div class="w-[76px] shrink-0 text-right">SHA</div>
        </div>

        <!-- 虚拟滚动提交列表（含鼠标拖拽框选） -->
        <div
          ref="scrollRef"
          class="flex-1 overflow-auto relative select-none"
          @scroll="onScroll"
          @mousedown="onMouseDown"
        >
          <div v-if="historyStore.loading" class="p-4 space-y-2">
            <div v-for="i in 10" :key="i" class="h-7 rounded bg-[var(--gm-surface)] animate-pulse" />
          </div>

          <div
            v-else-if="historyStore.commits.length === 0"
            class="h-full flex flex-col items-center justify-center text-[var(--gm-text-muted)]"
          >
            <History :size="28" class="mb-2" />
            <span>暂无匹配的提交记录</span>
          </div>

          <div
            v-else
            class="relative w-full"
            :style="{ height: `${virtualizer.getTotalSize()}px` }"
          >
            <div
              v-for="vRow in virtualizer.getVirtualItems()"
              :key="historyStore.commits[vRow.index].sha"
              class="absolute top-0 left-0 w-full px-3 flex items-center gap-2 border-b border-[var(--gm-border)]/50 text-[12.5px] cursor-pointer transition-colors"
              :class="rowHighlightClass(historyStore.commits[vRow.index].sha)"
              :style="{ height: `${vRow.size}px`, transform: `translateY(${vRow.start}px)` }"
              @click="onRowClick(historyStore.commits[vRow.index].sha, vRow.index, $event)"
              @contextmenu.prevent.stop="openCommitCtx($event, historyStore.commits[vRow.index])"
            >
              <div class="flex-1 min-w-0 flex items-center gap-2 overflow-hidden">
                <CommitGraphCell
                  :row="historyStore.graphMap.get(historyStore.commits[vRow.index].sha)"
                  :max-lanes="historyStore.maxGraphLanes"
                  :row-height="34"
                  :is-selected="historyStore.selectedShas.includes(historyStore.commits[vRow.index].sha)"
                />

                <div class="flex-1 min-w-0 flex items-center gap-1.5 overflow-hidden">
                  <!-- 分支 / Tag 胶囊 -->
                  <div class="flex items-center gap-1 shrink-0">
                    <span
                      v-if="historyStore.compareStartSha === historyStore.commits[vRow.index].sha"
                      class="px-1.5 py-0.2 rounded text-[10.5px] font-medium border border-[var(--gm-accent)] bg-[var(--gm-accent-soft)] text-[var(--gm-accent)] whitespace-nowrap"
                    >
                      对比起点
                    </span>
                    <span
                      v-for="refBadge in historyStore.commits[vRow.index].refs"
                      :key="`${refBadge.kind}-${refBadge.name}`"
                      class="px-1.5 py-0.2 rounded text-[10.5px] font-medium border whitespace-nowrap"
                      :style="refBadgeStyle(refBadge)"
                    >
                      {{ refBadge.name }}
                    </span>
                  </div>

                  <span class="truncate text-[var(--gm-text)]">
                    {{ historyStore.commits[vRow.index].summary }}
                  </span>
                </div>
              </div>

              <div class="w-[150px] shrink-0 truncate text-[12px] text-[var(--gm-text-secondary)]">
                {{ historyStore.commits[vRow.index].authorName }}
              </div>
              <div class="w-[110px] shrink-0 text-[11.5px] text-[var(--gm-text-muted)]">
                {{ formatRelativeTime(historyStore.commits[vRow.index].timestamp) }}
              </div>
              <div class="w-[76px] shrink-0 text-right font-mono text-[11.5px] text-[var(--gm-accent)]">
                {{ historyStore.commits[vRow.index].shortSha }}
              </div>
            </div>
          </div>

          <!-- 框选矩形（CP-01） -->
          <div
            v-if="marquee.active"
            class="absolute pointer-events-none border border-[var(--gm-accent)] bg-[var(--gm-accent-soft)] rounded-xs"
            :style="marqueeStyle"
          />
        </div>

        <!-- 多选批量 Cherry-pick 悬浮操作条（CP-01） -->
        <Transition name="float-bar">
          <div
            v-if="historyStore.selectedShas.length > 0"
            class="absolute bottom-3 left-1/2 -translate-x-1/2 z-20 flex items-center gap-3 px-4 py-2 rounded-full border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] shadow-[var(--gm-shadow)]"
          >
            <span class="flex items-center gap-1.5 text-[12px] text-[var(--gm-text)]">
              <span class="font-mono text-[11px] font-semibold px-2 py-0.5 rounded-full bg-[var(--gm-accent)] text-[var(--gm-accent-text)]">
                {{ historyStore.selectedShas.length }}
              </span>
              <span>条提交已选中</span>
            </span>

            <button
              class="gm-btn h-7 px-3 text-[12px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)] hover:bg-[var(--gm-accent-hover)]"
              @click="appStore.showBatchCherryPickModal = true"
            >
              <GitPullRequestArrow :size="13" />
              <span>批量拣选 (Cherry-pick)</span>
            </button>

            <button
              class="text-[11.5px] text-[var(--gm-text-muted)] hover:text-[var(--gm-text)] cursor-pointer"
              @click="historyStore.clearSelection()"
            >
              清空
            </button>
          </div>
        </Transition>
      </div>
    </template>

    <!-- 下半区：Commit 详情 + 变更文件列表 + Diff -->
    <template #second>
      <div v-if="!historyStore.commitDetail" class="h-full flex items-center justify-center text-[12.5px] text-[var(--gm-text-muted)]">
        选择上方任意提交查看详情与变更差异
      </div>
      <SplitPane v-else direction="horizontal" :initial-size="360" :min-size="240" :max-size="560">
        <template #first>
          <div class="h-full flex flex-col bg-[var(--gm-sidebar)] overflow-hidden">
            <div class="p-3 border-b border-[var(--gm-border)] space-y-2 shrink-0 select-text cursor-text">
              <div class="flex items-center justify-between gap-2">
                <div class="flex items-center gap-1.5 min-w-0">
                  <span class="font-mono text-[12px] font-semibold text-[var(--gm-accent)] select-all">
                    {{ historyStore.commitDetail.sha.slice(0, 12) }}
                  </span>
                  <button
                    class="px-1.5 py-0.5 rounded text-[10.5px] border border-[var(--gm-border)] bg-[var(--gm-surface)] text-[var(--gm-text-secondary)] hover:text-[var(--gm-text)] hover:border-[var(--gm-accent)] cursor-pointer select-none"
                    title="复制完整 SHA"
                    @click="copyText(historyStore.commitDetail.sha, '完整 SHA')"
                  >
                    复制 SHA
                  </button>
                  <button
                    class="px-1.5 py-0.5 rounded text-[10.5px] border border-[var(--gm-border)] bg-[var(--gm-surface)] text-[var(--gm-text-secondary)] hover:text-[var(--gm-text)] hover:border-[var(--gm-accent)] cursor-pointer select-none"
                    title="复制提交信息"
                    @click="copyText(historyStore.commitDetail.message, '提交信息')"
                  >
                    复制消息
                  </button>
                </div>
                <span class="text-[11px] text-[var(--gm-text-muted)] shrink-0">
                  {{ formatFullDateTime(historyStore.commitDetail.timestamp) }}
                </span>
              </div>
              <div class="text-[12.5px] font-medium text-[var(--gm-text)] whitespace-pre-wrap break-words max-h-[88px] overflow-y-auto select-text cursor-text">
                {{ historyStore.commitDetail.message }}
              </div>
              <div class="text-[11.5px] text-[var(--gm-text-secondary)] select-text cursor-text">
                作者：{{ historyStore.commitDetail.authorName }} &lt;{{ historyStore.commitDetail.authorEmail }}&gt;
              </div>
            </div>

            <div class="h-7 px-3 flex items-center justify-between bg-[var(--gm-surface)] border-b border-[var(--gm-border)] text-[11.5px] shrink-0">
              <span>变更文件 ({{ historyStore.commitDetail.files.length }})</span>
              <span class="font-mono text-[11px]">
                <span class="text-[var(--gm-success)]">+{{ historyStore.commitDetail.totalAdditions }}</span>
                /
                <span class="text-[var(--gm-danger)]">-{{ historyStore.commitDetail.totalDeletions }}</span>
              </span>
            </div>

            <div class="flex-1 overflow-y-auto divide-y divide-[var(--gm-border)]/40">
              <div
                v-for="f in historyStore.commitDetail.files"
                :key="f.path"
                class="px-3 py-1.5 flex items-center justify-between gap-2 text-[12px] cursor-pointer hover:bg-[var(--gm-surface-hover)]"
                :class="historyStore.selectedDetailFile === f.path ? 'bg-[var(--gm-accent-soft)]' : ''"
                @click="selectDetailFile(f.path)"
              >
                <div class="flex items-center gap-1.5 min-w-0">
                  <span class="font-mono text-[10.5px] font-bold" :style="{ color: statusBadgeLabel(f.status).tone }">
                    {{ statusBadgeLabel(f.status).short }}
                  </span>
                  <span class="truncate select-text">{{ f.path }}</span>
                </div>
                <span class="font-mono text-[10.5px] text-[var(--gm-text-muted)] shrink-0">
                  +{{ f.additions }} -{{ f.deletions }}
                </span>
              </div>
            </div>
          </div>
        </template>

        <template #second>
          <DiffViewer
            :repo-path="appStore.activeRepoPath"
            :diff="historyStore.commitFileDiff"
            v-model:mode="workspaceStore.diffMode"
            :allow-hunk-actions="false"
          />
        </template>
      </SplitPane>
    </template>

  </SplitPane>

  <!-- 提交右键菜单（7 组 21 项） -->
  <CommitContextMenu
    :visible="commitCtx.visible"
    :x="commitCtx.x"
    :y="commitCtx.y"
    :commit="commitCtx.commit"
    :selected-shas="historyStore.selectedShas"
    @close="commitCtx.visible = false"
    @refresh-all="emit('refresh-all')"
  />
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue'
import { useVirtualizer } from '@tanstack/vue-virtual'
import { GitPullRequestArrow, History, Search } from 'lucide-vue-next'
import SplitPane from '@/components/common/SplitPane.vue'
import DiffViewer from '@/components/workspace/DiffViewer.vue'
import CommitGraphCell from './CommitGraphCell.vue'
import CommitContextMenu from './CommitContextMenu.vue'
import { extractErrorMessage } from '@/api/tauri'
import { useAppStore } from '@/stores/useAppStore'
import { useBranchStore } from '@/stores/useBranchStore'
import { useHistoryStore } from '@/stores/useHistoryStore'
import { useWorkspaceStore } from '@/stores/useWorkspaceStore'
import { formatFullDateTime, formatRelativeTime, statusBadgeLabel } from '@/utils/format'
import type { CommitItem, RefBadge } from '@/types/git'

const emit = defineEmits<{
  (e: 'refresh-all'): void
}>()

const appStore = useAppStore()
const branchStore = useBranchStore()
const historyStore = useHistoryStore()
const workspaceStore = useWorkspaceStore()
const scrollRef = ref<HTMLElement | null>(null)

const ROW_HEIGHT = 34

const virtualizer = useVirtualizer(
  computed(() => ({
    count: historyStore.commits.length,
    getScrollElement: () => scrollRef.value,
    estimateSize: () => ROW_HEIGHT,
    overscan: 20,
  })),
)

// 框选状态（CP-01）
const marquee = reactive({
  active: false,
  startX: 0,
  startY: 0,
  curX: 0,
  curY: 0,
})

const marqueeStyle = computed(() => {
  const left = Math.min(marquee.startX, marquee.curX)
  const top = Math.min(marquee.startY, marquee.curY)
  const width = Math.abs(marquee.curX - marquee.startX)
  const height = Math.abs(marquee.curY - marquee.startY)
  return { left: `${left}px`, top: `${top}px`, width: `${width}px`, height: `${height}px` }
})

function onMouseDown(ev: MouseEvent) {
  if (ev.button !== 0 || ev.shiftKey || ev.ctrlKey || ev.metaKey) return
  if (!scrollRef.value) return
  const rect = scrollRef.value.getBoundingClientRect()
  const startX = ev.clientX - rect.left + scrollRef.value.scrollLeft
  const startY = ev.clientY - rect.top + scrollRef.value.scrollTop
  let moved = false

  const onMove = (me: MouseEvent) => {
    if (!scrollRef.value) return
    const curX = me.clientX - rect.left + scrollRef.value.scrollLeft
    const curY = me.clientY - rect.top + scrollRef.value.scrollTop
    if (!moved && (Math.abs(curX - startX) > 6 || Math.abs(curY - startY) > 6)) {
      moved = true
      marquee.active = true
      marquee.startX = startX
      marquee.startY = startY
    }
    if (moved) {
      marquee.curX = curX
      marquee.curY = curY
      const topIdx = Math.floor(Math.min(startY, curY) / ROW_HEIGHT)
      const botIdx = Math.floor(Math.max(startY, curY) / ROW_HEIGHT)
      historyStore.setBoxSelectedRange(topIdx, botIdx)
    }
  }

  const onUp = () => {
    window.removeEventListener('mousemove', onMove)
    window.removeEventListener('mouseup', onUp)
    if (moved) {
      setTimeout(() => {
        marquee.active = false
      }, 40)
    }
  }

  window.addEventListener('mousemove', onMove)
  window.addEventListener('mouseup', onUp)
}

function onRowClick(sha: string, index: number, ev: MouseEvent) {
  if (!appStore.activeRepoPath || marquee.active) return
  historyStore.handleCommitClick(appStore.activeRepoPath, sha, index, ev)
}

function onScroll() {
  if (!scrollRef.value || !appStore.activeRepoPath) return
  const { scrollTop, clientHeight, scrollHeight } = scrollRef.value
  if (scrollHeight - scrollTop - clientHeight < 240) {
    void historyStore.loadMoreHistory(appStore.activeRepoPath)
  }
}

function reloadHistory() {
  if (!appStore.activeRepoPath) return
  void historyStore.loadInitialHistory(appStore.activeRepoPath)
}

function selectDetailFile(path: string) {
  if (!appStore.activeRepoPath || !historyStore.commitDetail) return
  void historyStore.loadCommitFileDiff(
    appStore.activeRepoPath,
    historyStore.commitDetail.sha,
    path,
  )
}

function rowHighlightClass(sha: string) {
  if (historyStore.flashSha === sha) {
    return 'bg-[var(--gm-accent-soft)] ring-1 ring-inset ring-[var(--gm-accent)]'
  }
  if (historyStore.selectedShas.includes(sha)) {
    return 'bg-[var(--gm-accent-soft)]'
  }
  if (historyStore.activeCommitSha === sha) {
    return 'bg-[var(--gm-surface)]'
  }
  return 'hover:bg-[var(--gm-surface-hover)]'
}

async function scrollToTargetCommit() {
  const sha = historyStore.scrollTargetSha
  if (!sha) return
  const idx = historyStore.commits.findIndex((c) => c.sha === sha)
  if (idx !== -1) {
    await nextTick()
    virtualizer.value.scrollToIndex(idx, { align: 'center' })
  }
}

watch(
  () => historyStore.scrollTrigger,
  () => {
    void scrollToTargetCommit()
  },
)

function refBadgeStyle(badge: RefBadge) {
  if (badge.isHead) {
    return {
      background: 'var(--gm-accent)',
      color: 'var(--gm-accent-text)',
      borderColor: 'var(--gm-accent)',
    }
  }
  if (badge.kind === 'tag') {
    return {
      background: 'var(--gm-warning-soft)',
      color: 'var(--gm-warning)',
      borderColor: 'var(--gm-border)',
    }
  }
  if (badge.kind === 'remote') {
    return {
      background: 'var(--gm-info-soft)',
      color: 'var(--gm-info)',
      borderColor: 'var(--gm-border)',
    }
  }
  return {
    background: 'var(--gm-surface)',
    color: 'var(--gm-text)',
    borderColor: 'var(--gm-border-strong)',
  }
}

const commitCtx = reactive<{
  visible: boolean
  x: number
  y: number
  commit: CommitItem | null
}>({
  visible: false,
  x: 0,
  y: 0,
  commit: null,
})

function openCommitCtx(ev: MouseEvent, commit: CommitItem) {
  if (appStore.activeRepoPath && !historyStore.selectedShas.includes(commit.sha)) {
    const idx = historyStore.commits.findIndex((c) => c.sha === commit.sha)
    void historyStore.selectSingleCommit(appStore.activeRepoPath, commit.sha, idx)
  }
  commitCtx.x = ev.clientX
  commitCtx.y = ev.clientY
  commitCtx.commit = commit
  commitCtx.visible = true
}

function hideCtx() {
  commitCtx.visible = false
}

function handleEsc(ev: KeyboardEvent) {
  if (ev.key === 'Escape') commitCtx.visible = false
}

async function copyText(text: string, label: string) {
  try {
    await navigator.clipboard.writeText(text)
    appStore.pushToast('success', `已复制${label}`)
  } catch (e) {
    appStore.pushToast('error', '复制失败', extractErrorMessage(e))
  }
}

onMounted(() => {
  window.addEventListener('click', hideCtx)
  window.addEventListener('keydown', handleEsc)
  if (historyStore.scrollTargetSha) {
    void scrollToTargetCommit()
  }
})
onBeforeUnmount(() => {
  window.removeEventListener('click', hideCtx)
  window.removeEventListener('keydown', handleEsc)
})
</script>

<style scoped>
.ctx-item {
  width: 100%;
  text-align: left;
  padding: 5px 10px;
  border-radius: 5px;
  cursor: pointer;
}
.ctx-item:hover {
  background: var(--gm-surface-hover);
}
.float-bar-enter-active,
.float-bar-leave-active {
  transition: all 0.2s cubic-bezier(0.16, 1, 0.3, 1);
}
.float-bar-enter-from,
.float-bar-leave-to {
  opacity: 0;
  transform: translate(-50%, 12px);
}
</style>

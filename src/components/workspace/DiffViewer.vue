<template>
  <div class="h-full flex flex-col bg-[var(--gm-bg)] overflow-hidden relative">
    <!-- 顶部栏 -->
    <div
      v-if="diff"
      class="h-[38px] shrink-0 flex items-center justify-between px-3 border-b border-[var(--gm-border)] bg-[var(--gm-surface)] relative"
    >
      <div class="flex items-center gap-2 min-w-0">
        <FileCode2 :size="14" class="text-[var(--gm-accent)] shrink-0" />
        <span class="font-mono text-[12px] font-medium text-[var(--gm-text)] truncate select-text cursor-text">
          {{ diff.filePath }}
        </span>
        <span v-if="diff.fileSize > 0" class="font-mono text-[11px] text-[var(--gm-text-muted)]">
          {{ formatFileSize(diff.fileSize) }}
        </span>
        <span
          v-if="!diff.isBinary && !diff.isLargeFile"
          class="font-mono text-[11px] flex items-center gap-1.5"
        >
          <span class="text-[var(--gm-success)]">+{{ diff.additions }}</span>
          <span class="text-[var(--gm-danger)]">-{{ diff.deletions }}</span>
        </span>
      </div>

      <div class="flex items-center gap-1.5 shrink-0">
        <div
          v-if="!diff.isBinary && !diff.isLargeFile"
          class="flex items-center rounded-md border border-[var(--gm-border)] bg-[var(--gm-bg)] p-0.5 text-[11px]"
        >
          <button
            class="px-2 py-0.5 rounded transition-colors cursor-pointer"
            :class="
              localMode === 'unified'
                ? 'bg-[var(--gm-surface)] text-[var(--gm-text)] font-medium'
                : 'text-[var(--gm-text-muted)] hover:text-[var(--gm-text)]'
            "
            @click="switchMode('unified')"
          >
            统一视图
          </button>
          <button
            class="px-2 py-0.5 rounded transition-colors cursor-pointer"
            :class="
              localMode === 'split'
                ? 'bg-[var(--gm-surface)] text-[var(--gm-text)] font-medium'
                : 'text-[var(--gm-text-muted)] hover:text-[var(--gm-text)]'
            "
            @click="switchMode('split')"
          >
            双栏对比
          </button>
        </div>

        <button
          v-if="repoPath && diff.filePath"
          class="gm-btn h-[26px] px-2.5 text-[11px] border border-[var(--gm-border)] text-[var(--gm-text-secondary)] hover:text-[var(--gm-text)]"
          title="使用外部 Diff 工具打开"
          @click="openExternal"
        >
          <ExternalLink :size="12" />
          <span>外部工具</span>
        </button>
      </div>
    </div>

    <!-- 无跳动顶部加载进度条 -->
    <div
      v-if="loading"
      class="h-[2px] w-full shrink-0 overflow-hidden bg-[var(--gm-border)]"
    >
      <div class="h-full w-full gm-mach-shimmer" />
    </div>

    <!-- 空态 / 仅初始无内容加载态 -->
    <div v-if="!diff" class="flex-1 flex flex-col items-center justify-center text-center px-6 gap-2.5">
      <template v-if="loading">
        <div class="w-48 h-1.5 rounded-full bg-[var(--gm-surface)] overflow-hidden">
          <div class="h-full w-full gm-mach-shimmer" />
        </div>
        <div class="text-[12px] text-[var(--gm-text-muted)]">正在加载文件差异...</div>
      </template>
      <template v-else>
        <FileDiff :size="32" class="text-[var(--gm-text-muted)] mb-1" />
        <div class="text-[13px] text-[var(--gm-text-secondary)]">选择一个变更文件以查看差异</div>
        <div class="text-[11.5px] text-[var(--gm-text-muted)]">
          支持 Web Worker 词级差异高亮、块级暂存与大文件 mmap 内存映射阅读
        </div>
      </template>
    </div>

    <!-- 智能大文件拦截卡片 -->
    <div v-else-if="diff.isLargeFile" class="flex-1 flex flex-col overflow-hidden">
      <div class="m-4 p-4 rounded-xl border border-[var(--gm-border-strong)] bg-[var(--gm-surface)] flex flex-wrap items-center justify-between gap-3">
        <div class="flex items-start gap-3">
          <AlertTriangle :size="20" class="text-[var(--gm-warning)] shrink-0 mt-0.5" />
          <div>
            <div class="text-[13.5px] font-semibold text-[var(--gm-text)]">
              大文件安全拦截（{{ formatFileSize(diff.fileSize) }}）
            </div>
            <div class="text-[12px] text-[var(--gm-text-secondary)] mt-0.5">
              为防止内存暴涨和 UI 卡顿，已自动禁用全量文本 Diff。您可以使用内存映射（mmap）按 64KB 切片安全浏览。
            </div>
          </div>
        </div>
        <div class="flex items-center gap-2">
          <button
            class="gm-btn h-8 px-3 text-[12px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]"
            @click="emit('load-large-chunk', diff.absPath, 0)"
          >
            mmap 分块预览
          </button>
          <button
            class="gm-btn h-8 px-3 text-[12px] border border-[var(--gm-border-strong)] text-[var(--gm-text)]"
            @click="emit('force-text-diff')"
          >
            强制文本 Diff
          </button>
        </div>
      </div>

      <div v-if="largeChunk" class="flex-1 flex flex-col mx-4 mb-4 rounded-lg border border-[var(--gm-border)] bg-[var(--gm-sidebar)] overflow-hidden">
        <div class="flex items-center justify-between px-3 py-1.5 border-b border-[var(--gm-border)] text-[11.5px] font-mono text-[var(--gm-text-secondary)]">
          <span>
            偏移 {{ formatFileSize(largeChunk.offset) }} / 总计 {{ formatFileSize(largeChunk.totalSize) }}
          </span>
          <div class="flex items-center gap-2">
            <button
              class="gm-btn h-6 px-2 border border-[var(--gm-border)]"
              :disabled="largeChunk.offset === 0"
              @click="emit('load-large-chunk', largeChunk.absPath, Math.max(0, largeChunk.offset - 65536))"
            >
              上一块
            </button>
            <button
              class="gm-btn h-6 px-2 border border-[var(--gm-border)]"
              :disabled="largeChunk.nextOffset == null"
              @click="largeChunk.nextOffset != null && emit('load-large-chunk', largeChunk.absPath, largeChunk.nextOffset)"
            >
              下一块
            </button>
          </div>
        </div>
        <pre class="flex-1 overflow-auto p-3 font-mono text-[12px] leading-relaxed text-[var(--gm-text)] whitespace-pre-wrap break-all select-text cursor-text">{{ largeChunk.content }}</pre>
      </div>
    </div>

    <!-- 图片预览（Tauri convertFileSrc 零拷贝加载） -->
    <div v-else-if="diff.isImage && diff.absPath" class="flex-1 overflow-auto p-6 flex flex-col items-center justify-center gap-4">
      <div class="rounded-xl border border-[var(--gm-border)] bg-[var(--gm-surface)] p-4 max-w-full">
        <img
          :src="convertFileSrc(diff.absPath)"
          :alt="diff.filePath"
          class="max-h-[460px] max-w-full object-contain rounded"
        />
      </div>
      <div class="text-[12px] font-mono text-[var(--gm-text-muted)]">
        图像资源 · {{ formatFileSize(diff.fileSize) }}
      </div>
    </div>

    <!-- 二进制文件提示 -->
    <div v-else-if="diff.isBinary" class="flex-1 flex flex-col items-center justify-center text-center px-6">
      <Binary :size="30" class="text-[var(--gm-text-muted)] mb-2" />
      <div class="text-[13px] font-medium text-[var(--gm-text)]">二进制文件（{{ formatFileSize(diff.fileSize) }}）</div>
      <div class="text-[12px] text-[var(--gm-text-muted)] mt-1">
        GitMach 不对二进制文件执行文本 Diff，您可以在文件列表为其添加逻辑编辑锁或使用外部工具打开。
      </div>
    </div>

    <!-- 无变更 -->
    <div v-else-if="activeRows.length === 0" class="flex-1 flex items-center justify-center text-[12.5px] text-[var(--gm-text-muted)]">
      文件内容无文本差异
    </div>

    <!-- 虚拟滚动 Diff 视图 -->
    <div v-else ref="scrollRef" class="flex-1 overflow-auto font-mono text-[12px] leading-[21px]">
      <div
        class="relative w-full"
        :style="{ height: `${virtualizer.getTotalSize()}px` }"
      >
        <div
          v-for="vRow in virtualizer.getVirtualItems()"
          :key="activeRows[vRow.index].key"
          class="absolute top-0 left-0 w-full"
          :style="{
            height: `${vRow.size}px`,
            transform: `translateY(${vRow.start}px)`,
          }"
        >
          <!-- 统一视图 (Unified) -->
          <template v-if="localMode === 'unified'">
            <div
              v-if="unifiedRows[vRow.index]?.kind === 'hunk-header'"
              class="h-full flex items-center justify-between px-3 border-y border-[var(--gm-border)]"
              style="background: var(--gm-diff-hunk-bg); color: var(--gm-diff-hunk-text)"
            >
              <span class="truncate text-[11.5px]">{{ unifiedRows[vRow.index].headerText }}</span>
              <div v-if="allowHunkActions" class="flex items-center gap-1.5 shrink-0">
                <button
                  v-if="!staged"
                  class="px-2 py-0.5 rounded text-[10.5px] bg-[var(--gm-success-soft)] text-[var(--gm-success)] hover:opacity-85 cursor-pointer"
                  @click="emit('hunk-action', unifiedRows[vRow.index].rawPatch!, 'stage')"
                >
                  暂存此块
                </button>
                <button
                  v-if="staged"
                  class="px-2 py-0.5 rounded text-[10.5px] bg-[var(--gm-warning-soft)] text-[var(--gm-warning)] hover:opacity-85 cursor-pointer"
                  @click="emit('hunk-action', unifiedRows[vRow.index].rawPatch!, 'unstage')"
                >
                  取消暂存
                </button>
                <button
                  v-if="!staged"
                  class="px-2 py-0.5 rounded text-[10.5px] bg-[var(--gm-danger-soft)] text-[var(--gm-danger)] hover:opacity-85 cursor-pointer"
                  @click="emit('hunk-action', unifiedRows[vRow.index].rawPatch!, 'discard')"
                >
                  丢弃此块
                </button>
              </div>
            </div>

            <div
              v-else-if="unifiedRows[vRow.index]"
              class="h-full flex items-center whitespace-pre"
              :style="lineBgStyle(unifiedRows[vRow.index].origin)"
            >
              <span class="w-[46px] shrink-0 text-right pr-2 text-[11px] text-[var(--gm-text-muted)] select-none">
                {{ unifiedRows[vRow.index].oldLineno ?? '' }}
              </span>
              <span class="w-[46px] shrink-0 text-right pr-2 text-[11px] text-[var(--gm-text-muted)] select-none border-r border-[var(--gm-border)]">
                {{ unifiedRows[vRow.index].newLineno ?? '' }}
              </span>
              <span class="w-5 shrink-0 text-center select-none font-semibold" :style="originColorStyle(unifiedRows[vRow.index].origin)">
                {{ unifiedRows[vRow.index].origin }}
              </span>
              <span class="flex-1 pr-4 overflow-hidden text-ellipsis select-text cursor-text">
                <span
                  v-for="(tok, tIdx) in unifiedRows[vRow.index].tokens"
                  :key="tIdx"
                  :class="tokenClass(tok.kind)"
                  :style="tokenStyle(tok.kind)"
                >{{ tok.text }}</span>
              </span>
            </div>
          </template>

          <!-- 双栏对比视图 (Split) -->
          <template v-else>
            <div
              v-if="splitRows[vRow.index]?.kind === 'hunk-header'"
              class="h-full flex items-center justify-between px-3 border-y border-[var(--gm-border)]"
              style="background: var(--gm-diff-hunk-bg); color: var(--gm-diff-hunk-text)"
            >
              <span class="truncate text-[11.5px]">{{ splitRows[vRow.index].headerText }}</span>
            </div>

            <div v-else-if="splitRows[vRow.index]" class="h-full grid grid-cols-2 divide-x divide-[var(--gm-border)]">
              <div
                class="flex items-center whitespace-pre overflow-hidden"
                :style="lineBgStyle(splitRows[vRow.index].leftOrigin)"
              >
                <span class="w-[42px] shrink-0 text-right pr-2 text-[11px] text-[var(--gm-text-muted)] select-none border-r border-[var(--gm-border)]">
                  {{ splitRows[vRow.index].leftLineno ?? '' }}
                </span>
                <span class="w-4 shrink-0 text-center select-none" :style="originColorStyle(splitRows[vRow.index].leftOrigin)">
                  {{ splitRows[vRow.index].leftOrigin === 'empty' ? '' : splitRows[vRow.index].leftOrigin }}
                </span>
                <span class="flex-1 pr-2 overflow-hidden text-ellipsis select-text cursor-text">
                  <span
                    v-for="(tok, tIdx) in splitRows[vRow.index].leftTokens"
                    :key="tIdx"
                    :class="tokenClass(tok.kind)"
                    :style="tokenStyle(tok.kind)"
                  >{{ tok.text }}</span>
                </span>
              </div>

              <div
                class="flex items-center whitespace-pre overflow-hidden"
                :style="lineBgStyle(splitRows[vRow.index].rightOrigin)"
              >
                <span class="w-[42px] shrink-0 text-right pr-2 text-[11px] text-[var(--gm-text-muted)] select-none border-r border-[var(--gm-border)]">
                  {{ splitRows[vRow.index].rightLineno ?? '' }}
                </span>
                <span class="w-4 shrink-0 text-center select-none" :style="originColorStyle(splitRows[vRow.index].rightOrigin)">
                  {{ splitRows[vRow.index].rightOrigin === 'empty' ? '' : splitRows[vRow.index].rightOrigin }}
                </span>
                <span class="flex-1 pr-2 overflow-hidden text-ellipsis select-text cursor-text">
                  <span
                    v-for="(tok, tIdx) in splitRows[vRow.index].rightTokens"
                    :key="tIdx"
                    :class="tokenClass(tok.kind)"
                    :style="tokenStyle(tok.kind)"
                  >{{ tok.text }}</span>
                </span>
              </div>
            </div>
          </template>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { convertFileSrc } from '@tauri-apps/api/core'
import { useVirtualizer } from '@tanstack/vue-virtual'
import { AlertTriangle, Binary, ExternalLink, FileCode2, FileDiff } from 'lucide-vue-next'
import DiffWorker from '@/workers/diff.worker?worker'
import { gitApi, extractErrorMessage } from '@/api/tauri'
import { useAppStore } from '@/stores/useAppStore'
import { formatFileSize } from '@/utils/format'
import type { DiffPayload, LargeFileChunk } from '@/types/git'
import type {
  DiffWorkerResponse,
  HighlightToken,
  RenderedSplitRow,
  RenderedUnifiedRow,
} from '@/workers/diff.worker'

const props = withDefaults(
  defineProps<{
    repoPath: string | null
    diff: DiffPayload | null
    loading?: boolean
    mode?: 'unified' | 'split'
    staged?: boolean
    allowHunkActions?: boolean
    largeChunk?: LargeFileChunk | null
  }>(),
  {
    loading: false,
    mode: 'unified',
    staged: false,
    allowHunkActions: false,
    largeChunk: null,
  },
)

const emit = defineEmits<{
  (e: 'update:mode', val: 'unified' | 'split'): void
  (e: 'hunk-action', rawPatch: string, action: 'stage' | 'unstage' | 'discard'): void
  (e: 'load-large-chunk', absPath: string, offset: number): void
  (e: 'force-text-diff'): void
}>()

const appStore = useAppStore()
const scrollRef = ref<HTMLElement | null>(null)
const localMode = ref<'unified' | 'split'>(props.mode)
const unifiedRows = ref<RenderedUnifiedRow[]>([])
const splitRows = ref<RenderedSplitRow[]>([])

watch(
  () => props.mode,
  (m) => {
    localMode.value = m
  },
)

function switchMode(next: 'unified' | 'split') {
  localMode.value = next
  emit('update:mode', next)
  requestAnimationFrame(() => {
    virtualizer.value.measure()
  })
}

const worker = new DiffWorker()
let reqCounter = 0

worker.onmessage = (ev: MessageEvent<DiffWorkerResponse>) => {
  if (ev.data.id !== reqCounter) return
  unifiedRows.value = ev.data.unifiedRows
  splitRows.value = ev.data.splitRows
}

watch(
  () => props.diff,
  (d) => {
    if (!d || d.isBinary || d.isLargeFile || d.hunks.length === 0) {
      unifiedRows.value = []
      splitRows.value = []
      return
    }
    const id = ++reqCounter
    // 深拷贝纯 JSON 数据发送给 Worker，避免 Vue Proxy 克隆异常
    const hunksCopy = JSON.parse(JSON.stringify(d.hunks))
    worker.postMessage({
      id,
      filePath: d.filePath,
      hunks: hunksCopy,
      mode: localMode.value,
    })
  },
  { immediate: true },
)

const activeRows = computed(() =>
  localMode.value === 'unified' ? unifiedRows.value : splitRows.value,
)

const virtualizer = useVirtualizer(
  computed(() => ({
    count: activeRows.value.length,
    getScrollElement: () => scrollRef.value,
    estimateSize: (index: number) =>
      activeRows.value[index]?.kind === 'hunk-header' ? 28 : 21,
    overscan: 20,
  })),
)

function lineBgStyle(origin?: string) {
  if (origin === '+') return { background: 'var(--gm-diff-add-bg)' }
  if (origin === '-') return { background: 'var(--gm-diff-del-bg)' }
  if (origin === 'empty') return { background: 'var(--gm-sidebar)', opacity: 0.45 }
  return {}
}

function originColorStyle(origin?: string) {
  if (origin === '+') return { color: 'var(--gm-diff-add-text)' }
  if (origin === '-') return { color: 'var(--gm-diff-del-text)' }
  return { color: 'var(--gm-text-muted)' }
}

function tokenClass(kind: HighlightToken['kind']) {
  switch (kind) {
    case 'word-add':
      return 'rounded-xs px-0.5'
    case 'word-del':
      return 'rounded-xs px-0.5'
    default:
      return ''
  }
}

function tokenStyle(kind: HighlightToken['kind']) {
  switch (kind) {
    case 'keyword':
      return { color: 'var(--gm-accent)', fontWeight: 500 }
    case 'string':
      return { color: 'var(--gm-success)' }
    case 'number':
      return { color: 'var(--gm-info)' }
    case 'comment':
      return { color: 'var(--gm-text-muted)', fontStyle: 'italic' }
    case 'type':
      return { color: 'var(--gm-info)' }
    case 'word-add':
      return { background: 'var(--gm-diff-add-word)', color: 'var(--gm-diff-add-text)' }
    case 'word-del':
      return { background: 'var(--gm-diff-del-word)', color: 'var(--gm-diff-del-text)' }
    default:
      return {}
  }
}

async function openExternal() {
  if (!props.repoPath || !props.diff?.filePath) return
  try {
    await gitApi.openExternalDiff(
      props.repoPath,
      props.diff.filePath,
      appStore.settings.externalDiffTool || undefined,
    )
  } catch (e) {
    appStore.pushToast('error', '打开外部 Diff 工具失败', extractErrorMessage(e))
  }
}

onBeforeUnmount(() => {
  worker.terminate()
})
</script>

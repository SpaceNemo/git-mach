<template>
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/55 backdrop-blur-[2px]"
    @click.self="phase !== 'running' && (appStore.showBatchCherryPickModal = false)"
  >
    <div class="w-[740px] max-h-[86vh] flex flex-col rounded-xl border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] shadow-[var(--gm-shadow)] overflow-hidden">
      <!-- 顶部标题栏 -->
      <div class="px-5 py-4 border-b border-[var(--gm-border)] flex items-center justify-between shrink-0">
        <div>
          <h2 class="text-[15.5px] font-semibold text-[var(--gm-text)]">
            批量拣选 (Batch Cherry-pick)
          </h2>
          <p class="text-[12px] text-[var(--gm-text-muted)] mt-0.5">
            自动执行拓扑排序、连续性检测、patch-id 重复预校验与队列化安全回滚
          </p>
        </div>
        <button
          class="text-[var(--gm-text-muted)] hover:text-[var(--gm-text)]"
          :disabled="phase === 'running'"
          @click="appStore.showBatchCherryPickModal = false"
        >
          <X :size="16" />
        </button>
      </div>

      <!-- 主内容区 -->
      <div class="flex-1 overflow-y-auto p-5 space-y-4">
        <!-- 加载中 -->
        <div v-if="analyzing" class="py-12 text-center text-[12.5px] text-[var(--gm-text-secondary)]">
          正在分析提交拓扑顺序、连续性与 patch-id 预校验...
        </div>

        <!-- 阶段 A：预览与策略配置 -->
        <template v-else-if="phase === 'preview' && analysis">
          <!-- 拓扑排序 & 连续性提示 -->
          <div
            v-if="analysis.reordered"
            class="px-3.5 py-2.5 rounded-lg border border-[var(--gm-info)]/35 bg-[var(--gm-info-soft)] text-[12px] text-[var(--gm-text)] flex items-start gap-2"
          >
            <Info :size="15" class="text-[var(--gm-info)] shrink-0 mt-0.5" />
            <span>已依据祖先优先（旧 → 新）自动对选中提交执行拓扑重排，避免乱序应用导致无效冲突。</span>
          </div>

          <div
            v-if="!analysis.isContiguous"
            class="px-3.5 py-2.5 rounded-lg border border-[var(--gm-warning)]/40 bg-[var(--gm-warning-soft)] text-[12px] text-[var(--gm-text)] space-y-1"
          >
            <div class="flex items-center gap-2 font-medium text-[var(--gm-warning)]">
              <AlertTriangle :size="15" />
              <span>检测到存在跳跃提交，继续执行可能产生上下文冲突：</span>
            </div>
            <ul class="list-disc pl-6 text-[11.5px] text-[var(--gm-text-secondary)] space-y-0.5">
              <li v-for="(w, i) in analysis.gapWarnings" :key="i">{{ w }}</li>
            </ul>
          </div>

          <!-- 排序后的提交列表 -->
          <div class="rounded-lg border border-[var(--gm-border)] overflow-hidden">
            <div class="px-3 py-2 bg-[var(--gm-surface)] border-b border-[var(--gm-border)] flex items-center justify-between text-[11.5px] font-medium text-[var(--gm-text-secondary)]">
              <span>执行队列（按顺序依次应用，共 {{ analysis.orderedCommits.length }} 条）</span>
              <span>预校验状态</span>
            </div>

            <div class="divide-y divide-[var(--gm-border)] max-h-[260px] overflow-y-auto">
              <div
                v-for="(c, idx) in analysis.orderedCommits"
                :key="c.sha"
                class="px-3 py-2 flex items-start justify-between gap-3 text-[12px]"
              >
                <div class="flex items-start gap-2.5 min-w-0">
                  <span class="font-mono text-[11px] w-5 h-5 rounded-full bg-[var(--gm-surface)] border border-[var(--gm-border)] flex items-center justify-center shrink-0">
                    {{ idx + 1 }}
                  </span>
                  <div class="min-w-0">
                    <div class="flex items-center gap-2">
                      <span class="font-mono text-[11.5px] text-[var(--gm-accent)]">{{ c.shortSha }}</span>
                      <span class="font-medium text-[var(--gm-text)] truncate">{{ c.summary }}</span>
                    </div>
                    <div class="text-[11px] text-[var(--gm-text-muted)] mt-0.5">
                      {{ c.authorName }}
                    </div>

                    <!-- Merge Commit 主线选择器 -->
                    <div v-if="c.isMerge" class="mt-1.5 flex items-center gap-2 text-[11.5px]">
                      <span class="text-[var(--gm-warning)]">合并提交主线 (-m)：</span>
                      <select
                        v-model.number="mainlineMap[c.sha]"
                        class="gm-input h-6 px-2 text-[11px]"
                      >
                        <option
                          v-for="p in c.mergeParents"
                          :key="p.index"
                          :value="p.index"
                        >
                          父节点 {{ p.index }} ({{ p.sha }} - {{ p.summary }})
                        </option>
                      </select>
                    </div>
                  </div>
                </div>

                <div class="flex flex-col items-end gap-1 shrink-0">
                  <span
                    v-if="c.alreadyApplied"
                    class="text-[10.5px] px-1.5 py-0.5 rounded bg-[var(--gm-warning-soft)] text-[var(--gm-warning)]"
                  >
                    疑已包含 (patch-id)
                  </span>
                  <span
                    v-if="c.isEmpty"
                    class="text-[10.5px] px-1.5 py-0.5 rounded bg-[var(--gm-info-soft)] text-[var(--gm-info)]"
                  >
                    空提交
                  </span>
                  <span
                    v-if="!c.alreadyApplied && !c.isEmpty && !c.isMerge"
                    class="text-[10.5px] px-1.5 py-0.5 rounded bg-[var(--gm-success-soft)] text-[var(--gm-success)]"
                  >
                    校验通过
                  </span>
                </div>
              </div>
            </div>
          </div>

          <!-- CP-07 / CP-08 / CP-09 执行策略选项 -->
          <div class="rounded-lg border border-[var(--gm-border)] bg-[var(--gm-surface)] p-3.5 grid grid-cols-1 md:grid-cols-2 gap-3 text-[12px]">
            <label class="flex items-center gap-2 cursor-pointer">
              <input v-model="noCommit" type="checkbox" class="accent-[var(--gm-accent)]" />
              <span>仅应用变更不立即提交（--no-commit 合并提交）</span>
            </label>

            <label class="flex items-center gap-2 cursor-pointer">
              <input v-model="preserveAuthor" type="checkbox" class="accent-[var(--gm-accent)]" />
              <span>保留原提交作者信息（取消则改用当前用户）</span>
            </label>

            <div class="md:col-span-2 flex items-center gap-3 pt-1 border-t border-[var(--gm-border)]">
              <span class="text-[var(--gm-text-secondary)]">空提交处理策略：</span>
              <label class="flex items-center gap-1.5 cursor-pointer">
                <input v-model="emptyStrategy" type="radio" value="skip" class="accent-[var(--gm-accent)]" />
                <span>自动跳过空提交</span>
              </label>
              <label class="flex items-center gap-1.5 cursor-pointer">
                <input v-model="emptyStrategy" type="radio" value="allow" class="accent-[var(--gm-accent)]" />
                <span>保留空提交（--allow-empty）</span>
              </label>
            </div>
          </div>
        </template>

        <!-- 阶段 B/C：队列实时执行与冲突暂停控制 -->
        <template v-else-if="phase !== 'preview'">
          <div class="space-y-2">
            <div class="flex items-center justify-between text-[12.5px]">
              <span class="font-medium text-[var(--gm-text)]">
                {{ progressText }}
              </span>
              <span class="font-mono text-[12px] text-[var(--gm-accent)]">
                {{ currentIndex }} / {{ totalCount }}
              </span>
            </div>
            <div class="h-2 rounded-full bg-[var(--gm-bg)] overflow-hidden">
              <div
                class="h-full transition-all duration-200"
                :class="phase === 'conflict' ? 'bg-[var(--gm-danger)]' : 'bg-[var(--gm-accent)]'"
                :style="{ width: `${totalCount ? Math.round((currentIndex / totalCount) * 100) : 0}%` }"
              />
            </div>
          </div>

          <div class="rounded-lg border border-[var(--gm-border)] divide-y divide-[var(--gm-border)] max-h-[260px] overflow-y-auto">
            <div
              v-for="(item, i) in analysis?.orderedCommits ?? []"
              :key="item.sha"
              class="px-3 py-2 flex items-center justify-between text-[12px]"
            >
              <div class="flex items-center gap-2 min-w-0">
                <span class="font-mono text-[11px] text-[var(--gm-text-muted)] w-5">{{ i + 1 }}.</span>
                <span class="font-mono text-[11px] text-[var(--gm-accent)]">{{ item.shortSha }}</span>
                <span class="truncate">{{ item.summary }}</span>
              </div>
              <span class="text-[11px] font-medium shrink-0" :style="stepBadgeStyle(stepStatuses[item.sha])">
                {{ stepStatusLabel(stepStatuses[item.sha]) }}
              </span>
            </div>
          </div>

          <!-- CP-06 冲突恢复操作栏 -->
          <div
            v-if="phase === 'conflict'"
            class="p-3.5 rounded-lg border border-[var(--gm-danger)]/40 bg-[var(--gm-danger-soft)] space-y-2.5"
          >
            <div class="text-[12.5px] font-semibold text-[var(--gm-danger)]">
              队列已在冲突处安全暂停
            </div>
            <div class="text-[12px] text-[var(--gm-text-secondary)]">
              请先打开三向冲突解决器处理冲突并标记已解决，随后点击“继续队列”、“跳过该条”或“终止并一键回滚”。
            </div>
            <div class="flex flex-wrap gap-2 pt-1">
              <button
                class="gm-btn h-8 px-3 text-[12px] bg-[var(--gm-surface)] border border-[var(--gm-border-strong)] text-[var(--gm-text)]"
                @click="appStore.showConflictModal = true"
              >
                打开三向冲突解决面板
              </button>
              <button
                class="gm-btn h-8 px-3 text-[12px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]"
                @click="continueQueue"
              >
                冲突已解决，继续队列
              </button>
              <button
                class="gm-btn h-8 px-3 text-[12px] border border-[var(--gm-border-strong)] text-[var(--gm-text)]"
                @click="skipCurrent"
              >
                跳过该条提交
              </button>
              <button
                class="gm-btn h-8 px-3 text-[12px] bg-[var(--gm-danger)] text-white"
                @click="rollbackBatch"
              >
                终止并回滚
              </button>
            </div>
          </div>
        </template>
      </div>

      <!-- 底部操作栏 -->
      <div class="px-5 py-3.5 border-t border-[var(--gm-border)] bg-[var(--gm-surface)] flex items-center justify-between shrink-0">
        <div>
          <button
            v-if="phase === 'completed'"
            class="gm-btn h-8 px-3 text-[12px] border border-[var(--gm-danger)]/50 text-[var(--gm-danger)] hover:bg-[var(--gm-danger-soft)]"
            @click="rollbackBatch"
          >
            一键撤销本次批量拣选
          </button>
        </div>

        <div class="flex items-center gap-2">
          <button
            class="gm-btn h-8 px-4 text-[12px] border border-[var(--gm-border)] text-[var(--gm-text-secondary)]"
            :disabled="phase === 'running'"
            @click="appStore.showBatchCherryPickModal = false"
          >
            {{ phase === 'completed' ? '完成关闭' : '取消' }}
          </button>
          <button
            v-if="phase === 'preview'"
            class="gm-btn h-8 px-5 text-[12px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]"
            :disabled="analyzing || !analysis || analysis.orderedCommits.length === 0"
            @click="startBatch"
          >
            确认开始批量拣选
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onBeforeUnmount, onMounted, reactive, ref } from 'vue'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { AlertTriangle, Info, X } from 'lucide-vue-next'
import { gitApi, extractErrorMessage } from '@/api/tauri'
import { useAppStore } from '@/stores/useAppStore'
import { useHistoryStore } from '@/stores/useHistoryStore'
import type { CherryPickAnalysis, CherryPickProgressEvent } from '@/types/git'

const emit = defineEmits<{
  (e: 'refresh-all'): void
}>()

const appStore = useAppStore()
const historyStore = useHistoryStore()

const analyzing = ref(true)
const analysis = ref<CherryPickAnalysis | null>(null)
const mainlineMap = reactive<Record<string, number>>({})
const noCommit = ref(false)
const emptyStrategy = ref<'skip' | 'allow'>('skip')
const preserveAuthor = ref(true)

const phase = ref<'preview' | 'running' | 'conflict' | 'completed'>('preview')
const progressText = ref('')
const currentIndex = ref(0)
const totalCount = ref(0)
const stepStatuses = reactive<Record<string, string>>({})

let unlisten: UnlistenFn | null = null

onMounted(async () => {
  unlisten = await listen<CherryPickProgressEvent>('cherry-pick-progress', (ev) => {
    const p = ev.payload
    currentIndex.value = p.currentIndex
    totalCount.value = p.total
    progressText.value = p.message
    if (p.currentSha) {
      stepStatuses[p.currentSha] = p.status
    }
    if (p.status === 'conflict') {
      phase.value = 'conflict'
    } else if (p.status === 'completed') {
      phase.value = 'completed'
    }
  })

  if (!appStore.activeRepoPath) return
  try {
    const res = await gitApi.analyzeCherryPick(
      appStore.activeRepoPath,
      historyStore.selectedShas,
    )
    analysis.value = res
    for (const c of res.orderedCommits) {
      if (c.isMerge) {
        mainlineMap[c.sha] = c.selectedMainline ?? 1
      }
      stepStatuses[c.sha] = 'pending'
    }
  } catch (e) {
    appStore.pushToast('error', '分析提交队列失败', extractErrorMessage(e))
    appStore.showBatchCherryPickModal = false
  } finally {
    analyzing.value = false
  }
})

onBeforeUnmount(() => {
  if (unlisten) unlisten()
})

async function startBatch() {
  if (!appStore.activeRepoPath || !analysis.value) return
  phase.value = 'running'
  totalCount.value = analysis.value.orderedCommits.length
  currentIndex.value = 0
  progressText.value = '正在准备安全备份并启动拣选队列...'
  try {
    const res = await gitApi.executeCherryPickBatch(appStore.activeRepoPath, {
      items: analysis.value.orderedCommits.map((c) => ({
        sha: c.sha,
        mainline: c.isMerge ? (mainlineMap[c.sha] ?? 1) : null,
      })),
      noCommit: noCommit.value,
      emptyStrategy: emptyStrategy.value,
      preserveAuthor: preserveAuthor.value,
    })
    if (res.status === 'completed') {
      phase.value = 'completed'
      appStore.pushToast('success', '批量拣选全部完成')
      emit('refresh-all')
    } else if (res.status === 'conflict') {
      phase.value = 'conflict'
      emit('refresh-all')
    }
  } catch (e) {
    appStore.pushToast('error', '批量拣选执行出错', extractErrorMessage(e))
    phase.value = 'conflict'
  }
}

async function continueQueue() {
  if (!appStore.activeRepoPath) return
  phase.value = 'running'
  try {
    const res = await gitApi.continueCherryPickBatch(appStore.activeRepoPath)
    phase.value = res.status === 'conflict' ? 'conflict' : 'completed'
    if (res.status === 'completed') {
      appStore.pushToast('success', '批量拣选队列已完成')
    }
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('error', '继续队列失败，请确认所有冲突已保存解决', extractErrorMessage(e))
    phase.value = 'conflict'
  }
}

async function skipCurrent() {
  if (!appStore.activeRepoPath) return
  phase.value = 'running'
  try {
    const res = await gitApi.skipCherryPickBatch(appStore.activeRepoPath)
    phase.value = res.status === 'conflict' ? 'conflict' : 'completed'
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('error', '跳过失败', extractErrorMessage(e))
    phase.value = 'conflict'
  }
}

async function rollbackBatch() {
  if (!appStore.activeRepoPath) return
  try {
    const msg = await gitApi.abortRollbackCherryPick(appStore.activeRepoPath)
    appStore.pushToast('info', '已安全回滚', msg)
    appStore.showBatchCherryPickModal = false
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('error', '回滚失败', extractErrorMessage(e))
  }
}

function stepStatusLabel(st?: string) {
  switch (st) {
    case 'running':
      return '执行中...'
    case 'done':
      return '已完成'
    case 'skipped':
      return '已跳过'
    case 'conflict':
      return '冲突暂停'
    default:
      return '等待中'
  }
}

function stepBadgeStyle(st?: string) {
  switch (st) {
    case 'running':
      return { color: 'var(--gm-accent)' }
    case 'done':
      return { color: 'var(--gm-success)' }
    case 'skipped':
      return { color: 'var(--gm-info)' }
    case 'conflict':
      return { color: 'var(--gm-danger)' }
    default:
      return { color: 'var(--gm-text-muted)' }
  }
}
</script>

<template>
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/55 backdrop-blur-[2px]"
    @click.self="appStore.showRebaseModal = false"
  >
    <div class="w-[740px] max-h-[84vh] flex flex-col rounded-xl border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] shadow-[var(--gm-shadow)] overflow-hidden">
      <div class="px-5 py-4 border-b border-[var(--gm-border)] flex items-center justify-between shrink-0">
        <div>
          <h2 class="text-[15.5px] font-semibold text-[var(--gm-text)]">交互式变基 (Interactive Rebase)</h2>
          <p class="text-[12px] text-[var(--gm-text-muted)] mt-0.5">
            支持重排提交顺序、Squash 压缩、Fixup 合并、Reword 改写提交消息或 Drop 丢弃
          </p>
        </div>
        <button class="text-[var(--gm-text-muted)] hover:text-[var(--gm-text)]" @click="appStore.showRebaseModal = false">
          <X :size="16" />
        </button>
      </div>

      <div class="p-5 flex-1 overflow-y-auto space-y-4">
        <div class="flex items-end gap-2">
          <div class="flex-1">
            <label class="block text-[11.5px] text-[var(--gm-text-secondary)] mb-1">
              基准提交或分支（将改写其之后到 HEAD 的所有提交）
            </label>
            <input
              v-model="baseRef"
              class="gm-input w-full h-8 px-2.5 text-[12.5px] font-mono"
              placeholder="例如 HEAD~5 或 main"
            />
          </div>
          <button
            class="gm-btn h-8 px-4 text-[12px] border border-[var(--gm-border-strong)] bg-[var(--gm-surface)]"
            @click="loadCommits"
          >
            加载待变基队列
          </button>
        </div>

        <div v-if="entries.length === 0" class="py-10 text-center text-[12px] text-[var(--gm-text-muted)]">
          暂无可交互变基的线性提交记录，请调整基准范围
        </div>

        <div v-else class="rounded-lg border border-[var(--gm-border)] divide-y divide-[var(--gm-border)]">
          <div
            v-for="(item, idx) in entries"
            :key="item.sha"
            class="p-2.5 flex items-start gap-2.5 text-[12px]"
          >
            <div class="flex flex-col gap-0.5 shrink-0">
              <button
                class="p-0.5 rounded hover:bg-[var(--gm-surface-hover)] disabled:opacity-30"
                :disabled="idx === 0"
                title="上移"
                @click="move(idx, -1)"
              >
                <ChevronUp :size="13" />
              </button>
              <button
                class="p-0.5 rounded hover:bg-[var(--gm-surface-hover)] disabled:opacity-30"
                :disabled="idx === entries.length - 1"
                title="下移"
                @click="move(idx, 1)"
              >
                <ChevronDown :size="13" />
              </button>
            </div>

            <select v-model="item.action" class="gm-input h-7 px-2 text-[11.5px] font-mono shrink-0">
              <option value="pick">pick (保留)</option>
              <option value="reword">reword (改写消息)</option>
              <option value="squash">squash (压缩并保留消息)</option>
              <option value="fixup">fixup (压缩并丢弃消息)</option>
              <option value="drop">drop (丢弃)</option>
            </select>

            <div class="flex-1 min-w-0">
              <div class="flex items-center gap-2">
                <span class="font-mono text-[11px] text-[var(--gm-accent)]">{{ item.shortSha }}</span>
                <span class="text-[11px] text-[var(--gm-text-muted)]">{{ item.author }}</span>
              </div>
              <input
                v-if="item.action === 'reword'"
                v-model="item.message"
                class="gm-input w-full h-7 px-2 mt-1 text-[12px]"
              />
              <div v-else class="text-[var(--gm-text)] truncate mt-0.5" :class="item.action === 'drop' ? 'line-through opacity-50' : ''">
                {{ item.message.split('\n')[0] }}
              </div>
            </div>
          </div>
        </div>
      </div>

      <div class="px-5 py-3.5 border-t border-[var(--gm-border)] bg-[var(--gm-surface)] flex justify-end gap-2">
        <button class="gm-btn h-8 px-4 text-[12px] border border-[var(--gm-border)]" @click="appStore.showRebaseModal = false">
          取消
        </button>
        <button
          class="gm-btn h-8 px-5 text-[12px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]"
          :disabled="running || entries.length === 0"
          @click="execute"
        >
          {{ running ? '正在执行...' : '开始交互式变基' }}
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { ChevronDown, ChevronUp, X } from 'lucide-vue-next'
import { gitApi, extractErrorMessage } from '@/api/tauri'
import { useAppStore } from '@/stores/useAppStore'
import type { RebaseTodoEntry } from '@/types/git'

const emit = defineEmits<{
  (e: 'refresh-all'): void
}>()

const appStore = useAppStore()
const baseRef = ref('HEAD~5')
const entries = ref<RebaseTodoEntry[]>([])
const running = ref(false)

async function loadCommits() {
  if (!appStore.activeRepoPath || !baseRef.value.trim()) return
  try {
    entries.value = await gitApi.getRebaseCommits(appStore.activeRepoPath, baseRef.value.trim())
  } catch (e) {
    entries.value = []
    appStore.pushToast('warning', '无法加载变基队列', extractErrorMessage(e))
  }
}

function move(idx: number, delta: number) {
  const next = idx + delta
  if (next < 0 || next >= entries.value.length) return
  const arr = [...entries.value]
  const [item] = arr.splice(idx, 1)
  arr.splice(next, 0, item)
  entries.value = arr
}

async function execute() {
  if (!appStore.activeRepoPath || entries.value.length === 0) return
  running.value = true
  try {
    await gitApi.executeInteractiveRebase(
      appStore.activeRepoPath,
      baseRef.value.trim(),
      entries.value,
    )
    appStore.pushToast('success', '交互式变基执行完成')
    appStore.showRebaseModal = false
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('warning', '变基过程暂停或存在冲突', extractErrorMessage(e))
    appStore.showRebaseModal = false
    emit('refresh-all')
  } finally {
    running.value = false
  }
}

onMounted(loadCommits)
</script>

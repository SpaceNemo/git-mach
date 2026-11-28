<template>
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/55 backdrop-blur-[2px]"
    @click.self="appStore.fileInspectorTarget = null"
  >
    <div class="w-[880px] max-w-[94vw] h-[78vh] flex flex-col rounded-xl border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] shadow-[var(--gm-shadow)] overflow-hidden">
      <div class="px-5 py-3.5 border-b border-[var(--gm-border)] flex items-center justify-between shrink-0">
        <div class="flex items-center gap-3 min-w-0">
          <span class="font-mono text-[13px] font-semibold text-[var(--gm-accent)] truncate">
            {{ target?.path }}
          </span>
          <div class="flex rounded-md border border-[var(--gm-border)] bg-[var(--gm-bg)] p-0.5 text-[11.5px]">
            <button
              class="px-2.5 py-0.5 rounded cursor-pointer"
              :class="mode === 'history' ? 'bg-[var(--gm-surface)] text-[var(--gm-text)] font-medium' : 'text-[var(--gm-text-muted)]'"
              @click="switchMode('history')"
            >
              文件历史
            </button>
            <button
              class="px-2.5 py-0.5 rounded cursor-pointer"
              :class="mode === 'blame' ? 'bg-[var(--gm-surface)] text-[var(--gm-text)] font-medium' : 'text-[var(--gm-text-muted)]'"
              @click="switchMode('blame')"
            >
              逐行 Blame
            </button>
          </div>
        </div>
        <button class="text-[var(--gm-text-muted)] hover:text-[var(--gm-text)]" @click="appStore.fileInspectorTarget = null">
          <X :size="16" />
        </button>
      </div>

      <div class="flex-1 overflow-auto">
        <div v-if="loading" class="p-8 text-center text-[12.5px] text-[var(--gm-text-muted)]">
          正在读取分析数据...
        </div>

        <div v-else-if="mode === 'history'" class="divide-y divide-[var(--gm-border)]">
          <div v-if="historyItems.length === 0" class="p-8 text-center text-[12.5px] text-[var(--gm-text-muted)]">
            暂无该文件的历史提交记录
          </div>
          <div v-for="c in historyItems" :key="c.sha" class="px-4 py-2.5 flex items-center justify-between gap-4 text-[12px]">
            <div class="min-w-0 select-text cursor-text">
              <div class="font-medium text-[var(--gm-text)] truncate">{{ c.summary }}</div>
              <div class="text-[11px] text-[var(--gm-text-muted)] mt-0.5">
                {{ c.authorName }} · {{ formatFullDateTime(c.timestamp) }}
              </div>
            </div>
            <span class="font-mono text-[11.5px] text-[var(--gm-accent)] shrink-0 select-all">{{ c.shortSha }}</span>
          </div>
        </div>

        <div v-else class="font-mono text-[11.5px] leading-[20px]">
          <div
            v-for="b in blameLines"
            :key="b.lineNo"
            class="flex items-center border-b border-[var(--gm-border)]/30 hover:bg-[var(--gm-surface-hover)]"
          >
            <span class="w-[70px] shrink-0 px-2 text-[var(--gm-accent)] truncate">{{ b.shortSha }}</span>
            <span class="w-[110px] shrink-0 px-2 text-[var(--gm-text-secondary)] truncate">{{ b.author }}</span>
            <span class="w-[46px] shrink-0 text-right pr-2 text-[var(--gm-text-muted)] border-r border-[var(--gm-border)]">
              {{ b.lineNo }}
            </span>
            <span class="flex-1 px-3 whitespace-pre overflow-hidden text-ellipsis text-[var(--gm-text)] select-text cursor-text">{{ b.content }}</span>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { X } from 'lucide-vue-next'
import { gitApi, extractErrorMessage } from '@/api/tauri'
import { useAppStore } from '@/stores/useAppStore'
import { formatFullDateTime } from '@/utils/format'
import type { BlameLine, CommitItem } from '@/types/git'

const appStore = useAppStore()
const target = computed(() => appStore.fileInspectorTarget)
const mode = ref<'history' | 'blame'>(target.value?.mode ?? 'history')
const loading = ref(false)
const historyItems = ref<CommitItem[]>([])
const blameLines = ref<BlameLine[]>([])

async function load() {
  if (!appStore.activeRepoPath || !target.value) return
  loading.value = true
  try {
    if (mode.value === 'history') {
      historyItems.value = await gitApi.getFileHistory(
        appStore.activeRepoPath,
        target.value.path,
        120,
      )
    } else {
      blameLines.value = await gitApi.getFileBlame(
        appStore.activeRepoPath,
        target.value.path,
      )
    }
  } catch (e) {
    appStore.pushToast('error', '读取文件历史/Blame 失败', extractErrorMessage(e))
  } finally {
    loading.value = false
  }
}

function switchMode(m: 'history' | 'blame') {
  mode.value = m
  void load()
}

onMounted(load)
</script>
